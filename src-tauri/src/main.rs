//! ScreenPet 데스크톱 앱 진입점임 (Tauri 2).
//! `main`이 설정·동물 목록을 읽고 창·트레이·게임 루프 스레드를 띄우며, 웹뷰가 부르는 `#[tauri::command]`들을 등록함.
//! 웹뷰 → 앱 입력은 [`AppState::send`]로 게임 루프(`game_loop`)에 넘기고, 앱 → 웹뷰는 각 모듈이 이벤트로 보냄.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod dodge;
mod board;
mod feedback;
mod mailbox;
mod game_loop;
mod help;
mod house;
mod ladder;
mod network;
mod objects;
mod opacity;
mod overlay;
mod pages;
mod pet_stats;
mod whats_new;
mod pets;
mod presence;
mod prop;
mod sizes;
mod sleigh;
mod slots;
mod timeline;
mod tray;
mod update;
mod vehicles;
mod trail;
mod weather;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;
use std::time::Duration;

use game_loop::Input;
use house::HouseState;
use network::{NetInput, PairView};
use pets::PetEntry;
use screenpet_core::care::Food;
use screenpet_core::config;
use slots::{Role, SlotInfo, OWN_LABEL};
use tauri::{AppHandle, Manager, State, WebviewWindow};

/// 설정이 없을 때 처음 데려오는 동물
const DEFAULT_PET: &str = "cat";

/// 모든 커맨드가 같이 쓰는 앱 상태임 (Tauri `manage`)
pub struct AppState {
    /// 게임 루프로 입력을 보내는 통로
    pub tx: Mutex<Sender<Input>>,
    /// 고를 수 있는 동물들
    pub pets: Vec<PetEntry>,
    /// 설정 폴더
    pub config_dir: PathBuf,
    /// 창 라벨별 동물과 크기 — 게임 루프가 단계 변경·손님 생성/제거 때 갱신 (웹뷰 첫 로드용 `slot_info`)
    pub slots: Mutex<HashMap<String, SlotInfo>>,
    /// 트레이와 우클릭에 같이 쓰는 메뉴
    pub menu: tray::TrayMenu,
    /// 집 창마다 보이는 상태 (집 번호 순, house::LABELS만큼) — 게임 루프가 갱신 (하우스 웹뷰 첫 로드용·집 크기)
    pub house: Mutex<Vec<HouseState>>,
    /// 동물이 하우스 안에 있음 — 게임 루프가 갱신 (트레이 숨기기/보이기가 어느 창을 다룰지)
    pub housed: AtomicBool,
    /// 내 동물이 친구 화면에 가 있음 — 게임 루프가 갱신 (그동안 펫 창은 숨긴 채로 둠)
    pub away: AtomicBool,
    /// 짝맞추기 창에 보이는 상태 — 게임 루프가 갱신 (짝맞추기 웹뷰 첫 로드용)
    pub pair: Mutex<PairView>,
    /// 직접 주기 중 (음식이 커서에 붙어 있음) — 게임 루프가 갱신. 그동안 내 동물 우클릭은 메뉴 대신 음식 거두기
    pub hand_feeding: AtomicBool,
    /// 트레이 "숨기기 / 보이기"로 모두 숨겨 둠 — 그동안 새로 뜨거나 다시 나타나는 창(동물·그릇·침 자국)도 숨긴 채로
    pub hidden: AtomicBool,
    /// 🐾🐾🐾 고른 내 펫 (창 라벨 — 펫을 우클릭·클릭하거나 펫 하위 메뉴 항목을 누르면 그 펫. 처음엔 첫 펫): 밥 주기 ▸ 좋아하는 음식 글자, 배부를 때 그릇 받는 펫
    pub picked: Mutex<String>,
    /// 🐾🐾🐾 내 펫들의 지금 모습 (메뉴·숨기기/보이기용) — 게임 루프가 바뀔 때만 갱신
    pub own: Mutex<Vec<tray::OwnView>>,
}

