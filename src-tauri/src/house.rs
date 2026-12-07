//! 하우스 창 — 작업 영역 바닥 (작업표시줄 바로 위)에 놓인 작은 집. 🏘️ 나온 펫마다 자기 집이 있음 (창 "house", "house-1", "house-2").
//! 첫 집은 처음엔 주 모니터 오른쪽 아래 구석에, 다음 집들은 그 왼쪽에 나란히 있고, 마우스로 끌어 어느 모니터의 바닥 어디로든 옮길 수 있음 (설정에 남음).
//! 끌어서 다른 집 위에 놓으면 한 집에 같이 삶 (게임 루프가 합침 — 나누기·합치기 규칙은 코어 house_groups.rs).

use screenpet_core::care::Stage;
use screenpet_core::config::{clamp_house_left, HouseSpot};
use screenpet_core::geom::Rect;
use screenpet_core::house_groups::{self, HouseEntry, Span};
use screenpet_core::manifest::HouseKind;
use screenpet_core::own_pets::MAX_OWN_PETS;
use screenpet_core::platform::default_source;
use screenpet_core::surfaces::Owner;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::game_loop::Input;
use crate::AppState;

/// 첫 집 창 라벨
pub const LABEL: &str = "house";
/// 집 창 라벨들 (집 번호 순 — 펫 수 상한만큼)
pub const LABELS: [&str; MAX_OWN_PETS] = [LABEL, "house-1", "house-2"];
/// 집 그림 한 변 (그림 좌표 = teenager 집의 논리 px). 단계마다 house_scale배로 보임
pub const HOUSE_SIZE: f64 = 128.0;
/// 집 위 말풍선·음식 버튼 자리 (논리 px)
pub const BUBBLE_SPACE: f64 = 36.0;
/// 하우스 창 최소 너비 (논리 px) — 음식 고르기 버튼 셋(92px)이 작은 집 위에서도 잘리지 않게. 집은 창 오른쪽에 붙음
pub const MIN_WIDTH: f64 = 100.0;
/// 작업 영역 오른쪽 끝과의 간격 (논리 px)
const RIGHT_MARGIN: f64 = 8.0;
/// 나란히 선 집 사이 간격 (논리 px)
const GAP: f64 = 8.0;

/// 단계별 집 크기 배율 (ui/house.js HOUSE_SCALE, tools/draw_house.py HOUSE_SCALE와 같음)
pub fn house_scale(stage: Stage) -> f64 {
    match stage {
        Stage::Baby => 0.55,
        Stage::Kinder => 0.68,
        Stage::Child => 0.82,
        Stage::Teenager => 1.0,
        Stage::Adult => 1.12,
    }
}

/// 이 동물이 사는 집 그림 — pet.json `house` (없으면 보통 집; ui/house.js와 같은 기준)
pub fn house_kind(app: &AppHandle, pet: &str) -> HouseKind {
    app.state::<AppState>().pets.iter().find(|p| p.id == pet).map_or(HouseKind::House, |p| p.manifest.house_kind())
}

/// 집 그림 한 변 (논리 px)
pub fn house_side(stage: Stage) -> f64 {
    HOUSE_SIZE * house_scale(stage)
}

/// 집 그림 좌표 한 칸의 물리 px (문 자리 계산용)
fn art_unit(stage: Stage, dpi: f64) -> f64 {
    house_scale(stage) * dpi
}

/// 하우스 창 크기 (논리 px): 너비 = max(집, MIN_WIDTH), 높이 = 말풍선 자리 + 집
pub fn window_size(stage: Stage) -> (f64, f64) {
    let side = house_side(stage);
    (side.max(MIN_WIDTH), side + BUBBLE_SPACE)
}

