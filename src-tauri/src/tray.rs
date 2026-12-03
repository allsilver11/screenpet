//! 트레이 아이콘과 우클릭 메뉴임: 메뉴 만들기(`build`), 상태에 맞춰 글자·체크 다시 맞추기(`sync_*`), 눌린 항목 처리.
//! 눌린 항목은 대부분 `Input`으로 게임 루프에 넘기고, 창 숨기기·보이기 같은 것은 여기서 바로 함.
//! 친구 메뉴(`👫 친구랑 놀기 ▸`)는 `network.rs`가 넘긴 `FriendsMenu`로 다시 채움.
//! 🐾🐾🐾 펫마다 맨 위에 하위 메뉴 (`sync_pets` — 모양이 바뀔 때만 새로 만들고 아니면 글자·체크만): 종류·🎮 조작·성장 멈추기·처음부터·
//! 집에 와·놀러 보내기·보내 주기. 누른 항목은 PickPet으로 그 펫을 고른 뒤 할 일을 보냄 (`send_to_pet`). 깊이는 둘까지.
//! "🏡 모두 집에 와"는 둘 이상 가 있을 때만, 하우스·숨기기·집중은 모두 한 번에. 종료 위에 🔄 새로고침·♻️ 재시작.
//! 💤 쉬는 펫도 같은 자리에 "💤 둘째 고양이 (쉬는 중) ▸" 하위 메뉴가 남음 (다시 데려오기 · 보내 주기 ▸ 만 — build_rest_menu).
use screenpet_core::care::{growth_label, Food, Stage};
use screenpet_core::food::FeedMode;
use screenpet_core::manifest::FavoriteFood;
use screenpet_core::pet_group::{menu_rows, MenuRow};
use screenpet_core::presence::FocusLength;
use screenpet_core::real_weather::{Place, WeatherSource};
use screenpet_core::tint::BodyTint;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Manager, WebviewWindow, Wry};

use crate::game_loop::Input;
use crate::network::NetInput;
use crate::pets::PetEntry;
use screenpet_core::visit::{self, Side};
use crate::slots::{self, OWN_LABEL};
use screenpet_core::own_pets::MAX_OWN_PETS;
use crate::AppState;

/// 이스터에그 항목 (트레이·펫 우클릭 메뉴 맨 위, 지금은 누를 수 없음). 나중에 링크를 열게 될 수 있어 id를 따로 둠
const EASTER_EGG_LABEL: &str = "danni❤️";
const EASTER_EGG_ID: &str = "easter-egg";

/// 손님 우클릭 메뉴 항목 id 앞부분 (뒤는 손님 창 라벨)
const SEND_HOME_PREFIX: &str = "send-home:";
const FEED_GUEST_PREFIX: &str = "feed-guest:";
/// 손님 우클릭 "편지 써서 돌려보내기…" (+ 손님 창 label)
const REPLY_PREFIX: &str = "reply:";
/// 손님 우클릭 "<친구>에게 보내기" (뒤는 "<손님 창 라벨>|<친구 id>" — 라벨에는 |가 없음)
const SEND_ON_PREFIX: &str = "send-on:";
/// `친구랑 놀기` 항목 id 앞부분 (뒤는 상대 id)
const INVITE_PREFIX: &str = "net:invite:";
/// 친구 자리 고르기 (뒤는 "<visit::SIDE_CHOICES 열쇠>:<친구 id>" — 왼쪽에/오른쪽에/위에/아래에)
const SIDE_PREFIX: &str = "net:side:";
const UNFRIEND_PREFIX: &str = "net:unfriend:";
const NICKNAME_PREFIX: &str = "net:nickname:";
/// 친구 하위 메뉴 "📱 내 다른 컴퓨터로 연결…": 연결 코드 창 (뒤는 친구 id)
const DEVICE_PREFIX: &str = "net:device:";
/// 친구 하위 메뉴 "📱 연결 끊기 (내 컴퓨터)" (뒤는 친구 id)
const UNLINK_PREFIX: &str = "net:unlink:";
const MY_NAME_ID: &str = "net:my-name";
const SEND_PREFIX: &str = "net:send:";
const BRING_PREFIX: &str = "net:bring:";
const THROW_VOLLEY_PREFIX: &str = "net:throw10:";
/// 친구 하위 메뉴 "편지 들려 보내기…" (뒤는 친구 id)
const LETTER_PREFIX: &str = "net:letter:";
/// 맨 위 "🏡 집에 와" / "🏡 모두 집에 와" (놀러 가 있는 펫 모두 — 놀러 간 펫이 있을 때만 🏠 하우스 바로 아래)
const COME_HOME_ID: &str = "net:come-home";
/// 🐾🐾🐾 펫 하위 메뉴의 "🏡 집에 와" (뒤는 펫 uid)
const COME_HOME_PREFIX: &str = "net:come-home:";
/// 🐾🐾🐾 친구 하위 메뉴의 "<펫> 보내기" (뒤는 "<펫 uid>|<친구 id>" — uid에는 |가 없음)
const SEND_PET_PREFIX: &str = "net:send-pet:";
/// 펫 하위 메뉴 "놀러 보내기 ▸ <친구>" (뒤는 "<펫 uid>|<친구 id>" — 친구 하위 메뉴의 항목과 id가 겹치면 안 됨)
const PET_SEND_PREFIX: &str = "net:pet-send:";
/// 🐾 펫 추가 ▸ (뒤는 동물 id)
const ADD_PET_PREFIX: &str = "add-pet:";
/// 펫 하위 메뉴 항목들 (뒤는 펫 창 라벨 — 누르면 PickPet으로 그 펫을 고른 뒤 할 일을 보냄):
/// 종류 바꾸기 (뒤는 "<라벨>|<동물 id>"), 🎮 조작, 성장 멈추기, 처음부터 다시 키우기 ▸ 정말?, 보내 주기 ▸ 정말?, 🎨 흐물이 색 (뒤는 "<라벨>|<색 id>")
const KIND_PREFIX: &str = "kind:";
const CONTROL_PREFIX: &str = "control:";
const LOCK_PREFIX: &str = "lock:";
const RESET_PREFIX: &str = "reset:";
const LET_GO_PREFIX: &str = "let-go:";
/// 💤 쉬게 하기 (뒤는 펫 창 라벨)
const REST_PREFIX: &str = "rest:";
/// 💤 쉬는 펫의 다시 데려오기 (뒤는 펫 uid — 쉬는 펫은 창이 없음)
const WAKE_PREFIX: &str = "wake:";
/// 💤 쉬는 펫의 보내 주기 ▸ 정말? (뒤는 펫 uid)
const LET_GO_REST_PREFIX: &str = "let-go-rest:";
/// 펫 이름 앞에 붙는 차례 (여럿일 때만)
const ORDINALS: [&str; MAX_OWN_PETS] = ["첫째", "둘째", "셋째"];
/// 📱 대기 중인 컴퓨터의 "이 컴퓨터로 놀기"
const PLAY_HERE_ID: &str = "net:play-here";
/// 📱 노는 컴퓨터의 "다른 컴퓨터 펫 데리고 오기"
const BRING_DEVICE_ID: &str = "net:bring-device";
/// 펫 하위 메뉴가 들어가는 자리: 메뉴 맨 위부터 danni, 구분선 다음 (펫마다 하나씩 차례로)
const PETS_POSITION: usize = 2;
/// 🏠 하우스 항목 id ("집에 와"는 이 항목 바로 아래에 끼어듦)
const HOUSE_ID: &str = "house";
/// 🏘️ 집 따로 짓기 (같이 사는 집을 펫마다 한 채씩으로 나눔)
const SPLIT_HOUSE_ID: &str = "split_house";
/// 🎮 놀기 ▸ 🕐 최근 한 시간 창 열기
const TIMELINE_ID: &str = "timeline";
/// ✨ 업데이트 소식 (지금 버전 릴리즈 노트)
const WHATS_NEW_ID: &str = "whats_new";
const DODGE_ID: &str = "dodge";
/// 펫 하위 메뉴 ▸ 🎨 흐물이 색 ▸ 체크 항목 (뒤는 "<펫 창 라벨>|<BodyTint id>" — 색은 하나라 설정에 남음, 웹뷰가 잉크 자리만 칠함)
const TINT_PREFIX: &str = "tint:";
/// 🔄 새로고침 (떠 있는 창을 모두 다시 읽음)·♻️ 재시작 (저장하고 다시 띄움) — 종료 바로 위
const REFRESH_ID: &str = "refresh";
const RESTART_ID: &str = "restart";
/// 🌨️ 날씨 효과 체크 항목 (게임 루프가 설정으로 맞춤 — 일 년 내내 누를 수 있음)
const WEATHER_ID: &str = "weather";
/// ⚙️ 설정 ▸ 🌦️ 날씨 종류 ▸ ☀️ 실제 날씨 / 📅 계절 날씨 / 직접 고른 날씨 체크 (뒤는 WeatherSource id), 📍 날씨 지역 ▸ 도시 체크 (뒤는 Place id) — 설정에 남음
const WEATHER_REAL_ID: &str = "weather-src:real";
const WEATHER_SEASON_ID: &str = "weather-src:season";
const WEATHER_SRC_PREFIX: &str = "weather-src:";
const WEATHER_PLACE_PREFIX: &str = "weather-place:";
const BROOM_ID: &str = "broom";
/// 🐾 커서 장난 체크 항목 (설정에 남음)
const CURSOR_PLAY_ID: &str = "cursor-play";
const SIZES_ID: &str = "sizes";
/// 👻 투명도 창 여는 항목
const OPACITY_ID: &str = "opacity";
const CURSOR_PLAY_LABEL: &str = "🐾 커서 장난";
/// ⌨️ 타자 응원 체크 항목 (설정에 남음 — 끄면 키 누름 수도 읽지 않음)
const TYPING_CHEER_ID: &str = "typing-cheer";
const TYPING_CHEER_LABEL: &str = "⌨️ 타자 응원";
/// 🍎 macOS: 타자 응원이 켜져 있는데 입력 모니터링 권한이 없을 때만 ⚙️ 설정의 타자 응원 바로 아래에 끼는 항목 — 시스템 설정을 엶
const TYPING_PERMISSION_ID: &str = "typing-permission";
const TYPING_PERMISSION_LABEL: &str = "⌨️ 타자 응원 — Mac 권한 켜기…";
/// 시스템 설정 ▸ 개인정보 보호 및 보안 ▸ 입력 모니터링
const INPUT_MONITORING_URL: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent";
/// ⚙️ 설정 안에서 그 항목이 들어가는 자리 (날씨 효과, 날씨 종류, 날씨 지역, 구분선, 똥, 커서 장난, 타자 응원 다음)
const TYPING_PERMISSION_POSITION: usize = 7;
/// 🎮 놀기 ▸ 의 혼자 놀기 항목 수 (쓰레기 꺼내기, 탈것 꺼내기, 똥피하기, 최근 한 시간 — 🧹 빗자루는 최상위) — 그 아래는 친구 묶음 (fill_friends가 다시 채움)
const PLAY_FIXED: usize = 4;
/// 🙈 숨기기 항목 id (🎮 조작은 이 항목 바로 위에 끼어듦)
const TOGGLE_ID: &str = "toggle";
/// 권한 창을 띄우기 전에 펫이 먼저 하는 말 (한 줄로 짧게)
pub const TYPING_PERMISSION_EXPLAIN: &str = "타자 속도만 세요 — 무엇을 치는지는 안 봐요";
/// 실행 중에 권한이 생겼을 때 (macOS는 보통 앱을 다시 켜야 적용됨)
pub const TYPING_RESTART_HINT: &str = "앱을 다시 켜면 타자 응원이 시작돼요";
const POOP_ID: &str = "poop";
const POOP_LABEL: &str = "💩 펫이 똥 싸기";
/// 🌗 루모스·녹스로 화면 밝기 바꾸기 (⚙️ 설정 체크 항목, 기본 끔 — 설정에 남음 (Config.lumos_light 그대로), 코어 lumos.rs)
const LUMOS_LIGHT_ID: &str = "lumos-light";
const LUMOS_LIGHT_LABEL: &str = "🌗 루모스·녹스로 화면 밝기 바꾸기";
/// 🍅 뽀모도로 하위 메뉴: 시작/그만, 길이 둘 (길이만 설정에 남음)
const FOCUS_TOGGLE_ID: &str = "focus:toggle";
const FOCUS_SHORT_ID: &str = "focus:short";
const FOCUS_LONG_ID: &str = "focus:long";
/// 펫 하위 메뉴의 🎮 조작 체크 (방향키·Space·Shift·↑↑ 특기, Esc로 끝 — 자세한 건 도움말)
const CONTROL_LABEL: &str = "🎮 조작 (방향키·↑↑ 특기, Esc로 끝)";
/// macOS: 키가 늘 안 눌림으로 읽힐 때 한 번 — 말풍선은 줄바꿈 없이 창(128px)에 잘리니 한 줄로 짧게 (어디서 켜는지는 ui/help.html)
/// 💌 개발자에게 건의하기 (feedback.rs)
const FEEDBACK_ID: &str = "feedback";
/// 📮 개발자 건의함 (mailbox.rs) — 편지를 든 펫 우클릭 "📬 편지 읽기"
const MAILBOX_ID: &str = "mailbox";
/// 📮 건의함: 누구나 한 항목. 개발자 컴퓨터(비밀키)에서는 개발자 건의함, 다른 컴퓨터에서는 읽기 전용 공개 목록 (board.rs)
const BOARD_ID: &str = "board";
/// 📊 익명 통계 보내기 (⚙️ 설정 체크 항목 — Config.pet_stats.consent, pet_stats.rs)
const STATS_ID: &str = "pet-stats";
/// ⚙️ 설정의 📊 체크 글자
pub const STATS_LABEL: &str = "📊 익명 통계 보내기";
/// 📊 펫 통계 창 (개발자 컴퓨터만 — pet_stats.rs)
const STATS_VIEW_ID: &str = "pet-stats-view";
/// 🚀 컴퓨터 켜면 자동 실행 (⚙️ 설정 체크 항목, 설정에 남음 — autostart.rs)
const AUTOSTART_ID: &str = "autostart";
/// 🔄 업데이트 (update.rs — 글자가 상태에 따라 바뀜)
const UPDATE_ID: &str = "update";
pub const KEY_PERMISSION_HINT: &str = "키 권한 필요해요";
const SHOW_CODE_ID: &str = "net:show-code";
/// 🎲 사다리타기 (설정 화면 / 진행 중인 판), 초대 받기 체크, 지난 결과
const LADDER_ID: &str = "net:ladder";
const LADDER_INVITES_ID: &str = "net:ladder-invites";
const LADDER_LAST_ID: &str = "net:ladder-last";
const ENTER_CODE_ID: &str = "net:enter-code";

