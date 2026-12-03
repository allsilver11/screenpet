//! 펫·하우스·손님·침 자국·밥그릇처럼 화면 위에 떠 있는 창의 OS별 마무리.
//! Windows는 빌더 설정(투명·항상 위·최소화 없음)에 도구 창(작업표시줄·Alt-Tab에 안 나옴)만 더함.
//! 만들 때 👻 전체 투명도(opacity.rs)의 지금 값을 init 스크립트로 넣음.

use std::time::Instant;

use screenpet_core::geom::Rect;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent, Wry};

/// 사라지는 모습을 보여 주는 동안 기다렸다 닫을 창들
#[derive(Default)]
pub struct Fading(Vec<(WebviewWindow, Instant)>);

impl Fading {
    /// 웹뷰 body에 class를 붙여 (사라지는 그림) at에 닫음
    pub fn start(&mut self, window: WebviewWindow, class: &str, at: Instant) {
        let _ = window.eval(format!("document.body.classList.add('{class}')"));
        self.0.push((window, at));
    }

    /// 때가 된 창을 닫음 (매 틱)
    pub fn tick(&mut self, now: Instant) {
        self.0.retain(|(w, at)| {
            if now >= *at {
                let _ = w.destroy();
                false
            } else {
                true
            }
        });
    }
}

/// 화면 위에 떠 있는 창을 만듦: 투명, 테두리·그림자 없음, 항상 위, 작업표시줄 숨김, 포커스 안 받음, 숨긴 채 시작, 지금 전체 투명도에서 시작
pub fn finish<M: Manager<Wry>>(builder: WebviewWindowBuilder<'_, Wry, M>) -> tauri::Result<WebviewWindow> {
    builder
        // 👻 지금 전체 투명도에서 시작 (ui/opacity.js)
        .initialization_script(&crate::opacity::init_script())
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        // 최소화·최대화 단추 없음 — Win+M(모두 최소화)이 펫 창을 최소화하지 않게 (최소화되면 보이는 상태인데 안 보였음)
        .minimizable(false)
        .maximizable(false)
        .shadow(false)
        .focused(false)
        .visible(false)
        .build()
        .inspect(keep_off_taskbar)
        .inspect(float_everywhere)
}

/// finish와 같되 포커스를 뺏지 않음: tao는 만들 때 보인 창만 활성화 없이 띄우고, 나중의 show()는
/// 활성화함. 그래서 화면 밖에 보이게 만들고, 그 뒤로는 move_quietly·resize_quietly로만 다룸
pub fn finish_quiet<M: Manager<Wry>>(builder: WebviewWindowBuilder<'_, Wry, M>) -> tauri::Result<WebviewWindow> {
    builder
        // 👻 지금 전체 투명도에서 시작 (ui/opacity.js)
        .initialization_script(&crate::opacity::init_script())
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        // 최소화·최대화 단추 없음 — Win+M(모두 최소화)이 펫 창을 최소화하지 않게 (최소화되면 보이는 상태인데 안 보였음)
        .minimizable(false)
        .maximizable(false)
        .shadow(false)
        .focused(false)
        .position(0.0, -20000.0)
        .visible(true)
        .build()
        .inspect(keep_off_taskbar)
        .inspect(float_everywhere)
}

/// Windows 창 핸들 (만들 때 한 번 읽어 둠 — hwnd()는 메인 스레드에 물어봄)
pub fn hwnd_of(window: &WebviewWindow) -> Option<isize> {
    #[cfg(windows)]
    {
        window.hwnd().ok().map(|h| h.0 as isize)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        None
    }
}

/// 숨긴 떠 있는 창을 포커스를 뺏지 않고 보임 (친구 펫이 들어올 때 쓰던 글자 입력이 끊기지 않게).
/// Windows: SW_SHOWNOACTIVATE. macOS: orderFrontRegardless (key 창이 되지 않음). 그 밖: show()
pub fn show_quietly(window: &WebviewWindow) {
    #[cfg(windows)]
    {
        if let Some(h) = hwnd_of(window) {
            screenpet_core::platform::show_window_quietly(h);
            return;
        }
    }
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::NSWindow;
        let w = window.clone();
        let sent = window.run_on_main_thread(move || {
            let Ok(ptr) = w.ns_window() else { return };
            if ptr.is_null() {
                return;
            }
            // SAFETY: tauri가 돌려준 NSWindow 포인터이고, 창이 살아 있는 메인 스레드에서만 씀.
            let ns: &NSWindow = unsafe { &*(ptr as *const NSWindow) };
            ns.orderFrontRegardless();
        });
        if sent.is_ok() {
            return;
        }
    }
    let _ = window.show();
}