impl AppState {
    /// 게임 루프로 보냄 (루프가 끝났으면 버려짐)
    pub fn send(&self, input: Input) {
        let _ = self.tx.lock().unwrap().send(input);
    }
}

/// 사용자가 트레이로 모두 숨겨 둠
pub fn windows_hidden(app: &AppHandle) -> bool {
    app.try_state::<AppState>().is_some_and(|s| s.hidden.load(Ordering::Relaxed))
}

/// 내 동물이나 손님이 보이는 창
fn is_pet_window(label: &str) -> bool {
    slots::is_own_label(label) || slots::is_guest_label(label)
}

/// 창의 동물을 눌렀음 — 부른 창의 라벨로 어느 동물인지 찾음
#[tauri::command]
fn pointer_down(window: WebviewWindow, state: State<AppState>) {
    if is_pet_window(window.label()) {
        state.send(Input::PointerDown { label: window.label().to_string() });
    }
}

/// 🖱️ 펫 창의 클릭 받는 곳 (창 안 CSS px = 논리 px): 게임 루프가 커서가 그 밖이면 창을 클릭 통과로 둠
#[tauri::command]
fn hit_box(window: WebviewWindow, state: State<AppState>, x: f64, y: f64, w: f64, h: f64) {
    let label = window.label().to_string();
    if is_pet_window(&label) && [x, y, w, h].iter().all(|v| v.is_finite()) && w > 0.0 && h > 0.0 {
        state.send(Input::HitBox { label, rect: screenpet_core::geom::Rect::new(x, y, x + w, y + h) });
    }
}

/// 펫 창이 편지 말풍선을 펼침(open) / 접음 — 게임 루프가 창을 위로 키우거나 줄임
/// (손님이 들고 온 편지 / 돌아온 내 동물이 들고 온 답장)
#[tauri::command]
fn note_space(window: WebviewWindow, state: State<AppState>, open: bool) {
    let label = window.label().to_string();
    if is_pet_window(&label) {
        state.send(Input::NoteSpace { label, open });
    }
}

/// 부른 창의 동물·단계·크기·역할·지금 모습 (웹뷰 첫 로드용 — 첫 pet-render는 웹뷰가 듣기 전에 지나갔을 수 있음).
/// 하우스 창만 다른 창을 물음: label "pet" = 내 동물의 지금 모습
#[tauri::command]
fn slot_info(window: WebviewWindow, state: State<AppState>, label: Option<String>) -> Result<SlotInfo, String> {
    let label = if house::is_label(window.label()) { label.filter(|l| slots::is_own_label(l)).unwrap_or_else(|| window.label().to_string()) } else { window.label().to_string() };
    state.slots.lock().unwrap().get(&label).cloned().ok_or_else(|| format!("no pet for window {label}"))
}

/// 하우스 창의 지금 상태 (웹뷰 첫 로드용)
#[tauri::command]
fn house_state(window: WebviewWindow, state: State<AppState>) -> Result<HouseState, String> {
    let Some(i) = house::index_of_label(window.label()) else {
        return Err("wrong window".into());
    };
    Ok(state.house.lock().unwrap().get(i).cloned().unwrap_or_else(HouseState::empty))
}

/// 집 창에서 집을 끌기 시작했음 — 집 창이 부른 것만 받음
#[tauri::command]
fn house_drag_start(window: WebviewWindow) {
    if house::is_label(window.label()) {
        house::start_drag(window.app_handle(), window.label());
    }
}

/// 하우스 창을 눌렀음 — 배고프면 음식 고르기, 아니면 문간에서 손 흔들기
#[tauri::command]
fn house_click(window: WebviewWindow, state: State<AppState>) {
    if house::is_label(window.label()) {
        state.send(Input::HouseClick(window.label().to_string()));
    }
}