/// `👫 친구랑 놀기 ▸`에 보일 것 (게임 루프의 네트워크 상태에서 만듦 — 바뀔 때만 다시 그림)
#[derive(Debug, Clone, PartialEq)]
pub struct FriendsMenu {
    /// 네트워크가 시작됨
    pub available: bool,
    /// 친구들에게 보이는 내 이름 ("내 이름: … ✏️")
    pub my_name: String,
    /// 발견된 사람 중 친구가 아닌 사람 (id, 이름)
    pub strangers: Vec<(String, String)>,
    /// 친구 목록
    pub friends: Vec<FriendItem>,
    /// 친구 화면에 가 있는 내 펫 (uid, 이름) — 있으면 "집에 와"가 메뉴에 있음 (여럿 키우면 펫마다 + 모두)
    pub away: Vec<(String, String)>,
    /// 🐾🐾🐾 내 펫들 (uid, 이름) — 둘 이상이면 "놀러 보내기"마다 펫을 고름
    pub pets: Vec<(String, String)>,
    /// 인터넷 친구(중계 서버): None = 쓰지 않음, Some(연결됨?) — 쓰도록 설정돼 있으면 코드 항목을 누를 수 있음
    pub relay: Option<bool>,
    /// 손님을 더 받을 자리가 있음 ("펫 데리고 오기" 활성)
    pub room: bool,
    /// 🎲 사다리타기 하위 메뉴 상태
    pub ladder: LadderMenu,
    /// 📱 이 컴퓨터는 대기 중 (내 다른 컴퓨터에서 놀고 있음): 친구와 연결하지 않음
    pub standby: bool,
    /// 📱 내 다른 컴퓨터와 연결돼 있고 이 컴퓨터가 놂: 그 컴퓨터 펫을 데려올 수 있음 (Some(누를 수 있음))
    pub bring_device: Option<bool>,
}

/// `👫 친구랑 놀기 ▸`의 🎲 사다리타기 ▸
#[derive(Debug, Clone, PartialEq)]
pub struct LadderMenu {
    /// "새 사다리…" 활성 (판이 있거나, 사다리를 아는 친구가 연결돼 있고 내가 집중 중·하우스 안이 아님)
    pub open: bool,
    /// "초대 받기" 체크
    pub invites: bool,
    /// "지난 결과" 활성
    pub last: bool,
}

/// 친구 메뉴의 친구 한 명임
#[derive(Debug, Clone, PartialEq)]
pub struct FriendItem {
    /// 그 사람 (처음 친구가 된 컴퓨터): 화면 끝·이름 바꾸기·연결 끊기
    pub id: String,
    /// 📱 보내기·편지·데리고 오기·던지기가 갈 컴퓨터 (그 사람이 지금 노는 컴퓨터, 다른 컴퓨터가 없으면 id)
    pub target: String,
    /// 보일 이름 (내가 붙인 별명, 없으면 친구가 정한 이름)
    pub name: String,
    /// 친구가 있는 화면 가장자리
    pub side: Side,
    /// 지금 연결됨
    pub connected: bool,
    /// 지금 내 동물을 이 친구에게 보낼 수 있음 (연결됨 + 보낼 수 있는 펫이 하나라도 있음)
    pub can_send: bool,
    /// 🐾🐾🐾 펫마다 (FriendsMenu.pets 차례) 지금 이 친구에게 보낼 수 있음 — 옛 판 친구에겐 한 번에 한 마리만
    pub senders: Vec<bool>,
    /// 물건을 던질 수 있음 (연결됐고, 대기 중인 내 다른 컴퓨터가 아님)
    pub can_throw: bool,
    /// 📱 연결된 내 다른 컴퓨터 (코드로 연결했음)
    pub device: bool,
    /// 그 친구 펫이 이미 내 화면에 와 있음 ("펫 데리고 오기" 대신 "펫 이미 와 있어요", 누를 수 없음)
    pub visiting: bool,
}

/// 트레이와 우클릭에 같이 쓰는 메뉴, 그리고 동물에 따라 바뀌는 항목
#[derive(Clone)]
pub struct TrayMenu {
    /// 메뉴 전체
    pub menu: Menu<Wry>,
    /// 좋아하는 음식 항목 (손으로 주기 ▸ / 그릇에 주기 ▸ 두 군데 — 동물이 바뀌면 둘 다 글자를 바꿈)
    pub favorite: [MenuItem<Wry>; 2],
    /// 하우스 들어가기 / 나오기 (글자가 바뀜)
    pub house: MenuItem<Wry>,
    /// 🏘️ 집 따로 짓기 (같이 사는 집이 있을 때만 켜짐 — 게임 루프가 맞춤)
    pub split_house: MenuItem<Wry>,
    /// 🐾 커서 장난 (게임 루프가 실제 설정으로 다시 맞춤)
    pub cursor_play: CheckMenuItem<Wry>,
    /// ⌨️ 타자 응원 (게임 루프가 실제 설정으로 다시 맞춤)
    pub typing_cheer: CheckMenuItem<Wry>,
    /// 🍎 ⌨️ 타자 응원 — Mac 권한 켜기… (권한이 없을 때만 ⚙️ 설정에 있음 — sync_typing_permission)
    pub typing_permission: MenuItem<Wry>,
    /// ⚙️ 설정 ▸
    pub settings: Submenu<Wry>,
    /// 💩 똥 싸기 (게임 루프가 실제 설정으로 다시 맞춤)
    pub poop: CheckMenuItem<Wry>,
    /// 🌗 루모스·녹스로 화면 밝기 바꾸기 (게임 루프가 실제 설정으로 다시 맞춤)
    pub lumos_light: CheckMenuItem<Wry>,
    /// 🌐 웹 페이지 위에도 올라가기 (게임 루프가 실제 설정으로 다시 맞춤)
    /// 🌨️ 날씨 효과 (일 년 내내 켜고 끔)
    pub weather: CheckMenuItem<Wry>,
    /// ☀️ 실제 날씨 (글자에 도시) / 📅 계절 날씨, 📍 날씨 지역의 도시들 (게임 루프가 설정으로 다시 맞춤)
    pub weather_real: CheckMenuItem<Wry>,
    /// 📅 계절 날씨 체크
    pub weather_season: CheckMenuItem<Wry>,
    /// ❄️ 눈 / 🌨️ 함박눈 / 🌧️ 비 / 🍂 낙엽 / 🌸 꽃잎 / 🌿 푸른 잎 — 직접 고른 날씨 체크 (WeatherSource::MANUAL)
    pub weather_manual: Vec<(CheckMenuItem<Wry>, WeatherSource)>,
    /// 📍 날씨 지역 도시들
    pub places: Vec<(CheckMenuItem<Wry>, Place)>,
    /// 🧹 빗자루 (게임 루프가 들고 있는지에 맞춤)
    pub broom: CheckMenuItem<Wry>,
    /// 🍅 뽀모도로 ▸ (켜져 있으면 글자에 ✓)
    pub focus: Submenu<Wry>,
    /// 집중 켜기·끄기
    pub focus_toggle: CheckMenuItem<Wry>,
    /// 짧은 집중
    pub focus_short: CheckMenuItem<Wry>,
    /// 긴 집중
    pub focus_long: CheckMenuItem<Wry>,
    /// 🐾🐾🐾 펫마다의 하위 메뉴 (게임 루프 스레드만 sync_pets로 바꿈 — 메인 스레드는 이 잠금을 잡지 않음)
    pub pet_menus: Arc<Mutex<Vec<PetMenu>>>,
    /// 마지막으로 받은 친구 메뉴 모델 (펫 하위 메뉴의 놀러 보내기 ▸ 가 씀)
    pub friends_model: Arc<Mutex<Option<FriendsMenu>>>,
    /// 지금 🎨 흐물이 색 (새로 만드는 펫 하위 메뉴의 체크)
    pub tint: Arc<Mutex<BodyTint>>,
    /// 📮 건의함 항목 (개발자 컴퓨터만 들고 있음 — 안 읽은 수를 글자에 붙임)
    pub mailbox: Option<MenuItem<Wry>>,
    /// 🚀 컴퓨터 켜면 자동 실행 (게임 루프가 설정으로 다시 맞춤)
    pub autostart: CheckMenuItem<Wry>,
    /// 📊 익명 통계 보내기 (게임 루프가 설정으로 다시 맞춤)
    pub pet_stats: CheckMenuItem<Wry>,
    /// 🔄 업데이트 (update.rs가 글자와 누를 수 있는지를 바꿈)
    pub update: MenuItem<Wry>,
    /// 🙈 숨기기 / 🐾 보이기 — 지금 누르면 할 일만 보임 (toggle_label)
    pub toggle: MenuItem<Wry>,
    /// 🎮 놀기 ▸ (혼자 놀기 아래 친구 묶음을 네트워크 상태에 따라 다시 채움)
    pub friends: Submenu<Wry>,
    /// ℹ️ 도움말·건의 ▸ (새 버전·안 읽은 건의가 있으면 글자 끝에 🔔 — sync_info)
    pub info: Submenu<Wry>,
    /// 🔔 까닭: 새 버전이 나왔음, 안 읽은 건의가 있음
    pub bell: Arc<[std::sync::atomic::AtomicBool; 2]>,
    /// 맨 위 🎮 조작 (한 마리: 체크, 여럿: 펫마다 체크 ▸) — sync_pets가 펫 목록에 맞춰 끼움
    pub control: Arc<Mutex<Option<ControlMenu>>>,
    /// 🏡 집에 와 / 🏡 모두 집에 와 (내 펫이 친구 화면에 가 있을 때만 메뉴에 있음 — 하우스 아래)
    pub come_home: MenuItem<Wry>,
    /// 🐾 펫 추가 ▸ (꽉 차면 흐림)
    pub add_menu: Submenu<Wry>,
    /// 밥 주기 방법별 하위 메뉴: 손으로 주기 ▸ / 그릇에 주기 ▸ (마지막에 쓴 쪽에 ✓ — 배고플 때 고르기도 그 방법을 따름)
    pub hand_mode: Submenu<Wry>,
    /// 그릇에 주기 ▸
    pub auto_mode: Submenu<Wry>,
}