/// 집 그림(128×128) 안의 문 사각형 (그림 좌표) — ui/house/<house|haunted|xmas|castle|shack|charger|cave|modern|igloo|neon|hammock|icecastle>_<stage>.json `door` {x, y, w, h}.
/// (해먹 json엔 누울 자리 `lie`도 있지만 house.js만 씀)
/// 앱은 문 가운데 x만 씀 (문간 그리기는 house.js가 json을 직접 읽음).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Door {
    /// 문 왼쪽 x (그림 좌표)
    pub x: f64,
    /// 문 너비 (그림 좌표)
    pub w: f64,
}

/// 문 json 파일 모양
#[derive(Deserialize)]
struct HouseJson {
    door: Door,
}

/// 집 종류 하나의 단계별 문 json (번들에 들어 있는 파일)
macro_rules! door_of_stage {
    ($dir:literal, $kind:literal, $stage:expr) => {
        match $stage {
            Stage::Baby => include_str!(concat!("../../ui/", $dir, "/", $kind, "_baby.json")),
            Stage::Kinder => include_str!(concat!("../../ui/", $dir, "/", $kind, "_kinder.json")),
            Stage::Child => include_str!(concat!("../../ui/", $dir, "/", $kind, "_child.json")),
            Stage::Teenager => include_str!(concat!("../../ui/", $dir, "/", $kind, "_teenager.json")),
            Stage::Adult => include_str!(concat!("../../ui/", $dir, "/", $kind, "_adult.json")),
        }
    };
}

/// 집·귀신의 집·크리스마스 벽돌집·🏰 호그와트 성·🏚️ 나무집·⚡ 충전 스테이션·🪨 동굴·🖤 모던 하우스·🧊 이글루·💡 네온 집·🕸️ 거미줄 해먹·❄️ 얼음성의 문 json
macro_rules! door_of_kind {
    ($dir:literal, $kind:expr, $stage:expr) => {
        match $kind {
            HouseKind::House => door_of_stage!($dir, "house", $stage),
            HouseKind::Haunted => door_of_stage!($dir, "haunted", $stage),
            HouseKind::Xmas => door_of_stage!($dir, "xmas", $stage),
            HouseKind::Castle => door_of_stage!($dir, "castle", $stage),
            HouseKind::Shack => door_of_stage!($dir, "shack", $stage),
            HouseKind::Charger => door_of_stage!($dir, "charger", $stage),
            HouseKind::Cave => door_of_stage!($dir, "cave", $stage),
            HouseKind::Modern => door_of_stage!($dir, "modern", $stage),
            HouseKind::Igloo => door_of_stage!($dir, "igloo", $stage),
            HouseKind::Neon => door_of_stage!($dir, "neon", $stage),
            HouseKind::Hammock => door_of_stage!($dir, "hammock", $stage),
            HouseKind::IceCastle => door_of_stage!($dir, "icecastle", $stage),
        }
    };
}

/// 집 종류·단계의 문 사각형을 돌려줌 (번들된 json에서 — tools/draw_house.py가 만듦)
pub fn door(kind: HouseKind, stage: Stage) -> Door {
    let json = door_of_kind!("house", kind, stage);
    serde_json::from_str::<HouseJson>(json).expect("bundled door json").door
}

/// 하우스 창 웹뷰에 보내는 상태 (`house-state` 이벤트, `house_state` 커맨드) — 집마다 하나
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HouseState {
    /// 문간에 보이는 동물 id (같이 사는 집이면 안에 있는 펫이 차례로)
    pub pet: String,
    /// 문간 동물의 성장 단계
    pub stage: Stage,
    /// 문간 동물의 몸 크기 배율
    pub scale: f64,
    /// 배고픔 (안에 있는 펫 중 하나라도)
    pub hungry: bool,
    /// 문간 동물이 집 안에 있음 (달려오는 중엔 false — 문간이 비어 있음)
    pub housed: bool,
    /// 집 그림 종류 (집 주인 = 그 집 첫 펫의 동물)
    pub kind: HouseKind,
    /// 집 그림 단계 (집 주인의 단계 — 집 크기)
    pub home_stage: Stage,
    /// 이 집에 사는 펫이 안에 있거나 집으로 가는 중 (창이 보여야 함 — 트레이 "보이기"가 씀)
    pub occupied: bool,
}