/// 음식 고르기 버튼 — 내 동물(펫 창·하우스 창)만 먹음. 손님은 밥을 먹지 않음
#[tauri::command]
fn feed(window: WebviewWindow, state: State<AppState>, food: String) {
    if !slots::is_own_label(window.label()) && !house::is_label(window.label()) {
        return;
    }
    let Some(food) = Food::from_name(&food) else { return };
    // 🐾🐾🐾 그 펫(하우스면 하우스 안의 펫)이 고른 음식
    state.send(Input::Feed { food, label: Some(window.label().to_string()) });
}

/// 펫을 우클릭하면 트레이와 같은 메뉴를, 손님을 우클릭하면 "<주인>에게 돌려보내기"만 커서 위치에 띄움.
/// async라 IPC 콜백 밖(작업 스레드)에서 돌고, popup_menu는 메인 스레드에 맡겨짐 —
/// 동기 커맨드면 모달 메뉴 루프가 WebView2 IPC 콜백 안에서 돌아 멈출 수 있음.
#[tauri::command]
async fn show_menu(window: tauri::Window, state: State<'_, AppState>) -> Result<(), String> {
    let label = window.label().to_string();
    if !is_pet_window(&label) && !house::is_label(&label) {
        return Ok(());
    }
    // 직접 주기 중의 우클릭은 음식을 거두는 것 (게임 루프가 전역 버튼으로 읽음) — 메뉴는 띄우지 않음
    if !slots::is_guest_label(&label) && state.hand_feeding.load(Ordering::Relaxed) {
        return Ok(());
    }
    if !slots::is_guest_label(&label) {
        // 🐾🐾🐾 우클릭한 펫이 고른 펫이 됨 (밥 주기 ▸ 좋아하는 음식 — 하우스 창은 지금 고른 펫 그대로)
        if slots::is_own_label(&label) {
            tray::pick(window.app_handle(), &label);
        }
        return window.popup_menu(&state.menu.menu).map_err(|e| e.to_string());
    }
    let info = state.slots.lock().unwrap().get(&label).cloned();
    let Some(info) = info else { return Ok(()) };
    // 📬 편지를 든 펫 (로컬 손님): "편지 읽기"만
    if label.starts_with("guest-letter-") {
        let menu = tray::letter_guest_menu(window.app_handle()).map_err(|e| e.to_string())?;
        return window.popup_menu(&menu).map_err(|e| e.to_string());
    }
    let can_grow = info.can_grow;
    let Some((owner, owner_id)) = info.owner.zip(info.owner_id) else { return Ok(()) };
    let targets = network::send_on_targets(&owner_id);
    let menu = tray::guest_menu(window.app_handle(), &label, &owner, can_grow, &targets).map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

/// 짝맞추기 창의 지금 상태 (웹뷰 첫 로드용 — 그 뒤로는 `pair-state` 이벤트)
#[tauri::command]
fn pair_state(window: WebviewWindow, state: State<AppState>) -> Result<PairView, String> {
    if window.label() != network::PAIR_LABEL {
        return Err("wrong window".into());
    }
    Ok(state.pair.lock().unwrap().clone())
}

/// 짝맞추기 창 버튼: true = 똑같아요, 친구 맺기 / false = 달라요·취소.
/// 어느 짝맞추기에 답하는지는 게임 루프가 앎 (창은 지금 보이는 것에만 답함)
#[tauri::command]
fn pair_answer(window: WebviewWindow, state: State<AppState>, accept: bool) {
    if window.label() != network::PAIR_LABEL {
        return;
    }
    state.send(Input::Net(NetInput::PairAnswer(accept)));
}

/// 패닉을 config 폴더의 `crash.log`에 남김 (배포판은 콘솔이 없어 그냥 사라짐)
fn install_panic_log(dir: PathBuf) {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        config::append_crash_log(&dir, &format!("v{}: {info}", env!("CARGO_PKG_VERSION")));
        default(info);
    }));
}