/// 🐾🐾🐾 내 펫 하나의 지금 모습 (게임 루프가 AppState.own에 적음 — 메뉴와 숨기기/보이기가 읽음)
#[derive(Debug, Clone, PartialEq)]
pub struct OwnView {
    /// 펫 창 라벨
    pub label: String,
    /// 펫 uid
    pub uid: String,
    /// 동물 id
    pub species: String,
    /// 메뉴에 보일 이름 (여럿이면 "둘째 고양이")
    pub name: String,
    /// 성장 단계
    pub stage: Stage,
    /// 성장 멈추기 중
    pub locked: bool,
    /// 하우스 안
    pub housed: bool,
    /// 친구 화면에 가 있음
    pub away: bool,
    /// 친구 화면에 가 있거나 가는 중 (동물 바꾸기·보내 주기를 막음)
    pub busy: bool,
    /// 🎮 조작 모드로 조종하는 중
    pub controlled: bool,
    /// 💤 쉬는 중 (창이 없음 — label은 비어 있음)
    pub resting: bool,
    /// 💤 지금 쉬게 할 수 있음 (다른 펫이 나와 있고, 이 펫이 집에 있고 놀러 가거나 하우스를 오가거나 무엇에 매이지 않음)
    pub can_rest: bool,
    /// 나와 있는 펫이 이 펫뿐 (보내 주기·쉬게 하기를 막음)
    pub lone: bool,
}

/// 🐾🐾🐾 펫 하위 메뉴의 모양: 이것이 바뀌면 그 하위 메뉴를 새로 만들고, 같으면 글자·체크·흐림만 바꿈
#[derive(Debug, Clone, PartialEq)]
pub struct PetShape {
    /// 펫 창 라벨
    pub label: String,
    /// 펫 uid
    pub uid: String,
    /// 내 펫이 둘 이상 (보내 주기 ▸ 가 있음)
    pub many: bool,
    /// 🎨 흐물이 색을 고를 수 있는 동물 (pet.json tint)
    pub tintable: bool,
    /// 친구 화면에 가 있음 (🏡 집에 와 가 있음)
    pub away: bool,
    /// 💤 쉬는 중 (다시 데려오기 · 보내 주기 ▸ 만 있는 하위 메뉴)
    pub resting: bool,
    /// 놀러 보내기 ▸ 에 보일 연결된 친구들 (보낼 컴퓨터 id, 이름)
    pub friends: Vec<(String, String)>,
}

/// 맨 위 🎮 조작: 한 마리면 체크 하나, 여럿이면 펫마다 체크가 든 하위 메뉴 (다른 펫을 고르면 그 펫으로 넘어감)
#[derive(Clone)]
pub enum ControlMenu {
    /// 한 마리 (체크, 그 펫 창 라벨)
    One(CheckMenuItem<Wry>, String),
    /// 여럿 (하위 메뉴, 펫마다 (체크, 펫 창 라벨))
    Many(Submenu<Wry>, Vec<(CheckMenuItem<Wry>, String)>),
}

impl ControlMenu {
    /// 이 모양을 만든 펫 창 라벨들 (바뀌면 다시 만듦)
    fn labels(&self) -> Vec<String> {
        match self {
            ControlMenu::One(_, l) => vec![l.clone()],
            ControlMenu::Many(_, items) => items.iter().map(|(_, l)| l.clone()).collect(),
        }
    }

    /// 메뉴에서 뺌
    fn remove_from(&self, menu: &Menu<Wry>) -> tauri::Result<()> {
        match self {
            ControlMenu::One(item, _) => menu.remove(item),
            ControlMenu::Many(sub, _) => menu.remove(sub),
        }
    }

    /// 🙈 숨기기 바로 위에 끼움
    fn insert_into(&self, menu: &Menu<Wry>) -> tauri::Result<()> {
        let at = menu.items()?.iter().position(|item| item.id() == TOGGLE_ID).unwrap_or(0);
        match self {
            ControlMenu::One(item, _) => menu.insert(item, at),
            ControlMenu::Many(sub, _) => menu.insert(sub, at),
        }
    }
}

/// 맨 위 🎮 조작을 펫들에 맞춤: 펫 목록(라벨)이 바뀌었을 때만 다시 만들고, 아니면 체크·글자만
fn sync_control(app: &AppHandle, menu: &TrayMenu, views: &[OwnView]) {
    // 💤 쉬는 펫은 창이 없어 조종할 수 없음
    let views: Vec<OwnView> = views.iter().filter(|v| !v.resting).cloned().collect();
    let views = views.as_slice();
    let labels: Vec<String> = views.iter().map(|v| v.label.clone()).collect();
    let old = menu.control.lock().unwrap().clone();
    let current = match old.filter(|c| c.labels() == labels) {
        Some(c) => c,
        None => {
            // 잠금은 꺼낼 때만 (메뉴 바꾸기는 잠금 밖에서)
            let taken = menu.control.lock().unwrap().take();
            if let Some(c) = taken {
                let _ = c.remove_from(&menu.menu);
            }
            let built = build_control(app, views).and_then(|c| c.insert_into(&menu.menu).map(|_| c));
            match built {
                Ok(c) => {
                    *menu.control.lock().unwrap() = Some(c.clone());
                    c
                }
                Err(e) => {
                    eprintln!("failed to build the control menu: {e}");
                    return;
                }
            }
        }
    };
    match &current {
        ControlMenu::One(item, _) => {
            let _ = item.set_checked(views.first().is_some_and(|v| v.controlled));
        }
        ControlMenu::Many(sub, items) => {
            let on = views.iter().find(|v| v.controlled);
            let _ = sub.set_text(match on {
                Some(v) => format!("🎮 조작: {}", menu_text(&v.name)),
                None => "🎮 조작".to_string(),
            });
            for ((item, _), view) in items.iter().zip(views) {
                let _ = item.set_text(pet_title(&view.name));
                let _ = item.set_checked(view.controlled);
            }
        }
    }
}

/// 맨 위 🎮 조작을 새로 만듦 (한 마리: 체크, 여럿: 펫마다 체크 ▸) — 항목 id 뒤는 그 펫 창 라벨
fn build_control(app: &AppHandle, views: &[OwnView]) -> tauri::Result<ControlMenu> {
    if let [only] = views {
        let item = CheckMenuItem::with_id(app, format!("{CONTROL_PREFIX}{}", only.label), CONTROL_LABEL, true, false, None::<&str>)?;
        return Ok(ControlMenu::One(item, only.label.clone()));
    }
    let sub = Submenu::new(app, "🎮 조작", true)?;
    let mut items = Vec::new();
    for v in views {
        let item = CheckMenuItem::with_id(app, format!("{CONTROL_PREFIX}{}", v.label), pet_title(&v.name), true, false, None::<&str>)?;
        sub.append(&item)?;
        items.push((item, v.label.clone()));
    }
    sub.append(&PredefinedMenuItem::separator(app)?)?;
    sub.append(&MenuItem::new(app, "방향키·↑↑ 특기, Esc로 끝", false, None::<&str>)?)?;
    Ok(ControlMenu::Many(sub, items))
}

/// ℹ️ 도움말·건의 ▸ 글자: 새 버전이 나왔거나 안 읽은 건의가 있으면 🔔
pub fn sync_info(menu: &TrayMenu) {
    let ring = menu.bell.iter().any(|b| b.load(Ordering::Relaxed));
    let _ = menu.info.set_text(if ring { "ℹ️ 도움말·건의 🔔" } else { "ℹ️ 도움말·건의" });
}

/// 🐾🐾🐾 펫 하위 메뉴 하나와 그 안의 바뀌는 항목들
#[derive(Clone)]
pub struct PetMenu {
    /// 이 하위 메뉴를 만든 모양
    pub shape: PetShape,
    /// "🐾 첫째 고양이 ▸"
    pub sub: Submenu<Wry>,
    /// 성장 단계 한 줄 (누를 수 없음)
    pub growth: MenuItem<Wry>,
    /// "종류: 고양이 ▸"
    pub kind: Submenu<Wry>,
    /// 종류마다 체크 (항목, 동물 id)
    pub species: Vec<(CheckMenuItem<Wry>, String)>,
    /// 🎨 흐물이 색 체크들 (흐물이일 때만)
    pub tints: Vec<(CheckMenuItem<Wry>, BodyTint)>,
    /// 성장 멈추기 체크
    pub lock: CheckMenuItem<Wry>,
    /// 놀러 보내기 ▸ 와 친구마다 항목 (항목, 보낼 컴퓨터 id)
    pub send: Submenu<Wry>,
    /// 친구마다 놀러 보내기 항목 (항목, 보낼 컴퓨터 id)
    pub sends: Vec<(MenuItem<Wry>, String)>,
    /// 보내 주기 ▸ 와 그 안의 "정말 <이름> 보내 줄까요?" (펫이 둘 이상일 때만)
    pub let_go: Option<(Submenu<Wry>, MenuItem<Wry>)>,
    /// 💤 쉬게 하기 (펫이 둘 이상이고 나와 있을 때만)
    pub rest: Option<MenuItem<Wry>>,
    /// 지난번 맞춘 것 (None = 새로 만들어 아직 안 맞춤)
    pub applied: Option<Applied>,
}

/// 메뉴에 보일 펫 이름: 한 마리면 동물 이름, 여럿이면 "첫째 고양이"처럼 차례를 붙임
pub fn own_pet_name(i: usize, count: usize, species_name: &str) -> String {
    match ORDINALS.get(i).filter(|_| count > 1) {
        Some(ord) => format!("{ord} {species_name}"),
        None => species_name.to_string(),
    }
}

/// 🐾🐾🐾 펫을 누르거나 우클릭하면 그 펫이 고른 펫이 됨 (밥 주기 ▸ 좋아하는 음식 글자, 배부를 때 그릇을 받는 펫).
/// 게임 루프가 받아 적고 메뉴를 맞춤 — 여기서는 메뉴를 건드리지 않음 (메인 스레드·IPC에서 불려도 됨)
pub fn pick(app: &AppHandle, label: &str) {
    send(app, Input::PickPet(label.to_string()));
}

/// 펫 하위 메뉴 글자: "🐾 고양이" / 여럿이면 "🐾 첫째 고양이"
fn pet_title(name: &str) -> String {
    format!("🐾 {}", menu_text(name))
}

/// 💤 쉬는 펫 하위 메뉴 글자: "💤 둘째 고양이 (쉬는 중)"
fn rest_title(name: &str) -> String {
    format!("💤 {} (쉬는 중)", menu_text(name))
}