impl HouseState {
    /// 아무도 안 사는 집 (창을 만들 때의 첫 상태)
    pub fn empty() -> Self {
        HouseState { pet: String::new(), stage: Stage::Teenager, scale: 1.0, hungry: false, housed: false, kind: HouseKind::House, home_stage: Stage::Teenager, occupied: false }
    }
}

/// 집을 놓을 자리 (모두 물리 px)
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    /// 하우스 창 왼쪽 위
    pub window: (i32, i32),
    /// 하우스 창 크기 (논리 px) — 집 주인의 단계에 맞춤
    pub size: (f64, f64),
    /// 문 가운데 x
    pub door_x: f64,
    /// 집이 놓인 바닥 (그 작업 영역의 Ground)
    pub ground: Owner,
    /// 그 바닥의 작업 영역 번호 (집끼리 겹침을 잴 때)
    pub area: usize,
    /// 그 모니터의 배율 — 창 크기(논리 px)를 물리 px로 바꿀 때 (창이 아직 옛 모니터 배율을 갖고 있을 수 있음)
    pub dpi: f64,
}

impl Spot {
    /// 바닥 위 가로 자리 (합치기 겹침 판정용)
    pub fn span(&self) -> Span {
        Span { ground: self.area, left: self.window.0 as f64, width: self.size.0 * self.dpi }
    }
}

/// 집 목록 (사는 펫들·끌어다 놓은 자리). 게임 루프가 시작할 때 설정에서 채우고 나누기·합치기·펫 바뀜에 맞춰 고침, 끌기가 자리를 바꿈.
/// 설정 파일에 쓰는 것은 게임 루프임 (Input::HouseMoved { save: true }를 받으면 houses()를 저장함)
static HOUSES: Mutex<Vec<HouseEntry>> = Mutex::new(Vec::new());
/// 지금 집을 끌고 있음 (끌기 스레드는 하나만)
static DRAGGING: AtomicBool = AtomicBool::new(false);
/// 끄는 동안 창을 옮기는 간격
const DRAG_TICK: Duration = Duration::from_millis(16);
/// 끄는 동안 게임 루프에 문 자리를 알리는 간격 (집으로 가는 동물이 새 문을 따라감)
const DRAG_NOTIFY: Duration = Duration::from_millis(100);

/// 집 목록을 바꿔 넣음 (게임 루프가 시작할 때·나누기·합치기·펫 바뀜 뒤)
pub fn restore(houses: Vec<HouseEntry>) {
    *HOUSES.lock().unwrap() = houses;
}

/// 지금 집 목록 (게임 루프가 설정에 적음)
pub fn houses() -> Vec<HouseEntry> {
    HOUSES.lock().unwrap().clone()
}

/// 그 펫이 사는 집 번호
pub fn index_of_pet(uid: &str) -> Option<usize> {
    house_groups::index_of(&HOUSES.lock().unwrap(), uid)
}

/// 집 번호의 창 라벨 (모르면 첫 집)
pub fn label(i: usize) -> &'static str {
    LABELS.get(i).copied().unwrap_or(LABEL)
}

/// 창 라벨의 집 번호 (집 창이 아니면 None)
pub fn index_of_label(label: &str) -> Option<usize> {
    LABELS.iter().position(|l| *l == label)
}

/// 집 창 라벨임
pub fn is_label(label: &str) -> bool {
    index_of_label(label).is_some()
}

/// 만들어 둔 집 창들 (집 번호 순, 없는 창은 뺌)
pub fn windows(app: &AppHandle) -> Vec<WebviewWindow> {
    LABELS.iter().filter_map(|l| app.get_webview_window(l)).collect()
}

