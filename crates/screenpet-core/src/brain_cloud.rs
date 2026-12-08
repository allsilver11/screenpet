//! 눈사람의 작은 눈구름 ⛄☁️ — brain.rs의 자식 모듈 (비공개 필드에 접근).
//!
//! pet.json `snow_cloud`가 있는 동물은 몇 분에 한 번, 쉬는 박자에 머리 위로 작은 구름을 불러 10~20초 눈을 맞으며 행복하게 올려다봄
//! 달력·날씨 토글과 상관없음. 구름 그림은 웹뷰가 `render.cloud` 동안 머리 위에 띄움 — 창과 함께 움직임
//! 집 안·잡힌 동안·떠나는 길·커서에 매달린 동안엔 없음
//! ❄️ 얼음공주가 곁에서 지팡이를 휘두르면 기다리던 중이어도 바로 뜸 (call_snow_cloud — brain_iceprincess.rs sync_ice가 부름)

use super::*;

/// 처음 구름이 뜰 때까지 (앱을 켜자마자 뜨지는 않게, 그래도 금방 보이게)
pub const CLOUD_FIRST_WAIT_SECS: (f64, f64) = (60.0, 180.0);
/// 구름이 사라진 뒤 다음 구름까지
pub const CLOUD_WAIT_SECS: (f64, f64) = (180.0, 360.0);
/// 구름이 떠 있는 시간
pub const CLOUD_SECS: (f64, f64) = (10.0, 20.0);
/// 구름이 뜰 때 올려다보는 시간
const CLOUD_LOOK_SECS: (f64, f64) = (2.0, 3.5);

/// 눈구름의 기억: 다음 구름까지 기다림, 떠 있는 남은 시간
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct SnowCloud {
    /// 다음 구름까지 남은 시간 (None: 아직 주사위를 굴리지 않음 — 구름 없는 동물의 난수 순서는 그대로)
    pub(super) wait: Option<f64>,
    left: f64,
}

impl Pet {
    /// 구름을 띄우면 안 되는 때
    fn cloud_hidden(&self) -> bool {
        self.is_user_away() || self.housed || self.is_held() || self.in_transit() || self.poofing() || self.cursor_through() || matches!(self.state, State::HomeLeap { .. })
    }

    /// 지금 머리 위에 구름이 떠 있음 (웹뷰 render.cloud)
    pub(super) fn snow_cloud_on(&self) -> bool {
        self.cloud.left > 0.0 && !self.cloud_hidden()
    }

    /// 구름이 떠 있는 동안엔 더 자주 올려다봄
    pub(super) fn snow_cloud_up(&self) -> bool {
        self.cloud.left > 0.0
    }

    /// 매 틱 눈구름 시계를 돌림. snow_cloud가 꺼졌으면 모두 지움
    pub(super) fn tick_snow_cloud(&mut self, dt: f64) {
        if !self.cfg.snow_cloud {
            self.cloud = SnowCloud::default();
            return;
        }
        if self.cloud_hidden() {
            if self.cloud.left > 0.0 {
                self.end_snow_cloud();
            }
            return;
        }
        if self.cloud.left > 0.0 {
            self.cloud.left -= dt;
            if self.cloud.left <= 0.0 {
                self.end_snow_cloud();
            }
            return;
        }
        let wait = match self.cloud.wait {
            Some(w) => (w - dt).max(0.0),
            None => behavior::range(&mut self.rng, CLOUD_FIRST_WAIT_SECS),
        };
        self.cloud.wait = Some(wait);
        // 시간이 다 되면 다음 쉬는 박자를 기다린다
        if wait > 0.0 || !matches!(self.state, State::Idle { .. }) || self.standing.is_none() || self.control.is_some() {
            return;
        }
        self.cloud.left = behavior::range(&mut self.rng, CLOUD_SECS);
        if self.cfg.looks_up {
            self.gaze_up = true;
            self.state = State::Idle { remaining: behavior::range(&mut self.rng, CLOUD_LOOK_SECS), look: true };
        }
    }

    /// ❄️ 얼음공주 지팡이로 지금 머리 위에 눈구름을 띄움 (눈구름이 있는 동물만, 숨은 때·이미 떠 있으면 안 함): 쉬거나 걷던 중이면 올려다봄.
    /// 주사위는 얼음 주사위 (ice.rng)로 — 평소 구름 주사위 순서는 그대로. 띄웠으면 true
    pub(crate) fn call_snow_cloud(&mut self) -> bool {
        if !self.cfg.snow_cloud || self.cloud_hidden() || self.cloud.left > 0.0 {
            return false;
        }
        self.cloud.left = behavior::range(&mut self.ice.rng, CLOUD_SECS);
        if self.cfg.looks_up && self.standing.is_some() && self.control.is_none() && matches!(self.state, State::Idle { .. } | State::Move { .. } | State::Turn { .. }) {
            self.pacing.after_beat = None;
            self.body.vx = 0.0;
            self.gaze_up = true;
            self.state = State::Idle { remaining: behavior::range(&mut self.ice.rng, CLOUD_LOOK_SECS), look: true };
        }
        true
    }

    /// 눈구름을 부를 수 있는 동물이고 지금 구름이 없음 (❄️ 얼음공주가 눈을 내려 줄 눈사람 — PetSpot.snowy)
    pub(super) fn waits_for_snow(&self) -> bool {
        self.cfg.snow_cloud && self.cloud.left <= 0.0 && !self.cloud_hidden()
    }

    /// 구름을 걷고 다음 구름까지 기다릴 시간을 새로 뽑음
    fn end_snow_cloud(&mut self) {
        self.cloud.left = 0.0;
        self.cloud.wait = Some(behavior::range(&mut self.rng, CLOUD_WAIT_SECS));
    }
}