/// 종류 바꾸기 하위 메뉴 글자: 지금 동물 이름을 붙임
fn kind_label(name: Option<&str>) -> String {
    match name {
        Some(n) => format!("종류: {}", menu_text(n)),
        None => "종류 바꾸기".to_string(),
    }
}

/// 보내 주기 ▸ 안의 "정말 …?" 글자
fn let_go_label(name: &str) -> String {
    format!("정말 {} 보내 줄까요? (키운 기록도 없어져요)", menu_text(name))
}

/// 이 펫의 하위 메뉴 모양 (펫 수·흐물이 여부·놀러 감·연결된 친구)
fn pet_shape(pets: &[PetEntry], view: &OwnView, count: usize, friends: Option<&FriendsMenu>) -> PetShape {
    let tintable = pets.iter().find(|p| p.id == view.species).is_some_and(|p| p.manifest.tint);
    // 💤 쉬는 펫 메뉴엔 놀러 보내기가 없음 (친구 목록이 바뀌어도 다시 만들지 않게)
    let friends = friends
        .filter(|m| m.available && !view.resting)
        .map(|m| m.friends.iter().filter(|f| f.connected).map(|f| (f.target.clone(), f.name.clone())).collect())
        .unwrap_or_default();
    PetShape { label: view.label.clone(), uid: view.uid.clone(), many: count > 1, tintable, away: view.away, resting: view.resting, friends }
}

/// 💤 쉬는 펫의 하위 메뉴: 성장 단계 · 다시 데려오기 · 보내 주기 ▸ 정말?. 다른 할 일은 없음 —
/// PetMenu의 종류·성장 멈추기·놀러 보내기 칸은 메뉴에 붙이지 않은 빈 항목 (sync_pet_menu가 쉬는 펫이면 건드리지 않음)
fn build_rest_menu(app: &AppHandle, shape: PetShape) -> tauri::Result<PetMenu> {
    let uid = shape.uid.clone();
    let sub = Submenu::new(app, "💤", true)?;
    let growth = MenuItem::new(app, "", false, None::<&str>)?;
    sub.append(&growth)?;
    sub.append(&MenuItem::with_id(app, format!("{WAKE_PREFIX}{uid}"), "다시 데려오기", true, None::<&str>)?)?;
    let item = MenuItem::with_id(app, format!("{LET_GO_REST_PREFIX}{uid}"), let_go_label(""), true, None::<&str>)?;
    let menu = Submenu::with_items(app, "보내 주기", true, &[&item])?;
    sub.append(&PredefinedMenuItem::separator(app)?)?;
    sub.append(&menu)?;
    let kind = Submenu::new(app, "", false)?;
    let lock = CheckMenuItem::new(app, "", false, false, None::<&str>)?;
    let send = Submenu::new(app, "", false)?;
    Ok(PetMenu { shape, sub, growth, kind, species: Vec::new(), tints: Vec::new(), lock, send, sends: Vec::new(), let_go: Some((menu, item)), rest: None, applied: None })
}

/// 펫 하위 메뉴 하나를 만듦: 성장 단계 · 종류 ▸ · (🎨 흐물이 색 ▸) · 성장 멈추기 · 처음부터 다시 키우기 ▸ ·
/// (🏡 집에 와) · 놀러 보내기 ▸ · (💤 쉬게 하기 · 보내 주기 ▸). 💤 쉬는 펫은 build_rest_menu. 글자·체크는 sync_pet_menu가 맞춤
fn build_pet_menu(app: &AppHandle, pets: &[PetEntry], shape: PetShape, tint: BodyTint) -> tauri::Result<PetMenu> {
    if shape.resting {
        return build_rest_menu(app, shape);
    }
    let label = shape.label.clone();
    let sub = Submenu::new(app, "🐾", true)?;
    let growth = MenuItem::new(app, "", false, None::<&str>)?;
    sub.append(&growth)?;
    let kind = Submenu::new(app, kind_label(None), true)?;
    let mut species = Vec::new();
    // 🗂️ 묶음마다 흐린 머리 칸 (히어로 · 해리포터 · 크리스마스 · 할로윈 · 동물)
    for row in menu_rows(pets, |p| p.id.as_str()) {
        let p = match row {
            MenuRow::Header(g) => {
                kind.append(&MenuItem::new(app, g.label(), false, None::<&str>)?)?;
                continue;
            }
            MenuRow::Item(p) => p,
        };
        let item = CheckMenuItem::with_id(app, format!("{KIND_PREFIX}{label}|{}", p.id), &p.manifest.name, true, false, None::<&str>)?;
        kind.append(&item)?;
        species.push((item, p.id.clone()));
    }
    sub.append(&kind)?;
    let mut tints = Vec::new();
    if shape.tintable {
        let tint_menu = Submenu::new(app, "🎨 흐물이 색", true)?;
        for t in BodyTint::ALL {
            let item = CheckMenuItem::with_id(app, format!("{TINT_PREFIX}{label}|{}", t.id()), t.label(), true, t == tint, None::<&str>)?;
            tint_menu.append(&item)?;
            tints.push((item, t));
        }
        sub.append(&tint_menu)?;
    }
    let lock = CheckMenuItem::with_id(app, format!("{LOCK_PREFIX}{label}"), "성장 멈추기", true, false, None::<&str>)?;
    let reset_item = MenuItem::with_id(app, format!("{RESET_PREFIX}{label}"), "정말 처음부터 키울까요? (새끼로 돌아가요)", true, None::<&str>)?;
    let reset = Submenu::with_items(app, "처음부터 다시 키우기", true, &[&reset_item])?;
    sub.append(&lock)?;
    sub.append(&reset)?;
    sub.append(&PredefinedMenuItem::separator(app)?)?;
    if shape.away {
        sub.append(&MenuItem::with_id(app, format!("{COME_HOME_PREFIX}{}", shape.uid), "🏡 집에 와", true, None::<&str>)?)?;
    }
    let send = Submenu::new(app, "놀러 보내기", false)?;
    let mut sends = Vec::new();
    for (target, name) in &shape.friends {
        let item = MenuItem::with_id(app, format!("{PET_SEND_PREFIX}{}|{target}", shape.uid), menu_text(name), false, None::<&str>)?;
        send.append(&item)?;
        sends.push((item, target.clone()));
    }
    if shape.friends.is_empty() {
        send.append(&MenuItem::new(app, "연결된 친구가 없어요", false, None::<&str>)?)?;
    }
    sub.append(&send)?;
    let (rest, let_go) = if shape.many {
        let rest = MenuItem::with_id(app, format!("{REST_PREFIX}{label}"), "💤 쉬게 하기", false, None::<&str>)?;
        let item = MenuItem::with_id(app, format!("{LET_GO_PREFIX}{label}"), let_go_label(""), true, None::<&str>)?;
        let menu = Submenu::with_items(app, "보내 주기", true, &[&item])?;
        sub.append(&PredefinedMenuItem::separator(app)?)?;
        sub.append(&rest)?;
        sub.append(&menu)?;
        (Some(rest), Some((menu, item)))
    } else {
        (None, None)
    };
    Ok(PetMenu { shape, sub, growth, kind, species, tints, lock, send, sends, let_go, rest, applied: None })
}

/// 펫 하위 메뉴에 지난번 맞춘 것 (같은 것은 다시 쓰지 않음 — 메뉴 바꾸기는 하나하나 메인 스레드 왕복)
#[derive(Clone, PartialEq)]
pub struct Applied {
    /// 맞춘 펫 모습
    view: OwnView,
    /// 친구마다 놀러 보내기를 누를 수 있었음 (sends 차례)
    sends: Vec<bool>,
    /// 맞춘 흐물이 색
    tint: BodyTint,
}

/// 펫 하위 메뉴의 글자·체크·흐림을 지금 펫에 맞춤: 지난번(applied)과 다른 것만 씀.
/// force = 메뉴를 막 눌렀음 (체크 항목은 누를 때 스스로 뒤집히므로 다 다시 씀)
fn sync_pet_menu(m: &mut PetMenu, view: &OwnView, pets: &[PetEntry], friends: Option<&FriendsMenu>, tint: BodyTint, force: bool) {
    // 놀러 보내기: 이 친구에게 지금 이 펫을 보낼 수 있을 때만 (옛 판 친구에겐 한 번에 한 마리만)
    let pet_no = friends.and_then(|f| f.pets.iter().position(|(uid, _)| *uid == view.uid));
    let sends: Vec<bool> = m
        .sends
        .iter()
        .map(|(_, target)| {
            friends.and_then(|f| f.friends.iter().find(|x| x.target == *target)).is_some_and(|x| match pet_no {
                Some(i) => x.senders.get(i).copied().unwrap_or(false),
                None => x.can_send,
            })
        })
        .collect();
    let was = m.applied.as_ref().filter(|_| !force);
    let changed = |f: &dyn Fn(&Applied) -> bool| was.is_none_or(|w| f(w));
    // 💤 쉬는 펫: 이름·성장 단계·보내 주기 글자만 (다른 칸은 메뉴에 없음)
    if view.resting {
        if changed(&|w| w.view.name != view.name) {
            let _ = m.sub.set_text(rest_title(&view.name));
            if let Some((_, item)) = &m.let_go {
                let _ = item.set_text(let_go_label(&view.name));
            }
        }
        if changed(&|w| w.view.stage != view.stage || w.view.locked != view.locked) {
            let _ = m.growth.set_text(growth_label(view.stage, view.locked));
        }
        m.applied = Some(Applied { view: view.clone(), sends, tint });
        return;
    }
    if changed(&|w| w.view.name != view.name) {
        let _ = m.sub.set_text(pet_title(&view.name));
        if let Some((_, item)) = &m.let_go {
            let _ = item.set_text(let_go_label(&view.name));
        }
    }
    if changed(&|w| w.view.stage != view.stage || w.view.locked != view.locked) {
        let _ = m.growth.set_text(growth_label(view.stage, view.locked));
    }
    if changed(&|w| w.view.species != view.species || w.view.busy != view.busy) {
        let species_name = pets.iter().find(|p| p.id == view.species).map(|p| p.manifest.name.as_str());
        let _ = m.kind.set_text(kind_label(species_name));
        for (item, id) in &m.species {
            let _ = item.set_checked(*id == view.species);
            // 친구 화면에 가 있거나 가는 중엔 바꾸지 않음
            let _ = item.set_enabled(!view.busy);
        }
    }
    if changed(&|w| w.view.busy != view.busy || w.view.lone != view.lone) {
        // 나와 있는 마지막 펫은 못 보냄 (💤 나머지는 쉬는 중 — 코어 remove_pet도 거절)
        if let Some((menu, _)) = &m.let_go {
            let _ = menu.set_enabled(!view.busy && !view.lone);
        }
    }
    if changed(&|w| w.view.can_rest != view.can_rest) {
        if let Some(item) = &m.rest {
            let _ = item.set_enabled(view.can_rest);
        }
    }
    if changed(&|w| w.tint != tint) {
        for (item, t) in &m.tints {
            let _ = item.set_checked(*t == tint);
        }
    }
    if changed(&|w| w.view.locked != view.locked) {
        let _ = m.lock.set_checked(view.locked);
    }
    if changed(&|w| w.sends != sends) {
        for ((item, _), can) in m.sends.iter().zip(&sends) {
            let _ = item.set_enabled(*can);
        }
        let _ = m.send.set_enabled(sends.iter().any(|c| *c));
    }
    m.applied = Some(Applied { view: view.clone(), sends, tint });
}