/// 하우스 웹뷰가 집을 누른 채 5px 넘게 움직였음 (house_drag_start 커맨드, 집 창에서만) — 여기서부터 커서를 따라 그 창을 옮김
pub fn start_drag(app: &AppHandle, label: &str) {
    if !DRAGGING.swap(true, Ordering::SeqCst) {
        let app = app.clone();
        let label = label.to_string();
        thread::spawn(move || {
            drag(&app, &label);
            DRAGGING.store(false, Ordering::SeqCst);
        });
    }
}

/// 숨긴 채로 집 창 하나를 만듦 (보일 때마다 그 집 자리에 다시 놓음)
fn build(app: &AppHandle, label: &str) -> tauri::Result<WebviewWindow> {
    crate::overlay::finish(
        WebviewWindowBuilder::new(app, label, WebviewUrl::App("house.html".into()))
            .title("ScreenPet House")
            .inner_size(HOUSE_SIZE, HOUSE_SIZE + BUBBLE_SPACE)
            .accept_first_mouse(true),
    )
}

/// 시작할 때 첫 집 창을 숨긴 채로 만듦 (둘째·셋째 집 창은 쓸 때 ensure가 만듦 — 한 마리면 창 하나)
pub fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    build(app, LABEL)
}

/// 집 번호 i의 창 (없으면 숨긴 채로 만듦 — 페이지가 준비될 때까지 한 번뿐인 알림은 모아 둠)
pub fn ensure(app: &AppHandle, i: usize) -> Option<WebviewWindow> {
    let label = LABELS.get(i)?;
    if let Some(w) = app.get_webview_window(label) {
        return Some(w);
    }
    crate::pages::begin(label);
    match build(app, label) {
        Ok(w) => Some(w),
        Err(e) => {
            eprintln!("failed to create a house window: {e}");
            None
        }
    }
}

/// 집 번호 i의 집 그림 종류와 단계 (게임 루프가 AppState.house에 적음)
fn shown(app: &AppHandle, i: usize) -> (HouseKind, Stage) {
    let state = app.state::<AppState>();
    let h = state.house.lock().unwrap();
    h.get(i).map_or((HouseKind::House, Stage::Teenager), |h| (h.kind, h.home_stage))
}

/// 모니터의 작업 영역 (물리 px)
fn work_rect(m: &Monitor) -> Rect {
    let wa = m.work_area();
    let (l, t) = (wa.position.x as f64, wa.position.y as f64);
    Rect::new(l, t, l + wa.size.width as f64, t + wa.size.height as f64)
}

/// 모니터를 찾는 열쇠 (이름, 왼쪽 위)
fn monitor_key(m: &Monitor) -> (&str, (i32, i32)) {
    (m.name().map_or("", |n| n.as_str()), (m.position().x, m.position().y))
}