/// 앱이 끝날 때 게임 루프가 저장할 시간 (로그오프·종료는 오래 기다려 주지 않음)
const EXIT_SAVE_WAIT: Duration = Duration::from_secs(2);

/// 앱을 시작함: 동물·설정을 읽고 Tauri 앱을 짜서 돌림
fn main() {
    let pets = pets::load_pets();
    assert!(!pets.is_empty(), "no valid pets bundled");

    tauri::Builder::default()
        // 가장 먼저 등록: 두 번째 실행은 새 앱을 띄우지 않고 이미 있는 펫 창을 보여 줌
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // 숨겨 둔 창을 모두 다시 보임 (하우스 안이면 하우스를 구석에, 친구 화면에 가 있으면 손님만)
            tray::show_all(app);
            let state = app.state::<AppState>();
            if !state.housed.load(Ordering::Relaxed) && !state.away.load(Ordering::Relaxed) {
                if let Some(window) = app.get_webview_window(OWN_LABEL) {
                    let _ = window.set_focus();
                }
            }
        }))
        // 🚀 컴퓨터 켜면 자동 실행 (켜고 끄기는 Rust에서만 — 창에 권한을 주지 않음). 자동 실행으로 두 번째로 뜨면 위의 single-instance가 받음
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        // Alt+F4 등으로 떠 있는 창(펫·하우스·손님·소품)이 닫히면 되살릴 길이 없음. 이 앱의 코드는 destroy로 닫으므로 여기 걸리지 않음
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if overlay::is_floating(window.label()) {
                    api.prevent_close();
                }
            }
        })
        .setup(move |app| {
            // macOS: 메뉴 막대 앱처럼 Dock 아이콘 없이 돎 (트레이 아이콘이 메뉴 막대에 있음)
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            if let Some(window) = app.get_webview_window(OWN_LABEL) {
                overlay::float_everywhere(&window);
            }
            let config_dir = app.path().app_config_dir()?;
            // 이름이 바뀌었거나 없어진 동물(곰·꿀벌·강아지 → 고양이, 새·기린·오리 → 노란 공룡 · 레서판다·개구리 → 다람쥐 · 유령 → 호박 · 보라 공룡 → 초록 공룡 · 페르시안 → 고양이)은 load가 옮김 (Config::retire_pets).
            // 옛 설정의 선물 도감·픽셀 스타일은 모르는 줄이라 조용히 버려짐
            let cfg = config::load(&config_dir);
            // 👻 손님·하우스 등 떠 있는 창이 만들어지기 전에 저장된 투명도를 적어 둠
            opacity::remember(&cfg);
            let fallback = if pets.iter().any(|p| p.id == DEFAULT_PET) { DEFAULT_PET.to_string() } else { pets[0].id.clone() };
            let mut cfg = cfg;
            // 🐾🐾🐾 펫 목록: 옛 설정이면 고른 동물·그 돌보기로 한 마리를 만듦 (저장은 게임 루프가 — 설정은 루프만 씀)
            let settled = cfg.settle_pets(|id| pets.iter().any(|p| p.id == id), &fallback, game_loop::new_pet_uid);
            let lead = cfg.lead_pet().expect("settle_pets leaves one pet").clone();
            let current = lead.species.clone();
            let entry = pets.iter().find(|p| p.id == current).unwrap().clone();
            let care = lead.care.clone();

            let (tx, rx) = mpsc::channel();
            let menu = tray::build(app.handle(), &pets, &game_loop::favorite_of(&entry), cfg.housed, cfg.feed_mode, cfg.dev_secret().is_some())?;
            let stage = slots::stage_payload(&entry, care.stage, cfg.pet_size());
            // 첫 집은 대표 펫 집으로 시작 (게임 루프가 첫 틱에 집마다 맞춤)
            let mut house_state = vec![HouseState::empty(); house::LABELS.len()];
            house_state[0] = HouseState {
                pet: stage.pet.clone(),
                stage: stage.stage,
                scale: stage.base,
                hungry: care.is_hungry(),
                housed: cfg.housed,
                kind: entry.manifest.house_kind(),
                home_stage: stage.stage,
                occupied: cfg.housed,
            };
            install_panic_log(config_dir.clone());
            app.manage(AppState {
                tx: Mutex::new(tx),
                pets: pets.clone(),
                config_dir,
                slots: Mutex::new(HashMap::from([(OWN_LABEL.to_string(), SlotInfo::new(&stage, &Role::Own(lead.uid.clone()), None))])),
                menu,
                house: Mutex::new(house_state),
                housed: AtomicBool::new(cfg.housed),
                away: AtomicBool::new(false),
                pair: Mutex::new(PairView::default()),
                hand_feeding: AtomicBool::new(false),
                hidden: AtomicBool::new(false),
                picked: Mutex::new(OWN_LABEL.to_string()),
                own: Mutex::new(Vec::new()),
            });
            // 숨긴 채로 만들어 두고, 하우스에 들어갈 때 구석에 놓아 보임
            house::create(app.handle())?;
            game_loop::spawn(app.handle().clone(), rx, entry, cfg, settled);
            // 🔄 새 버전이 있는지 조용히 (메뉴 글자만 바꿈)
            update::start_quiet_checks(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            pointer_down,
            slot_info,
            feed,
            show_menu,
            house_state,
            house_click,
            pair_state,
            pair_answer,
            house_drag_start,
            network::code_state,
            network::code_submit,
            network::code_renew,
            network::code_close,
            network::name_state,
            network::name_submit,
            network::name_close,
            network::link_state,
            network::link_submit,
            network::link_close,
            network::link_confirm,
            sizes::size_state,
            sizes::size_set,
            sizes::size_close,
            opacity::app_opacity,
            opacity::opacity_state,
            opacity::opacity_set,
            opacity::opacity_close,
            network::letter_state,
            network::letter_submit,
            network::letter_close,
            feedback::feedback_submit,
            feedback::feedback_close,
            mailbox::mailbox_state,
            mailbox::mailbox_read,
            mailbox::mailbox_done,
            mailbox::mailbox_reject,
            mailbox::mailbox_private,
            mailbox::mailbox_photo,
            mailbox::mailbox_delete,
            mailbox::mailbox_block,
            mailbox::mailbox_close,
            board::board_list,
            board::board_close,
            pet_stats::stats_answer,
            pet_stats::stats_list,
            whats_new::whats_new_state,
            whats_new::whats_new_close,
            pet_stats::stats_close,
            ladder::ladder_state,
            ladder::ladder_host,
            ladder::ladder_begin,
            ladder::ladder_answer,
            ladder::ladder_close,
            ladder::ladder_seen,
            timeline::timeline_state,
            timeline::timeline_fit,
            dodge::dodge_state,
            dodge::dodge_keys,
            dodge::dodge_start,
            dodge::dodge_close,
            objects::object_down,
            objects::object_menu,
            vehicles::vehicle_down,
            vehicles::vehicle_menu,
            objects::postit_max,
            objects::postit_submit,
            objects::postit_close,
            note_space,
            hit_box,
            pages::page_ready
        ])
        .build(tauri::generate_context!())
        .expect("error while building ScreenPet")
        .run(|app, event| {
            // 메뉴 "종료"가 아닌 길로 끝나도 (로그오프·시스템 종료) 게임 루프가 저장함. 이미 끝났으면 send가 실패함
            if let tauri::RunEvent::Exit = event {
                let (done, wait) = mpsc::channel();
                if app.state::<AppState>().tx.lock().unwrap().send(Input::SaveAndStop(done)).is_ok() {
                    let _ = wait.recv_timeout(EXIT_SAVE_WAIT);
                }
            }
        });
}