/// 🐾🐾🐾 펫마다의 하위 메뉴를 지금 펫들에 맞춤 (게임 루프 스레드에서만 — 펫 모습·친구 목록이 바뀔 때).
/// 모양(PetShape)이 바뀐 하위 메뉴만 새로 만들어 제자리에 끼우고, 나머지는 글자·체크·흐림만 바꿈 (열린 메뉴가 닫히지 않게).
/// 잠금은 손잡이를 꺼내고 넣을 때만 잡음 — 메뉴 바꾸기는 메인 스레드를 기다리므로 잠금 밖에서 함. 맨 위 좋아하는 음식(고른 펫)·하우스·펫 추가도 맞춤
/// force = 메뉴를 막 눌렀음 (체크가 스스로 뒤집혔을 수 있어 글자·체크를 다 다시 씀 — 아니면 바뀐 것만)
pub fn sync_pets(app: &AppHandle, force: bool) {
    let state = app.state::<AppState>();
    let views = state.own.lock().unwrap().clone();
    if views.is_empty() {
        return;
    }
    let menu = &state.menu;
    let friends = menu.friends_model.lock().unwrap().clone();
    let tint = *menu.tint.lock().unwrap();
    let old = menu.pet_menus.lock().unwrap().clone();
    let same_count = old.len() == views.len();
    if !same_count {
        for m in &old {
            let _ = menu.menu.remove(&m.sub);
        }
    }
    let mut next = Vec::with_capacity(views.len());
    for (i, view) in views.iter().enumerate() {
        let shape = pet_shape(&state.pets, view, views.len(), friends.as_ref());
        if let Some(m) = old.get(i).filter(|m| same_count && m.shape == shape) {
            next.push(m.clone());
            continue;
        }
        if same_count {
            let _ = menu.menu.remove(&old[i].sub);
        }
        let built = build_pet_menu(app, &state.pets, shape, tint).and_then(|m| menu.menu.insert(&m.sub, PETS_POSITION + i).map(|_| m));
        match built {
            Ok(m) => next.push(m),
            Err(e) => {
                // 이미 끼운 것·남은 옛것을 모두 빼고 다음에 처음부터 (펫 수가 달라 모두 새로 만듦) — 메뉴에 주인 없는 하위 메뉴가 남지 않게
                eprintln!("failed to build a pet menu: {e}");
                for m in next.iter().chain(&old) {
                    let _ = menu.menu.remove(&m.sub);
                }
                menu.pet_menus.lock().unwrap().clear();
                return;
            }
        }
    }
    for (m, view) in next.iter_mut().zip(&views) {
        sync_pet_menu(m, view, &state.pets, friends.as_ref(), tint, force);
    }
    *menu.pet_menus.lock().unwrap() = next;
    sync_control(app, menu, &views);
    let picked = state.picked.lock().unwrap().clone();
    let view = views.iter().find(|v| !v.resting && v.label == picked).or(views.iter().find(|v| !v.resting)).unwrap_or(&views[0]);
    if let Some(entry) = state.pets.iter().find(|p| p.id == view.species) {
        set_favorite_label(menu, &crate::game_loop::favorite_of(entry));
    }
    let _ = menu.house.set_enabled(!views.iter().filter(|v| !v.resting).all(|v| v.busy));
    let _ = menu.add_menu.set_enabled(views.len() < MAX_OWN_PETS);
}

/// 실제 날씨 항목 글자 (도시 이름 포함)
fn weather_real_label(place: Place) -> String {
    format!("☀️ 실제 날씨 ({})", place.label())
}

/// 🌦️ 날씨 종류 체크와 📍 날씨 지역 체크를 지금 설정에 맞춤 (체크 항목은 누를 때 스스로 뒤집히므로 늘 다시 맞춤)
pub fn sync_weather_kind(menu: &TrayMenu, source: WeatherSource, place: Place) {
    let _ = menu.weather_real.set_checked(source == WeatherSource::Real);
    let _ = menu.weather_season.set_checked(source == WeatherSource::Season);
    for (item, s) in &menu.weather_manual {
        let _ = item.set_checked(*s == source);
    }
    let _ = menu.weather_real.set_text(weather_real_label(place));
    for (item, p) in &menu.places {
        let _ = item.set_checked(*p == place);
    }
}

/// 🎨 흐물이 색 체크를 지금 설정에 맞춤 (체크 항목은 누를 때 스스로 뒤집히므로 늘 다시 맞춤) — 흐물이 펫마다의 하위 메뉴 모두
pub fn sync_tint(menu: &TrayMenu, tint: BodyTint) {
    *menu.tint.lock().unwrap() = tint;
    let pet_menus = menu.pet_menus.lock().unwrap().clone();
    for (item, t) in pet_menus.iter().flat_map(|m| &m.tints) {
        let _ = item.set_checked(*t == tint);
    }
}

/// 밥 주기 방법 체크를 지금 설정에 맞춤 (체크 항목은 누를 때 스스로 뒤집히므로 늘 다시 맞춤)
pub fn sync_feed_mode(menu: &TrayMenu, mode: FeedMode) {
    let _ = menu.hand_mode.set_text(feed_mode_label(FeedMode::Hand, mode));
    let _ = menu.auto_mode.set_text(feed_mode_label(FeedMode::Auto, mode));
}

/// 밥 주기 방법 하위 메뉴 글자 (지금 쓰는 쪽에 ✓)
fn feed_mode_label(which: FeedMode, current: FeedMode) -> String {
    let name = match which {
        FeedMode::Hand => "✋ 손으로 주기",
        FeedMode::Auto => "🥣 그릇에 주기",
    };
    if which == current {
        format!("{name} ✓")
    } else {
        name.to_string()
    }
}

/// 🍅 뽀모도로 메뉴를 실제 상태로 다시 맞춤 (체크 항목은 누를 때 스스로 뒤집힘)
pub fn sync_focus(menu: &TrayMenu, running: bool, length: FocusLength) {
    let _ = menu.focus.set_text(focus_label(running));
    let _ = menu.focus_toggle.set_checked(running);
    let _ = menu.focus_short.set_checked(length == FocusLength::Short);
    let _ = menu.focus_long.set_checked(length == FocusLength::Long);
}

/// 집중 하위 메뉴 글자 (켜져 있으면 ✓)
fn focus_label(running: bool) -> &'static str {
    if running {
        "🍅 뽀모도로 ✓"
    } else {
        "🍅 뽀모도로"
    }
}

/// 좋아하는 음식 두 항목의 글자를 바꿈 (동물 교체)
pub fn set_favorite_label(menu: &TrayMenu, f: &FavoriteFood) {
    for item in &menu.favorite {
        let _ = item.set_text(favorite_label(f));
    }
}

/// 다른 사람이 정한 이름을 메뉴 글자로: 제어 문자(\t는 Windows에서 단축키 칸, \n 등)를 빼고,
/// &는 Windows에서 밑줄 단축키 표시라 두 번 씀
fn menu_text(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect::<String>().replace('&', "&&")
}

/// `👫 친구랑 놀기 ▸`을 다시 채움: 내 이름, 코드, 🗑️ 던지기 ▸, 친구별 하위 메뉴, 발견된 사람(누르면 친구 신청), 🎲 사다리타기 ▸
/// (+ 바깥 "🏡 집에 와" 넣고 빼기, 펫 하위 메뉴의 놀러 보내기 ▸)
pub fn fill_friends(app: &AppHandle, model: &FriendsMenu) {
    let submenu = &app.state::<AppState>().menu.friends;
    if let Err(e) = try_fill_friends(app, submenu, model) {
        eprintln!("failed to update friends menu: {e}");
    }
    if let Err(e) = sync_come_home(app, model) {
        eprintln!("failed to update the come-home item: {e}");
    }
    // 🐾🐾🐾 펫 하위 메뉴의 놀러 보내기 ▸ 도 (연결된 친구가 바뀌었으면 그 하위 메뉴만 새로 만듦)
    *app.state::<AppState>().menu.friends_model.lock().unwrap() = Some(model.clone());
    sync_pets(app, false);
}

/// 🍎 "⌨️ 타자 응원 — Mac 권한 켜기…"는 타자 응원이 켜져 있고 입력 모니터링 권한이 없을 때만 ⚙️ 설정에 있음
pub fn sync_typing_permission(menu: &TrayMenu, needed: bool) {
    let shown = menu.settings.get(TYPING_PERMISSION_ID).is_some();
    let _ = if needed && !shown {
        menu.settings.insert(&menu.typing_permission, TYPING_PERMISSION_POSITION)
    } else if !needed && shown {
        menu.settings.remove(&menu.typing_permission)
    } else {
        Ok(())
    };
}

/// 시스템 설정의 입력 모니터링 화면을 엶 (macOS만 — 다른 OS에는 그 항목이 생기지 않음)
fn open_input_monitoring() {
    if cfg!(target_os = "macos") {
        // open이 끝나기를 기다려 거둠 (메뉴 스레드는 막지 않음)
        std::thread::spawn(|| {
            let _ = std::process::Command::new("/usr/bin/open").arg(INPUT_MONITORING_URL).status();
        });
    }
}

/// "🏡 집에 와"는 내 펫이 친구 화면에 가 있을 때만 메뉴에 있음 (🏠 하우스 바로 아래 — 가 있는 펫 모두를 부름).
/// 🐾🐾🐾 둘 이상 가 있으면 "🏡 모두 집에 와" (한 마리씩은 펫 하위 메뉴에서)
fn sync_come_home(app: &AppHandle, model: &FriendsMenu) -> tauri::Result<()> {
    let menu = &app.state::<AppState>().menu;
    let shown = menu.menu.get(COME_HOME_ID).is_some();
    if model.away.is_empty() {
        if shown {
            menu.menu.remove(&menu.come_home)?;
        }
        return Ok(());
    }
    menu.come_home.set_text(come_home_label(model.away.len()))?;
    if !shown {
        let house_at = menu.menu.items()?.iter().position(|item| item.id() == HOUSE_ID);
        if let Some(at) = house_at {
            menu.menu.insert(&menu.come_home, at + 1)?;
        }
    }
    Ok(())
}

/// 맨 위 "집에 와" 글자: 둘 이상 가 있으면 "모두 집에 와"
pub fn come_home_label(away: usize) -> &'static str {
    if away >= 2 {
        "🏡 모두 집에 와"
    } else {
        "🏡 집에 와"
    }
}