/// 집들을 놓을 자리 (집 번호 순, 적어도 하나). work_areas = 게임 세계의 작업 영역 (Ground 번호가 같음).
/// 끌어다 놓은 자리가 있고 그 모니터가 아직 있으면 그 모니터 바닥의 그 x (작업 영역 안으로 당김),
/// 자리 없는 첫 집은 주 모니터 작업 영역의 오른쪽 아래 구석, 자리 없는 다음 집들은 앞 집 왼쪽에 나란히 (house_groups::beside).
/// 집 크기·문 위치는 집 주인의 단계 (AppState.house)를 따름.
pub fn spots(app: &AppHandle, work_areas: &[Rect], fallback_dpi: f64) -> Vec<Spot> {
    let monitors = app.available_monitors().unwrap_or_default();
    let keys: Vec<_> = monitors.iter().map(monitor_key).collect();
    let primary = app.primary_monitor().ok().flatten();
    let fallback = [primary.as_ref().map(work_rect).unwrap_or(Rect::new(0.0, 0.0, 1920.0, 1080.0))];
    let work_areas = if work_areas.is_empty() { &fallback[..] } else { work_areas };
    let houses = houses();
    let count = houses.len().clamp(1, LABELS.len());
    let views: Vec<(HouseKind, Stage)> = (0..count).map(|i| shown(app, i)).collect();
    let width_of = |i: usize| window_size(views[i].1).0;
    // 모니터의 작업 영역 번호와 배율 (모니터를 못 찾으면 첫 작업 영역)
    let area_of = |m: Option<&Monitor>| match m {
        Some(m) => {
            let r = work_rect(m);
            let (cx, cy) = ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0);
            (work_areas.iter().position(|w| w.contains(cx, cy)).unwrap_or(0).min(work_areas.len() - 1), m.scale_factor())
        }
        None => (0, fallback_dpi),
    };
    // 집마다 (창 왼쪽, 작업 영역 번호, 배율)
    let mut lefts: Vec<Option<(f64, usize, f64)>> = vec![None; count];
    for (i, slot) in lefts.iter_mut().enumerate() {
        let saved = houses.get(i).and_then(|h| h.spot.as_ref()).and_then(|s| s.pick(&keys).map(|k| (s, &monitors[k])));
        if let Some((s, m)) = saved {
            let (area, dpi) = area_of(Some(m));
            let wa = work_areas[area];
            *slot = Some((s.left_in(wa.left, wa.right, width_of(i) * dpi), area, dpi));
        } else if i == 0 {
            let (area, dpi) = area_of(primary.as_ref());
            let wa = work_areas[area];
            *slot = Some((wa.right - (RIGHT_MARGIN + width_of(0)) * dpi, area, dpi));
        }
    }
    // 자리 없는 집: 앞 집 옆 (앞 집은 늘 먼저 정해져 있음)
    for i in 1..count {
        if lefts[i].is_some() {
            continue;
        }
        let Some((prev_left, area, dpi)) = lefts[i - 1] else { continue };
        let placed: Vec<(f64, f64)> = (0..count).filter_map(|k| lefts[k].filter(|l| l.1 == area).map(|l| (l.0, width_of(k) * l.2))).collect();
        let wa = work_areas[area];
        let left = house_groups::beside(&placed, (prev_left, width_of(i - 1) * dpi), width_of(i) * dpi, GAP * dpi, wa.left, wa.right);
        lefts[i] = Some((left, area, dpi));
    }
    lefts
        .into_iter()
        .enumerate()
        .map(|(i, l)| {
            let (left, area, dpi) = l.unwrap_or((work_areas[0].left, 0, fallback_dpi));
            let (kind, stage) = views[i];
            let (width, height) = window_size(stage);
            let top = work_areas[area].bottom - height * dpi;
            // 집 그림은 창 오른쪽에 붙음
            let house_left = left + (width - house_side(stage)) * dpi;
            let d = door(kind, stage);
            Spot {
                window: (left.round() as i32, top.round() as i32),
                size: (width, height),
                door_x: house_left + (d.x + d.w / 2.0) * art_unit(stage, dpi),
                ground: Owner::Ground(area),
                area,
                dpi,
            }
        })
        .collect()
}

/// 집 번호 i를 놓을 자리 (모르는 번호면 첫 집)
pub fn spot(app: &AppHandle, i: usize, work_areas: &[Rect], fallback_dpi: f64) -> Spot {
    let all = spots(app, work_areas, fallback_dpi);
    all.get(i).copied().unwrap_or(all[0])
}

/// monitors 중 커서(물리 px)가 있는 모니터 — 모니터 사이 틈이면 가장 가까운 모니터
fn monitor_at(monitors: &[Monitor], x: f64, y: f64) -> Option<&Monitor> {
    let distance = |m: &Monitor| {
        let (p, s) = (m.position(), m.size());
        let dx = (p.x as f64 - x).max(x - (p.x as f64 + s.width as f64)).max(0.0);
        let dy = (p.y as f64 - y).max(y - (p.y as f64 + s.height as f64)).max(0.0);
        dx * dx + dy * dy
    };
    monitors.iter().min_by(|a, b| distance(a).total_cmp(&distance(b)))
}