/// show_quietly와 짝으로 떠 있는 창을 숨김. Windows에서 tao는 보임 상태를 기억해 바뀐 것만 반영하는데,
/// show_quietly는 tao를 거치지 않아 tao hide()가 아무것도 안 할 수 있음 (펫이 친구에게 가도 창이 남던 버그). 그래서 직접 SW_HIDE
pub fn hide_quietly(window: &WebviewWindow) {
    #[cfg(windows)]
    {
        if let Some(h) = hwnd_of(window) {
            screenpet_core::platform::hide_window_quietly(h);
            return;
        }
    }
    let _ = window.hide();
}

/// 창이 마우스를 통과시킬지 바꿈. Windows에서는 tao를 거치지 않음 — tao의 set_ignore_cursor_events는 창 플래그를 다시 적용하며
/// show_quietly로 보인 창(tao는 "안 보임"으로 앎)을 숨겨 버림 (커서 캐치볼 중 흐물이 창이 사라지던 버그, v0.6.6)
pub fn set_click_through(window: &WebviewWindow, through: bool) {
    #[cfg(windows)]
    {
        if hwnd_of(window).is_some_and(|h| screenpet_core::platform::set_click_through(h, through)) {
            return;
        }
    }
    let _ = window.set_ignore_cursor_events(through);
}

/// 창이 지금 보이는 상태임 (Windows만 OS에 물음 — 다른 OS는 늘 true라 다시 보이지 않음)
pub fn is_shown(window: &WebviewWindow) -> bool {
    #[cfg(windows)]
    {
        if let Some(h) = hwnd_of(window) {
            return screenpet_core::platform::is_window_shown(h);
        }
    }
    let _ = window;
    true
}

/// 창을 물리 px로 옮김. Windows에서 tao의 set_position은 보이는 창을 매번 활성화함 (SW_SHOW)
pub fn move_quietly(window: &WebviewWindow, hwnd: Option<isize>, x: i32, y: i32) {
    #[cfg(windows)]
    if hwnd.is_some_and(|h| screenpet_core::platform::move_window(h, x, y)) {
        return;
    }
    let _ = hwnd;
    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
}

/// 창 크기를 물리 px로 바꿈 (이유는 move_quietly와 같음)
pub fn resize_quietly(window: &WebviewWindow, hwnd: Option<isize>, w: u32, h: u32) {
    #[cfg(windows)]
    if hwnd.is_some_and(|handle| screenpet_core::platform::resize_window(handle, w as i32, h as i32)) {
        return;
    }
    let _ = hwnd;
    let _ = window.set_size(tauri::PhysicalSize::new(w, h));
}

/// 이 작업 영역이 있는 모니터의 배율
pub fn scale_of(app: &AppHandle, wa: &Rect) -> f64 {
    let (cx, cy) = ((wa.left + wa.right) / 2.0, (wa.top + wa.bottom) / 2.0);
    let monitors = app.available_monitors().unwrap_or_default();
    let found = monitors.iter().find(|m| {
        let (p, s) = (m.position(), m.size());
        cx >= p.x as f64 && cx < p.x as f64 + s.width as f64 && cy >= p.y as f64 && cy < p.y as f64 + s.height as f64
    });
    found.map_or(1.0, |m| m.scale_factor())
}

/// 작업 영역을 꼭 덮는 투명 창 (날씨 `weather-<n>`, 무지개 구름 `trail-<n>`). 클릭·드래그는 그 아래(동물·다른 앱)로 감.
/// 작업표시줄·Alt-Tab에 나오지 않고 포커스도 받지 않음 (finish). 배율은 그 모니터 것
pub fn screen_cover(app: &AppHandle, label: &str, page: &str, title: &str, wa: &Rect) -> Option<(WebviewWindow, f64)> {
    let scale = scale_of(app, wa);
    let built = finish(
        WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
            .title(title)
            .inner_size(wa.width() / scale, wa.height() / scale),
    );
    let window = match built {
        Ok(w) => w,
        Err(e) => {
            eprintln!("failed to create {page} overlay: {e}");
            return None;
        }
    };
    let _ = window.set_position(tauri::PhysicalPosition::new(wa.left.round() as i32, wa.top.round() as i32));
    let _ = window.set_size(tauri::PhysicalSize::new(wa.width().round() as u32, wa.height().round() as u32));
    set_click_through(&window, true);
    show_quietly(&window);
    Some((window, scale))
}

/// 이미 있는 창을 앞으로 가져옴. 없으면 false (도움말처럼 정말 닫히는 창)
pub fn focus_existing(app: &AppHandle, label: &str) -> bool {
    let Some(window) = app.get_webview_window(label) else { return false };
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    true
}

/// 닫기(X)를 숨기기로 바꿈 (창은 다시 씀)
pub fn hide_on_close(window: &WebviewWindow) {
    let handle = window.clone();
    window.on_window_event(move |ev| {
        if let WindowEvent::CloseRequested { api, .. } = ev {
            api.prevent_close();
            let _ = handle.hide();
        }
    });
}