/// 친구 하위 메뉴를 비우고 지금 상태로 다시 채움
fn try_fill_friends(app: &AppHandle, submenu: &Submenu<Wry>, model: &FriendsMenu) -> tauri::Result<()> {
    // 🎮 놀기 ▸ 의 혼자 놀기 항목(PLAY_FIXED개)은 그대로 두고 그 아래 친구 묶음만 다시 채움
    while submenu.remove_at(PLAY_FIXED)?.is_some() {}
    submenu.append(&PredefinedMenuItem::separator(app)?)?;
    submenu.append(&MenuItem::new(app, "👫 친구", false, None::<&str>)?)?;
    if !model.available {
        submenu.append(&MenuItem::new(app, "친구 찾기를 쓸 수 없어요", false, None::<&str>)?)?;
        return Ok(());
    }
    // 📱 한 번에 한 컴퓨터만 놂: 대기 중이면 알리고 이 컴퓨터로 가져올 수 있음
    if model.standby {
        submenu.append(&MenuItem::new(app, "📱 지금은 다른 컴퓨터에서 놀고 있어요", false, None::<&str>)?)?;
        submenu.append(&MenuItem::with_id(app, PLAY_HERE_ID, "📱 이 컴퓨터로 놀기", true, None::<&str>)?)?;
    }
    // 놀러 보내기는 펫 하위 메뉴 (🐾 <펫> ▸ 놀러 보내기 ▸ 친구)와 친구 하위 메뉴에
    let online: Vec<&FriendItem> = model.friends.iter().filter(|f| f.connected).collect();
    for f in &model.friends {
        let dot = if f.connected { "●" } else { "○" };
        // 내 다른 컴퓨터는 이름 뒤에 붙여 보임 (친구의 다른 컴퓨터는 그 친구와 한 줄)
        let tag = f.device.then_some("(내 컴퓨터)");
        let title = match tag {
            Some(tag) => format!("{dot} {} {tag}", menu_text(&f.name)),
            None => format!("{dot} {}", menu_text(&f.name)),
        };
        let [left, right, up, down] = visit::SIDE_CHOICES.map(|(side, key, label)| CheckMenuItem::with_id(app, format!("{SIDE_PREFIX}{key}:{}", f.id), label, true, f.side == side, None::<&str>));
        let (left, right, up, down) = (left?, right?, up?, down?);
        // 🐾🐾🐾 펫이 여럿이면 펫마다 "<펫> 보내기" (이 친구에게 지금 보낼 수 있는 펫만 누를 수 있음), 한 마리면 "놀러 보내기"
        let sends: Vec<MenuItem<Wry>> = if model.pets.len() > 1 {
            let mut list = Vec::new();
            for (i, (uid, name)) in model.pets.iter().enumerate() {
                let can = f.senders.get(i).copied().unwrap_or(false);
                list.push(MenuItem::with_id(app, format!("{SEND_PET_PREFIX}{uid}|{}", f.target), format!("{} 보내기", menu_text(name)), can, None::<&str>)?);
            }
            list
        } else {
            vec![MenuItem::with_id(app, format!("{SEND_PREFIX}{}", f.target), "놀러 보내기", f.can_send, None::<&str>)?]
        };
        // 편지를 실어 보내기: "놀러 보내기"와 같은 때만 누를 수 있음
        let letter = MenuItem::with_id(app, format!("{LETTER_PREFIX}{}", f.target), "편지 들려 보내기…", f.can_send, None::<&str>)?;
        let (bring_label, can_bring) = if f.visiting {
            (format!("{} 펫 이미 와 있어요", menu_text(&f.name)), false)
        } else {
            (format!("{} 펫 데리고 오기", menu_text(&f.name)), f.connected && model.room)
        };
        let bring = MenuItem::with_id(app, format!("{BRING_PREFIX}{}", f.target), bring_label, can_bring, None::<&str>)?;
        // 📱 연결 안 됐으면 코드 창 (다른 컴퓨터와 이미 연결돼 있으면 창이 먼저 끊으라고 알림), 연결된 그 컴퓨터면 끊기
        let device = if f.device {
            MenuItem::with_id(app, format!("{UNLINK_PREFIX}{}", f.id), "📱 연결 끊기 (내 컴퓨터)", true, None::<&str>)?
        } else {
            MenuItem::with_id(app, format!("{DEVICE_PREFIX}{}", f.id), "📱 내 다른 컴퓨터로 연결…", true, None::<&str>)?
        };
        let nickname = MenuItem::with_id(app, format!("{NICKNAME_PREFIX}{}", f.id), "이름 바꾸기…", true, None::<&str>)?;
        let unfriend = MenuItem::with_id(app, format!("{UNFRIEND_PREFIX}{}", f.id), "연결 끊기", true, None::<&str>)?;
        let sep = PredefinedMenuItem::separator(app)?;
        let sep2 = PredefinedMenuItem::separator(app)?;
        let friend = Submenu::new(app, title, true)?;
        for item in &sends {
            friend.append(item)?;
        }
        friend.append_items(&[&letter, &bring, &sep, &left, &right, &up, &down, &sep2, &device, &nickname, &unfriend])?;
        submenu.append(&friend)?;
    }
    for (id, name) in &model.strangers {
        submenu.append(&MenuItem::with_id(app, format!("{INVITE_PREFIX}{id}"), format!("{} — 친구 신청", menu_text(name)), true, None::<&str>)?)?;
    }
    if model.friends.is_empty() && model.strangers.is_empty() {
        submenu.append(&MenuItem::new(app, "같은 네트워크에 ScreenPet이 없어요", false, None::<&str>)?)?;
    }
    // 🗑️ 연결된 친구에게 쓰레기 10개 (연달아 눌러 다섯 번까지 쌓임)
    // (대기 중인 내 다른 컴퓨터에는 던지지 않음 — 보낼 수 없는 곳)
    let targets: Vec<&&FriendItem> = online.iter().filter(|f| f.can_throw).collect();
    let throw = Submenu::new(app, "🗑️ 쓰레기 10개 던지기", !targets.is_empty())?;
    for f in targets {
        throw.append(&MenuItem::with_id(app, format!("{THROW_VOLLEY_PREFIX}{}", f.target), menu_text(&f.name), true, None::<&str>)?)?;
    }
    submenu.append(&throw)?;
    // 🎲 사다리타기 ▸ (사다리를 모르는 예전 판 친구는 설정 화면에서 흐리게 보임)
    let new_game = MenuItem::with_id(app, LADDER_ID, "새 사다리…", model.ladder.open, None::<&str>)?;
    let last = MenuItem::with_id(app, LADDER_LAST_ID, "지난 결과", model.ladder.last, None::<&str>)?;
    let invites = CheckMenuItem::with_id(app, LADDER_INVITES_ID, "초대 받기", true, model.ladder.invites, None::<&str>)?;
    submenu.append(&Submenu::with_items(app, "🎲 사다리타기", true, &[&new_game, &last, &invites])?)?;
    // 👫 내 이름·코드 ▸: 친구들에게 보이는 내 이름 (누르면 바꾸기 창), 인터넷 친구 (중계 서버) 상태 한 줄·내 코드 보기·코드 입력, 📱 다른 컴퓨터 펫
    let me = Submenu::new(app, "👫 내 이름·친구 코드", true)?;
    me.append(&MenuItem::with_id(app, MY_NAME_ID, format!("내 이름: {} ✏️", menu_text(&model.my_name)), true, None::<&str>)?)?;
    let status = match model.relay {
        Some(true) => "인터넷 연결: 연결됨",
        Some(false) => "인터넷 연결: 끊김",
        None => "인터넷 연결: 꺼짐",
    };
    me.append(&MenuItem::new(app, status, false, None::<&str>)?)?;
    let relay_on = model.relay.is_some();
    me.append(&MenuItem::with_id(app, SHOW_CODE_ID, "친구 코드 보기", relay_on, None::<&str>)?)?;
    me.append(&MenuItem::with_id(app, ENTER_CODE_ID, "코드 입력…", relay_on, None::<&str>)?)?;
    if let Some(enabled) = model.bring_device {
        me.append(&MenuItem::with_id(app, BRING_DEVICE_ID, "📱 다른 컴퓨터 펫 데리고 오기", enabled, None::<&str>)?)?;
    }
    submenu.append(&me)?;
    Ok(())
}

/// 하우스 항목 글자: 밖에 있으면 "🏠 하우스", 하우스 안(또는 가는 중)이면 "🏠 하우스에서 나오기"
pub fn house_label(housed: bool) -> &'static str {
    if housed {
        "🏠 하우스에서 나오기"
    } else {
        "🏠 하우스"
    }
}

/// 좋아하는 음식 항목 글자
pub fn favorite_label(f: &FavoriteFood) -> String {
    format!("{} {}", f.name, f.emoji)
}

/// 📮 트레이 "📮 건의함" 글자 (개발자 컴퓨터는 안 읽은 수를 붙임)
pub fn board_label(unread: usize) -> String {
    if unread == 0 {
        "📮 건의함".to_string()
    } else {
        format!("📮 건의함 ({unread})")
    }
}

/// 📬 편지를 든 펫(로컬 손님)을 우클릭하면: 개발자 건의함 열기
pub fn letter_guest_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let read = MenuItem::with_id(app, MAILBOX_ID, "📬 편지 읽기", true, None::<&str>)?;
    Menu::with_items(app, &[&read])
}

/// 손님을 우클릭하면 뜨는 메뉴: "<주인>에게 돌려보내기" (누르면 손 흔들고 집으로), "편지 써서 돌려보내기…" (답장 창), 그리고 연결된 내 친구마다
/// "<친구>에게 보내기" (targets = 주인을 뺀 (id, 이름)). 메뉴 이벤트는 앱 전체용 처리기(트레이의 on_menu_event)로 옴
pub fn guest_menu(app: &AppHandle, label: &str, owner: &str, can_grow: bool, targets: &[(String, String)]) -> tauri::Result<Menu<Wry>> {
    let item = MenuItem::with_id(app, format!("{SEND_HOME_PREFIX}{label}"), format!("{}에게 돌려보내기", menu_text(owner)), true, None::<&str>)?;
    let reply = MenuItem::with_id(app, format!("{REPLY_PREFIX}{label}"), "편지 써서 돌려보내기…", true, None::<&str>)?;
    // 주인이 성장 멈추기를 켠 동물은 밥 주기로 키우지 않음 (흐리게, 이유를 적어서)
    let feed_text = if can_grow { "🍚 밥 주기 (잠깐 커져요)" } else { "🍚 밥 주기 (🔒 성장 멈춤 중이에요)" };
    let feed = MenuItem::with_id(app, format!("{FEED_GUEST_PREFIX}{label}"), feed_text, can_grow, None::<&str>)?;
    let menu = Menu::with_items(app, &[&feed, &item, &reply])?;
    if !targets.is_empty() {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }
    for (id, name) in targets {
        menu.append(&MenuItem::with_id(app, format!("{SEND_ON_PREFIX}{label}|{id}"), format!("{}에게 보내기", menu_text(name)), true, None::<&str>)?)?;
    }
    Ok(menu)
}

/// 🐾🐾🐾 내 펫이 보이는 창들: 하우스 안이거나 친구 화면에 가 있는 펫은 빼고 (그 펫 창은 숨어 있어야 함).
/// 게임 루프가 아직 펫 목록을 적기 전이면 첫 펫 창 (예전처럼 하우스·놀러 감 여부로)
fn own_windows(app: &AppHandle) -> Vec<WebviewWindow> {
    let state = app.state::<AppState>();
    let views = state.own.lock().unwrap().clone();
    if views.is_empty() {
        let out = state.housed.load(Ordering::Relaxed) || state.away.load(Ordering::Relaxed);
        return if out { Vec::new() } else { app.get_webview_window(OWN_LABEL).into_iter().collect() };
    }
    views.iter().filter(|v| !v.resting && !v.housed && !v.away).filter_map(|v| app.get_webview_window(&v.label)).collect()
}

/// 손님 동물 창들
fn guest_windows(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows().into_iter().filter(|(label, _)| slots::is_guest_label(label)).map(|(_, w)| w).collect()
}

/// 밥그릇·쿠키(prop-), 손에 든 음식(hand-), 물건(object-) 창
fn effect_windows(app: &AppHandle) -> Vec<WebviewWindow> {
    /// 효과 창 라벨 앞부분
    const PREFIXES: [&str; 3] = ["prop-", "hand-", "object-"];
    app.webview_windows().into_iter().filter(|(label, _)| PREFIXES.iter().any(|p| label.starts_with(p))).map(|(_, w)| w).collect()
}

/// 숨기기 / 보이기 항목 글자: 숨겨 둔 동안엔 "보이기", 보이는 동안엔 "숨기기" (누르면 할 일)
pub fn toggle_label(hidden: bool) -> &'static str {
    if hidden {
        "🐾 보이기"
    } else {
        "🙈 숨기기"
    }
}

/// 내 동물 창들(펫이 사는 집이 있으면 그 집 창들도)과 손님 창을 모두 보임. 집은 지금 그 집 자리에 다시 놓음
pub fn show_all(app: &AppHandle) {
    app.state::<AppState>().hidden.store(false, Ordering::Relaxed);
    let _ = app.state::<AppState>().menu.toggle.set_text(toggle_label(false));
    crate::house::show_occupied(app);
    for w in own_windows(app).into_iter().chain(guest_windows(app)).chain(effect_windows(app)) {
        crate::overlay::show_quietly(&w);
    }
}