/// (x, y)에 있는 모니터의 바닥, 창 왼쪽 left (물리 px, 창 너비 width)의 자리 (작업 영역 안으로 당겨서)
fn spot_at(monitors: &[Monitor], (x, y): (f64, f64), left: f64, width: f64) -> Option<HouseSpot> {
    let m = monitor_at(monitors, x, y)?;
    let r = work_rect(m);
    let (name, monitor_pos) = monitor_key(m);
    let offset = clamp_house_left(left, width, r.left, r.right) - r.left;
    Some(HouseSpot { monitor: name.to_string(), monitor_pos, offset })
}

/// 첫 펫이 key인 집의 자리를 바꿈
fn set_spot(key: &str, spot: Option<HouseSpot>) {
    let mut houses = HOUSES.lock().unwrap();
    if let (Some(i), Some(spot)) = (house_groups::index_of(&houses, key), spot) {
        houses[i].spot = Some(spot);
    }
}

/// 자리 없는 집들을 지금 보이는 자리에 못 박음 (끌기 시작할 때 — 앞 집을 옮겨도 옆 집이 따라 움직이지 않게)
fn pin_all(app: &AppHandle, monitors: &[Monitor], work_areas: &[Rect], dpi: f64) {
    let all = spots(app, work_areas, dpi);
    let mut houses = HOUSES.lock().unwrap();
    for (h, s) in houses.iter_mut().zip(&all) {
        if h.spot.is_none() {
            let width = s.size.0 * s.dpi;
            let center = (s.window.0 as f64 + width / 2.0, s.window.1 as f64 + s.size.1 * s.dpi / 2.0);
            h.spot = spot_at(monitors, center, s.window.0 as f64, width);
        }
    }
}

/// 게임 루프에 입력을 보냄 (앱 상태가 있으면)
fn send(app: &AppHandle, input: Input) {
    if let Some(state) = app.try_state::<AppState>() {
        state.send(input);
    }
}

/// 왼쪽 버튼을 놓을 때까지 그 집 창이 커서를 따라감 (잡은 자리 그대로). 놓으면 그 모니터의 바닥으로 내려앉고
/// 게임 루프가 새 자리를 설정에 적음. 보이는 다른 집과 충분히 겹치게 놓았으면 그 집으로 합침 (Input::HouseMerge).
/// 끄는 동안에도 문 자리를 알려 집으로 가는 동물이 따라감.
fn drag(app: &AppHandle, label: &str) {
    let Some(start_index) = index_of_label(label) else { return };
    let Some(window) = app.get_webview_window(label) else { return };
    // 끄는 사이 집 번호가 바뀌어도 (펫이 쉬러 감 등) 첫 펫으로 그 집을 찾음
    let Some(key) = houses().get(start_index).and_then(|h| h.pets.first().cloned()) else { return };
    let (Ok(start), Ok(size)) = (window.outer_position(), window.outer_size()) else { return };
    let mut source = default_source();
    let (cx, cy) = source.cursor();
    let grab = (cx - start.x as f64, cy - start.y as f64);
    let mut cursor = (cx, cy);
    let mut notified = Instant::now();
    // 모니터 목록은 끌기 시작할 때 한 번 읽음 (매 틱 메인 스레드에 묻지 않음)
    let monitors = app.available_monitors().unwrap_or_default();
    pin_all(app, &monitors, &source.work_areas(), window.scale_factor().unwrap_or(1.0));
    while source.left_button_down() {
        thread::sleep(DRAG_TICK);
        cursor = source.cursor();
        let (x, y) = (cursor.0 - grab.0, cursor.1 - grab.1);
        let _ = window.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
        set_spot(&key, spot_at(&monitors, cursor, x, size.width as f64));
        if notified.elapsed() >= DRAG_NOTIFY {
            notified = Instant::now();
            send(app, Input::HouseMoved { save: false });
        }
    }
    // 놓았음: 커서가 있는 모니터의 바닥으로 (크기는 그 모니터 배율로 다시 맞춤)
    // 끄는 사이 모니터 구성이 바뀌었을 수 있음 — 놓을 때 한 번 더 읽음
    let monitors = app.available_monitors().unwrap_or(monitors);
    set_spot(&key, spot_at(&monitors, cursor, cursor.0 - grab.0, size.width as f64));
    // 놓은 모니터의 배율 (창의 배율은 아직 옛 모니터 것일 수 있음)
    let dpi = monitor_at(&monitors, cursor.0, cursor.1).map(|m| m.scale_factor()).unwrap_or_else(|| window.scale_factor().unwrap_or(1.0));
    let all = spots(app, &source.work_areas(), dpi);
    let Some(i) = index_of_pet(&key).filter(|&i| i < all.len()) else { return };
    place(&window, &all[i]);
    // 🏘️ 보이는 다른 집 위에 놓았으면 그 집으로 합침
    let others: Vec<(usize, Span)> = all
        .iter()
        .enumerate()
        .filter(|&(k, _)| k != i && app.get_webview_window(LABELS[k]).is_some_and(|w| crate::overlay::is_shown(&w)))
        .map(|(k, s)| (k, s.span()))
        .collect();
    let into = house_groups::merge_target(all[i].span(), &others).and_then(|k| houses().get(k).and_then(|h| h.pets.first().cloned()));
    match into {
        Some(into) => send(app, Input::HouseMerge { from: key, into }),
        None => send(app, Input::HouseMoved { save: true }),
    }
}