/// 작고 테두리 있는 입력 창
pub struct Form {
    /// 창 라벨
    pub label: &'static str,
    /// 웹뷰 페이지 (ui/ 안)
    pub page: &'static str,
    /// 창 제목
    pub title: &'static str,
    /// 안쪽 크기 (논리 px)
    pub size: (f64, f64),
}

/// 입력 창의 공통 설정: 크기 고정, 항상 위, 숨긴 채 시작
pub fn form_builder<'a>(app: &'a AppHandle, form: &Form) -> WebviewWindowBuilder<'a, Wry, AppHandle> {
    WebviewWindowBuilder::new(app, form.label, WebviewUrl::App(form.page.into()))
        .title(form.title)
        .inner_size(form.size.0, form.size.1)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(false)
        .visible(false)
}

/// 입력 창을 보이고 앞으로 가져옴 (처음이면 만듦 — 게임 루프 스레드에서만). 닫기(X)는 숨기기로 바꿈 (창은 다시 씀).
/// prepare = 보이기 전에 창에 지금 상태를 알림. place = 숨어 있던 창을 놓을 자리
pub fn show_form(app: &AppHandle, form: &Form, place: fn(&AppHandle, &WebviewWindow, (f64, f64)), prepare: impl FnOnce(&WebviewWindow)) {
    let window = match app.get_webview_window(form.label) {
        Some(w) => w,
        None => match form_builder(app, form).build() {
            Ok(w) => {
                hide_on_close(&w);
                w
            }
            Err(e) => {
                eprintln!("failed to create {} window: {e}", form.label);
                return;
            }
        },
    };
    prepare(&window);
    if !window.is_visible().unwrap_or(false) {
        place(app, &window, form.size);
        let _ = window.show();
    }
    let _ = window.set_focus();
}

/// 작은 창을 주 모니터 가운데에 놓음 (주 모니터를 모르면 지금 모니터 가운데)
pub fn place_on_primary(app: &AppHandle, window: &WebviewWindow, inner: (f64, f64)) {
    let Some(m) = app.primary_monitor().ok().flatten() else {
        let _ = window.center();
        return;
    };
    let (pos, size, dpi) = (m.position(), m.size(), m.scale_factor());
    // 숨긴 창의 바깥 크기(제목 표시줄 포함)를 모르면 안쪽 크기로 어림함
    let (w, h) = match window.outer_size() {
        Ok(s) if s.width > 0 && s.height > 0 => (s.width as f64, s.height as f64),
        _ => (inner.0 * dpi, inner.1 * dpi),
    };
    let x = pos.x as f64 + (size.width as f64 - w) / 2.0;
    let y = pos.y as f64 + (size.height as f64 - h) / 2.0;
    let _ = window.set_position(tauri::PhysicalPosition::new(x.round() as i32, y.round() as i32));
}

/// 테두리 없이 화면 위에 떠 있는 창 (나머지 창은 제목 표시줄이 있고 닫으면 숨거나 정말 닫힘)
pub fn is_floating(label: &str) -> bool {
    /// 떠 있는 창 라벨 앞부분들
    const PREFIXES: [&str; 7] = ["guest-", "prop-", "hand-", "object-", "vehicle-", "weather-", "trail-"];
    crate::slots::is_own_label(label) || crate::house::is_label(label) || PREFIXES.iter().any(|p| label.starts_with(p))
}

/// macOS: 모든 Space에 보이고 (canJoinAllSpaces), 다른 앱의 전체 화면 위에도 뜨고 (fullScreenAuxiliary),
/// Mission Control에서 제자리에 있고 (stationary), ⌘` 창 순환에서 빠짐 (ignoresCycle). 그림자 없음.
#[cfg(target_os = "macos")]
pub fn float_everywhere(window: &WebviewWindow) {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    let w = window.clone();
    let _ = window.run_on_main_thread(move || {
        let Ok(ptr) = w.ns_window() else { return };
        if ptr.is_null() {
            return;
        }
        // SAFETY: tauri가 돌려준 NSWindow 포인터이고, 창이 살아 있는 메인 스레드에서만 씀.
        let ns: &NSWindow = unsafe { &*(ptr as *const NSWindow) };
        let behavior = ns.collectionBehavior()
            | NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle;
        ns.setCollectionBehavior(behavior);
        ns.setHasShadow(false);
    });
}

/// macOS 밖에서는 아무것도 안 함
#[cfg(not(target_os = "macos"))]
pub fn float_everywhere(_window: &WebviewWindow) {}

/// Windows: 떠 있는 창을 도구 창으로 — 조용히 숨겼다 보여도 작업표시줄 아이콘이 생기지 않음 (다른 OS는 아무것도 안 함)
pub fn keep_off_taskbar(window: &WebviewWindow) {
    #[cfg(windows)]
    if let Some(h) = hwnd_of(window) {
        screenpet_core::platform::keep_off_taskbar(h);
    }
    let _ = window;
}