/// 숨기기 / 보이기: 숨겨 둔 상태를 뒤집음 (손님 창도 같이). 보이는 창으로 정하지 않음 —
/// 내 동물이 놀러 가 있고 손님도 없으면 보이는 창이 없어도 "숨기기"다
fn toggle_windows(app: &AppHandle) {
    if crate::windows_hidden(app) {
        show_all(app);
    } else {
        // 숨겨 둔 동안 게임 루프가 다시 보이지 않게 먼저 적음
        app.state::<AppState>().hidden.store(true, Ordering::Relaxed);
        let _ = app.state::<AppState>().menu.toggle.set_text(toggle_label(true));
        // 집은 동물이 달려가는 동안에도 보임
        for w in own_windows(app).into_iter().chain(crate::house::windows(app)).chain(guest_windows(app)).chain(effect_windows(app)) {
            crate::overlay::hide_quietly(&w);
        }
    }
}

/// 게임 루프에 입력을 보냄
fn send(app: &AppHandle, input: Input) {
    app.state::<AppState>().send(input);
}

/// 펫 하위 메뉴에서 누른 항목: 그 펫을 고른 펫으로 하고 (좋아하는 음식 글자 등) 할 일을 보냄 — 할 일도 펫 라벨을 들고 가서, 그새 없어진 펫이면 아무 일 없음
fn send_to_pet(app: &AppHandle, label: &str, input: Input) {
    send(app, Input::PickPet(label.to_string()));
    send(app, input);
}