/// 단계 크기로 맞춰 그 집 자리에 놓음
fn place(window: &WebviewWindow, spot: &Spot) {
    // 그 자리 모니터의 배율로 물리 크기를 정함 (LogicalSize는 창의 지금 배율로 바뀌어 모니터를 옮길 때 틀림)
    let (w, h) = (spot.size.0 * spot.dpi, spot.size.1 * spot.dpi);
    let _ = window.set_size(PhysicalSize::new(w.round() as u32, h.round() as u32));
    let _ = window.set_position(PhysicalPosition::new(spot.window.0, spot.window.1));
}

/// 그 집 자리에 놓고 보임
pub fn show_at(window: &WebviewWindow, spot: &Spot) {
    place(window, spot);
    crate::overlay::show_quietly(window);
}

/// 보이는 집 창 i를 집 주인의 단계 크기로 다시 맞춤 (성장했거나 집 주인이 바뀌었을 때)
pub fn refit(app: &AppHandle, i: usize) {
    let Some(window) = LABELS.get(i).and_then(|l| app.get_webview_window(l)) else { return };
    if !window.is_visible().unwrap_or(false) || DRAGGING.load(Ordering::SeqCst) {
        return; // 보일 때 show_at이, 끄는 중이면 놓을 때 drag가 맞춘다
    }
    let dpi = window.scale_factor().unwrap_or(1.0);
    place(&window, &spot(app, i, &default_source().work_areas(), dpi));
}

/// 게임 루프 밖(트레이 "보이기", 두 번째 실행)에서 펫이 사는(안에 있거나 가는 중) 집 창들을 그 자리에 다시 놓고 보임
pub fn show_occupied(app: &AppHandle) {
    let occupied: Vec<bool> = app.state::<AppState>().house.lock().unwrap().iter().map(|h| h.occupied).collect();
    if !occupied.contains(&true) {
        return;
    }
    let dpi = app.get_webview_window(LABEL).and_then(|w| w.scale_factor().ok()).unwrap_or(1.0);
    let all = spots(app, &default_source().work_areas(), dpi);
    for (i, s) in all.iter().enumerate() {
        if occupied.get(i).copied().unwrap_or(false) {
            if let Some(w) = ensure(app, i) {
                show_at(&w, s);
            }
        }
    }
}