/// 트레이 메뉴 전체를 만듦 (설정·네트워크 상태에 맞춘 처음 모습 — 펫 하위 메뉴·🎮 조작은 게임 루프가 펫 목록으로 끼움 (sync_pets)).
/// 나무는 docs/superpowers/specs/2026-11-26-tray-menu.md: danni | 펫마다 ▸ · 🐾 펫 추가 ▸ | 🍚 밥 주기 ▸ · 🏠 하우스 · (🏡 집에 와) · 🎮 조작 ·
/// 🙈 숨기기 · 🍅 뽀모도로 ▸ | 🎮 놀기 ▸ (혼자 + 👫 친구) | ⚙️ 설정 ▸ · ℹ️ 도움말·건의 ▸ | 🔄 새로고침 · ♻️ 재시작 · 🚪 종료
pub fn build(app: &AppHandle, pets: &[PetEntry], favorite: &FavoriteFood, housed: bool, feed_mode: FeedMode, dev: bool) -> tauri::Result<TrayMenu> {
    // 밥·좋아하는 음식·특식은 많이, 간식은 조금 자라게 함. 간식·물은 언제든 (배불러도) 받음
    // 방법을 고르고 음식을 고르는 걸 한 번에 (메뉴는 누르면 닫히므로): 손으로 주기 ▸ 음식 / 그릇에 주기 ▸ 음식.
    // 손으로: 음식이 커서 끝에 붙어 동물 입에 갖다 대면 먹음. 그릇에: 그릇이 놓임. 물은 늘 물그릇
    let mut favs = Vec::new();
    let mut by_mode = Vec::new();
    for (mode, tag) in [(FeedMode::Hand, "hand"), (FeedMode::Auto, "auto")] {
        let meal = MenuItem::with_id(app, format!("feed:{tag}:meal"), "밥 🍚", true, None::<&str>)?;
        let fav = MenuItem::with_id(app, format!("feed:{tag}:favorite"), favorite_label(favorite), true, None::<&str>)?;
        let special = MenuItem::with_id(app, format!("feed:{tag}:special"), "특식 🍱", true, None::<&str>)?;
        let snack = MenuItem::with_id(app, format!("feed:{tag}:snack"), "간식 🍪", true, None::<&str>)?;
        by_mode.push(Submenu::with_items(app, feed_mode_label(mode, feed_mode), true, &[&meal, &fav, &special, &snack])?);
        favs.push(fav);
    }
    let water = MenuItem::with_id(app, "feed:water", "물 💧", true, None::<&str>)?;
    let auto_mode = by_mode.pop().expect("auto submenu");
    let hand_mode = by_mode.pop().expect("hand submenu");
    let fav_auto = favs.pop().expect("auto favorite");
    let fav_hand = favs.pop().expect("hand favorite");
    let feed = Submenu::with_items(app, "🍚 밥 주기", true, &[&hand_mode, &auto_mode, &PredefinedMenuItem::separator(app)?, &water])?;
    let house = MenuItem::with_id(app, HOUSE_ID, house_label(housed), true, None::<&str>)?;
    let split_house = MenuItem::with_id(app, SPLIT_HOUSE_ID, "🏘️ 집 따로 짓기", false, None::<&str>)?;
    let weather = CheckMenuItem::with_id(app, WEATHER_ID, "🌨️ 날씨 효과", true, false, None::<&str>)?;
    // ☀️ 실제 날씨는 중계 서버가 30분마다 받아 오는 고른 도시의 날씨 (real_weather.rs) — 게임 루프가 설정으로 체크를 맞춤
    let weather_real = CheckMenuItem::with_id(app, WEATHER_REAL_ID, weather_real_label(Place::default()), true, true, None::<&str>)?;
    let weather_season = CheckMenuItem::with_id(app, WEATHER_SEASON_ID, "📅 계절 날씨", true, false, None::<&str>)?;
    // 📍 날씨 지역 ▸ 은 날씨 종류 ▸ 옆 (⚙️ 설정 바로 아래 — 메뉴 깊이 둘까지)
    let places_menu = Submenu::new(app, "📍 날씨 지역", true)?;
    let mut places = Vec::new();
    for place in Place::ALL {
        let item = CheckMenuItem::with_id(app, format!("{WEATHER_PLACE_PREFIX}{}", place.id()), place.label(), true, place.is_default(), None::<&str>)?;
        places_menu.append(&item)?;
        places.push((item, place));
    }
    let weather_kind = Submenu::with_items(app, "🌦️ 날씨 종류", true, &[&weather_real, &weather_season, &PredefinedMenuItem::separator(app)?])?;
    // 직접 고른 날씨는 달력·실제 날씨와 상관없이 계속 옴 (real_weather::weather_now)
    let mut weather_manual = Vec::new();
    for source in WeatherSource::MANUAL {
        let item = CheckMenuItem::with_id(app, format!("{WEATHER_SRC_PREFIX}{}", source.id()), source.label(), true, false, None::<&str>)?;
        weather_kind.append(&item)?;
        weather_manual.push((item, source));
    }
    let broom = CheckMenuItem::with_id(app, BROOM_ID, "🧹 빗자루", true, false, None::<&str>)?;
    let cursor_play = CheckMenuItem::with_id(app, CURSOR_PLAY_ID, CURSOR_PLAY_LABEL, true, true, None::<&str>)?;
    let poop = CheckMenuItem::with_id(app, POOP_ID, POOP_LABEL, true, true, None::<&str>)?;
    let typing_cheer = CheckMenuItem::with_id(app, TYPING_CHEER_ID, TYPING_CHEER_LABEL, true, true, None::<&str>)?;
    let typing_permission = MenuItem::with_id(app, TYPING_PERMISSION_ID, TYPING_PERMISSION_LABEL, true, None::<&str>)?;
    let focus_toggle = CheckMenuItem::with_id(app, FOCUS_TOGGLE_ID, "집중 시작", true, false, None::<&str>)?;
    let focus_short = CheckMenuItem::with_id(app, FOCUS_SHORT_ID, "25분 집중 · 5분 쉬기", true, true, None::<&str>)?;
    let focus_long = CheckMenuItem::with_id(app, FOCUS_LONG_ID, "50분 집중 · 10분 쉬기", true, false, None::<&str>)?;
    let focus = Submenu::with_items(app, focus_label(false), true, &[&focus_toggle, &PredefinedMenuItem::separator(app)?, &focus_short, &focus_long])?;
    let timeline = MenuItem::with_id(app, TIMELINE_ID, "🕐 최근 한 시간", true, None::<&str>)?;
    let dodge = MenuItem::with_id(app, DODGE_ID, "💩 똥피하기", true, None::<&str>)?;
    // 놀러 가 있는 펫이 있을 때만 하우스 아래에 끼어듦 (sync_come_home — 둘 이상이면 "모두 집에 와")
    let come_home = MenuItem::with_id(app, COME_HOME_ID, come_home_label(1), true, None::<&str>)?;
    // 🐾 펫 추가 ▸ 동물들 (꽉 차면 흐림)
    let add_menu = Submenu::new(app, "🐾 펫 추가", true)?;
    for row in menu_rows(pets, |p| p.id.as_str()) {
        match row {
            MenuRow::Header(g) => add_menu.append(&MenuItem::new(app, g.label(), false, None::<&str>)?)?,
            MenuRow::Item(p) => add_menu.append(&MenuItem::with_id(app, format!("{ADD_PET_PREFIX}{}", p.id), &p.manifest.name, true, None::<&str>)?)?,
        }
    }
    let toggle = MenuItem::with_id(app, TOGGLE_ID, toggle_label(false), true, None::<&str>)?;
    let help = MenuItem::with_id(app, "help", "❓ 도움말", true, None::<&str>)?;
    let feedback = MenuItem::with_id(app, FEEDBACK_ID, "💌 개발자에게 건의하기…", true, None::<&str>)?;
    let board = MenuItem::with_id(app, BOARD_ID, board_label(0), true, None::<&str>)?;
    let mailbox = dev.then(|| board.clone());
    let update = MenuItem::with_id(app, UPDATE_ID, "⬆️ 업데이트", true, None::<&str>)?;
    let refresh = MenuItem::with_id(app, REFRESH_ID, "🔄 새로고침", true, None::<&str>)?;
    let restart = MenuItem::with_id(app, RESTART_ID, "♻️ 재시작", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "🚪 종료", true, None::<&str>)?;
    let easter_egg = MenuItem::with_id(app, EASTER_EGG_ID, format!("{EASTER_EGG_LABEL} (v{})", env!("CARGO_PKG_VERSION")), false, None::<&str>)?;
    let objects_menu = crate::objects::build_menu(app)?;
    // 🚗 탈것 꺼내기 ▸ (vehicles.rs)
    let vehicles_menu = crate::vehicles::build_menu(app)?;
    // 🎮 놀기 ▸ = 혼자 놀기 (PLAY_FIXED개) + 친구 묶음 (게임 루프가 네트워크를 시작한 뒤 fill_friends가 채움). 🎮 조작은 맨 위 (sync_control)
    let play = Submenu::with_items(app, "🎮 놀기", true, &[&objects_menu, &vehicles_menu, &dodge, &timeline])?;
    play.append(&PredefinedMenuItem::separator(app)?)?;
    play.append(&MenuItem::new(app, "👫 친구를 찾는 중…", false, None::<&str>)?)?;
    let friends = play.clone();
    let sizes = MenuItem::with_id(app, SIZES_ID, "📏 크기 조절…", true, None::<&str>)?;
    let opacity = MenuItem::with_id(app, OPACITY_ID, "👻 투명도…", true, None::<&str>)?;
    // 처음엔 켜져 있음 — 게임 루프가 설정(처음이면 켜기)으로 다시 맞춤
    let autostart = CheckMenuItem::with_id(app, AUTOSTART_ID, "🚀 컴퓨터 켜면 자동 실행", true, true, None::<&str>)?;
    let lumos_light = CheckMenuItem::with_id(app, LUMOS_LIGHT_ID, LUMOS_LIGHT_LABEL, true, false, None::<&str>)?;
    // 📊 처음엔 꺼져 있음 — 게임 루프가 설정(답했으면 그 답)으로 다시 맞춤
    let pet_stats = CheckMenuItem::with_id(app, STATS_ID, STATS_LABEL, true, false, None::<&str>)?;
    let sep = || PredefinedMenuItem::separator(app);
    let (s1, s2, s3) = (sep()?, sep()?, sep()?);
    let settings = Submenu::with_items(app, "⚙️ 설정", true, &[&weather, &weather_kind, &places_menu, &s1, &poop, &cursor_play, &typing_cheer, &lumos_light, &s2, &sizes, &opacity, &s3, &autostart, &pet_stats])?;
    // ℹ️ 도움말·건의 ▸ (📊 펫 통계는 개발자 컴퓨터에만 — 📮 건의함 바로 밑)
    let whats_new = MenuItem::with_id(app, WHATS_NEW_ID, "✨ 업데이트 소식", true, None::<&str>)?;
    let info = Submenu::with_items(app, "ℹ️ 도움말·건의", true, &[&help, &whats_new, &feedback, &board])?;
    if dev {
        info.append(&MenuItem::with_id(app, STATS_VIEW_ID, "📊 펫 통계", true, None::<&str>)?)?;
    }
    info.append(&update)?;

    // 트레이와 펫 우클릭은 같은 메뉴. 펫 하위 메뉴는 PETS_POSITION부터 (sync_pets), "집에 와"는 놀러 가 있을 때만 하우스 아래 (sync_come_home),
    // 🎮 조작은 숨기기 바로 위 (sync_control)
    let menu = Menu::new(app)?;
    menu.append(&easter_egg)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&add_menu)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&feed)?;
    menu.append(&house)?;
    menu.append(&split_house)?;
    menu.append(&toggle)?;
    menu.append(&focus)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    // 🧹 빗자루는 거미줄 치우느라 자주 써서 놀기 ▸ 밖 최상위에
    menu.append(&broom)?;
    menu.append(&play)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&settings)?;
    menu.append(&info)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&refresh)?;
    menu.append(&restart)?;
    menu.append(&quit)?;

    // 트레이의 메뉴 이벤트 처리기는 앱 전체용이라 우클릭(popup_menu)으로 띄운 같은 메뉴도 여기로 옴.
    // 메인 스레드: 입력만 보냄 (메뉴를 바꾸면 메인 스레드가 스스로를 기다릴 수 있음 — 메뉴는 게임 루프가 맞춤)
    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().cloned().expect("bundle icon"))
        .tooltip("ScreenPet")
        .menu(&menu)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            // 게임 루프가 돌보기 상태를 저장한 뒤 종료함 (루프가 없으면 바로 종료)
            "quit" => {
                if app.state::<AppState>().tx.lock().unwrap().send(Input::Quit).is_err() {
                    app.exit(0);
                }
            }
            // 종료처럼 저장한 뒤 다시 띄움 (루프가 없으면 바로)
            RESTART_ID => {
                if app.state::<AppState>().tx.lock().unwrap().send(Input::Restart).is_err() {
                    app.request_restart();
                }
            }
            REFRESH_ID => send(app, Input::Refresh),
            TOGGLE_ID => toggle_windows(app),
            "help" => send(app, Input::ShowHelp),
            FEEDBACK_ID => send(app, Input::ShowFeedback),
            MAILBOX_ID => send(app, Input::ShowMailbox),
            BOARD_ID => send(app, if dev { Input::ShowMailbox } else { Input::ShowBoard }),
            AUTOSTART_ID => send(app, Input::ToggleAutostart),
            STATS_ID => send(app, Input::ToggleStats),
            STATS_VIEW_ID => send(app, Input::ShowPetStats),
            UPDATE_ID => crate::update::on_click(app),
            TIMELINE_ID => send(app, Input::ShowTimeline),
            WHATS_NEW_ID => send(app, Input::ShowWhatsNew),
            DODGE_ID => send(app, Input::ShowDodge),
            "feed:water" => send(app, Input::Feed { food: Food::Water, label: None }),
            HOUSE_ID => send(app, Input::ToggleHouse),
            SPLIT_HOUSE_ID => send(app, Input::SplitHouses),
            CURSOR_PLAY_ID => send(app, Input::ToggleCursorPlay),
            TYPING_CHEER_ID => send(app, Input::ToggleTypingCheer),
            TYPING_PERMISSION_ID => open_input_monitoring(),
            SIZES_ID => send(app, Input::ShowSizes),
            OPACITY_ID => send(app, Input::ShowOpacity),
            POOP_ID => send(app, Input::TogglePoop),
            LUMOS_LIGHT_ID => send(app, Input::ToggleLumosLight),
            WEATHER_ID => send(app, Input::ToggleWeather),
            WEATHER_REAL_ID => send(app, Input::SetWeatherSource(WeatherSource::Real)),
            WEATHER_SEASON_ID => send(app, Input::SetWeatherSource(WeatherSource::Season)),
            BROOM_ID => send(app, Input::ToggleBroom),
            FOCUS_TOGGLE_ID => send(app, Input::ToggleFocus),
            FOCUS_SHORT_ID => send(app, Input::SetFocusLength(FocusLength::Short)),
            FOCUS_LONG_ID => send(app, Input::SetFocusLength(FocusLength::Long)),
            other if crate::objects::handle_menu(app, other) => {}
            other if crate::vehicles::handle_menu(app, other) => {}
            other => {
                let net = |input| send(app, Input::Net(input));
                if let Some(label) = other.strip_prefix(FEED_GUEST_PREFIX) {
                    send(app, Input::FeedGuest { label: label.to_string() });
                } else if let Some(label) = other.strip_prefix(SEND_HOME_PREFIX) {
                    send(app, Input::SendHome { label: label.to_string() });
                } else if let Some(label) = other.strip_prefix(REPLY_PREFIX) {
                    net(NetInput::EditReply(label.to_string()));
                } else if let Some((label, friend)) = other.strip_prefix(SEND_ON_PREFIX).and_then(|r| r.split_once('|')) {
                    net(NetInput::SendOn { label: label.to_string(), friend: friend.to_string() });
                } else if other == PLAY_HERE_ID {
                    net(NetInput::PlayHere);
                } else if other == BRING_DEVICE_ID {
                    net(NetInput::BringDevicePet);
                } else if other == COME_HOME_ID {
                    net(NetInput::ComeHome(None));
                } else if let Some(uid) = other.strip_prefix(COME_HOME_PREFIX) {
                    net(NetInput::ComeHome(Some(uid.to_string())));
                } else if let Some((uid, id)) = other.strip_prefix(SEND_PET_PREFIX).or_else(|| other.strip_prefix(PET_SEND_PREFIX)).and_then(|r| r.split_once('|')) {
                    send(app, Input::SendPet { uid: uid.to_string(), friend: id.to_string() });
                } else if let Some((label, id)) = other.strip_prefix(KIND_PREFIX).and_then(|r| r.split_once('|')) {
                    // 🐾🐾🐾 그 펫의 종류를 바꿈 (체크는 게임 루프가 다시 맞춤 — 누른 항목은 스스로 뒤집힘)
                    if let Some(entry) = app.state::<AppState>().pets.iter().find(|p| p.id == id).cloned() {
                        send_to_pet(app, label, Input::SetPet { entry, remote: false, label: Some(label.to_string()) });
                    }
                } else if let Some(label) = other.strip_prefix(CONTROL_PREFIX) {
                    send_to_pet(app, label, Input::ToggleControl(label.to_string()));
                } else if let Some(label) = other.strip_prefix(LOCK_PREFIX) {
                    send_to_pet(app, label, Input::ToggleLock(label.to_string()));
                } else if let Some(label) = other.strip_prefix(RESET_PREFIX) {
                    send_to_pet(app, label, Input::ResetGrowth(label.to_string()));
                } else if let Some(label) = other.strip_prefix(LET_GO_PREFIX) {
                    send_to_pet(app, label, Input::RemovePet(label.to_string()));
                } else if let Some(label) = other.strip_prefix(REST_PREFIX) {
                    send(app, Input::RestPet(label.to_string()));
                } else if let Some(uid) = other.strip_prefix(WAKE_PREFIX) {
                    send(app, Input::WakePet(uid.to_string()));
                } else if let Some(uid) = other.strip_prefix(LET_GO_REST_PREFIX) {
                    send(app, Input::LetGoResting(uid.to_string()));
                } else if let Some(id) = other.strip_prefix(ADD_PET_PREFIX) {
                    if let Some(entry) = app.state::<AppState>().pets.iter().find(|p| p.id == id).cloned() {
                        send(app, Input::AddPet(entry));
                    }
                } else if other == LADDER_ID {
                    net(NetInput::LadderOpen);
                } else if other == LADDER_LAST_ID {
                    net(NetInput::LadderShowLast);
                } else if other == LADDER_INVITES_ID {
                    net(NetInput::ToggleLadderInvites);
                } else if other == SHOW_CODE_ID {
                    net(NetInput::ShowCode);
                } else if other == ENTER_CODE_ID {
                    net(NetInput::EnterCode);
                } else if other == MY_NAME_ID {
                    net(NetInput::EditMyName);
                } else if let Some(id) = other.strip_prefix(SEND_PREFIX) {
                    net(NetInput::SendTo(id.to_string()));
                } else if let Some(id) = other.strip_prefix(LETTER_PREFIX) {
                    net(NetInput::EditLetter(id.to_string()));
                } else if let Some(id) = other.strip_prefix(BRING_PREFIX) {
                    net(NetInput::BringPet(id.to_string()));
                } else if let Some(id) = other.strip_prefix(THROW_VOLLEY_PREFIX) {
                    send(app, Input::Object(crate::objects::ObjectInput::ThrowVolley(id.to_string())));
                } else if let Some(id) = other.strip_prefix(DEVICE_PREFIX) {
                    net(NetInput::LinkDevice(id.to_string()));
                } else if let Some(id) = other.strip_prefix(UNLINK_PREFIX) {
                    net(NetInput::UnlinkDevice(id.to_string()));
                } else if let Some(id) = other.strip_prefix(NICKNAME_PREFIX) {
                    net(NetInput::EditNickname(id.to_string()));
                } else if let Some(id) = other.strip_prefix(INVITE_PREFIX) {
                    net(NetInput::Invite(id.to_string()));
                } else if let Some((side, id)) = other.strip_prefix(SIDE_PREFIX).and_then(|r| r.split_once(':')).and_then(|(k, id)| Some((visit::side_choice(k)?, id))) {
                    net(NetInput::SetSide { id: id.to_string(), side });
                } else if let Some(id) = other.strip_prefix(UNFRIEND_PREFIX) {
                    net(NetInput::Unfriend(id.to_string()));
                } else if let Some((mode, food)) = other.strip_prefix("feed:").and_then(|rest| rest.split_once(':')) {
                    // 방법을 기억하고 (배고플 때 고르기도 따름) 바로 먹임
                    let mode = if mode == "hand" { FeedMode::Hand } else { FeedMode::Auto };
                    let food = Food::from_name(food).unwrap_or(Food::Snack);
                    send(app, Input::SetFeedMode(mode));
                    send(app, Input::Feed { food, label: None });
                } else if let Some(source) = other.strip_prefix(WEATHER_SRC_PREFIX).and_then(WeatherSource::from_id) {
                    send(app, Input::SetWeatherSource(source));
                } else if let Some(place) = other.strip_prefix(WEATHER_PLACE_PREFIX).and_then(Place::from_id) {
                    send(app, Input::SetWeatherPlace(place));
                } else if let Some(tint) = other.strip_prefix(TINT_PREFIX).and_then(|r| r.split_once('|')).and_then(|(_, t)| BodyTint::from_id(t)) {
                    // 색은 하나 (흐물이 펫 모두) — 체크는 게임 루프가 다시 맞춤
                    send(app, Input::SetTint(tint));
                }
            }
        })
        .build(app)?;
    Ok(TrayMenu {
        menu,
        favorite: [fav_hand, fav_auto],
        house,
        split_house,
        cursor_play,
        typing_cheer,
        typing_permission,
        settings,
        poop,
        lumos_light,
        weather,
        weather_real,
        weather_season,
        weather_manual,
        places,
        broom,
        focus,
        focus_toggle,
        focus_short,
        focus_long,
        pet_menus: Default::default(),
        friends_model: Default::default(),
        tint: Default::default(),
        mailbox,
        autostart,
        pet_stats,
        update,
        friends,
        info,
        bell: Default::default(),
        control: Default::default(),
        come_home,
        add_menu,
        hand_mode,
        auto_mode,
        toggle: toggle.clone(),
    })
}
