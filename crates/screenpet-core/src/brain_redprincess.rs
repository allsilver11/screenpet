//! 🌹 빨간머리공주 (pet.json `hugger` + hug 그림 — PetConfig::hugger) — brain.rs의 자식 모듈. 씩씩하고 통통 튀는 포옹쟁이.
//!
//! - 🏃🤗 달려가 안기 (State::Cuddle): 가끔 (CALM_SECS마다까지) 같은 바닥 조각 위 REACH (몸 크기 배) 안의 들 수 있는 펫에게 "Hug time!" 하고
//!   다다다 달려가 (RUN_PACE, RUN_SECS 안에 못 닿으면 그만둠) 바짝 붙어 HUG_SECS 동안 꼭 안음 (hug 그림) — 둘 위로 💕 하트가 퐁퐁 (덮개 창 MagicFx::Hearts)
//! - 💗 안긴 펫 (State::Hugged — 누구나): 공주 쪽을 보고 하트를 품음 (heart 그림) → 끝나면 평소대로
//! - 🐰 통통 튀는 걸음은 pet.json `hop_share` (깡총 몫 — brain_hop.rs)
//! - 훅: sync_hugs (앱이 매 틱 동물 update 뒤에 — sync_lifts가 부름): 방금 안긴 펫을 안김 상태로
//!
//! 주사위는 자기 주사위(CuddleMood.rng)로 굴림 — 평소 동작과 다른 동물의 주사위 순서는 그대로.

use super::hoist_moves::PetSpot;
use super::*;
use crate::magic::MagicFx;

/// 처음 안으러 갈 수 있게 되는 때 (clock 초)
pub const FIRST_SECS: f64 = 12.0;
/// 한가할 때 안으러 갈 생각을 떠올리는 빈도 (초당 — 🌱 power를 곱함)
pub const ACT_RATE: f64 = 0.12;
/// 한 번 안은 뒤 다음까지 (초)
pub const CALM_SECS: (f64, f64) = (30.0, 70.0);
/// 할 수 없던 때 (곁에 펫이 없음) 다시 굴리기까지 (초)
pub const RETRY_SECS: f64 = 6.0;
/// 안을 펫: 같은 바닥 조각 위 가로 이만큼 (내 몸 크기 배) 안
pub const REACH: f64 = 7.0;
/// 🏃 달려가는 빠르기 (걷기 배 — 🌱 soft_power) · 이만큼 못 닿으면 그만둠 (초)
pub const RUN_PACE: f64 = 2.2;
pub const RUN_SECS: f64 = 6.0;
/// 🤗 바짝 붙는 간격 (두 몸 크기 합의 배) · 꼭 안는 시간 (초)
pub const HUG_GAP: f64 = 0.28;
pub const HUG_SECS: f64 = 2.2;
/// 💕 하트 크기 (둘 몸 크기 평균 배)
pub const HEART_SIZE: f64 = 0.9;

/// 공주의 기억 (안으러 갈 때) · 안긴 펫의 기억 (누구나)
#[derive(Debug, Clone)]
pub struct CuddleMood {
    pub(super) rng: fastrand::Rng,
    /// 이 시각(clock)부터 안으러 갈 수 있음
    pub(super) ready_at: f64,
    /// 🤗 방금 안은 펫과 공주 자리 x (sync_hugs가 한 번 꺼냄)
    hug_now: Option<(u64, f64)>,
    /// 💗 (안긴 쪽) 나를 안은 공주의 x
    pub(super) by_x: f64,
}

impl CuddleMood {
    /// 시드로 난수를 따로 둠. 첫 포옹은 FIRST_SECS 뒤부터
    pub(super) fn new(seed: u64) -> Self {
        CuddleMood { rng: fastrand::Rng::with_seed(seed ^ 0x4875_6721), ready_at: FIRST_SECS, hug_now: None, by_x: 0.0 }
    }
}

impl Pet {
    /// 🌹 달려가 안아 주는 공주임
    pub fn is_hugger(&self) -> bool {
        self.cfg.hugger
    }

    /// 💗 공주에게 안겨 있음
    pub fn is_hugged(&self) -> bool {
        matches!(self.state, State::Hugged { .. })
    }

    /// 공주의 그림: 달려가면 달리기, 안으면 hug
    pub(super) fn cuddle_anim(&self, hugging: bool) -> Anim {
        if hugging { Anim::Hug } else { Anim::Run }
    }

    /// 매 틱 (해그리드 놀이 옆): 달려가거나 안는 중이면 그 한 틱, 아니면 가끔 안으러 감. 처리했으면 true
    pub(super) fn update_hug(&mut self, dt: f64, world: &World) -> bool {
        if !self.cfg.hugger {
            return false;
        }
        if let State::Cuddle { key, hugging, t } = self.state {
            self.tick_cuddle(dt, world, key, hugging, t + dt);
            return true;
        }
        if !self.play_free() || self.romp_interrupted() || self.is_user_away() || self.clock < self.cuddle.ready_at {
            return false;
        }
        if self.cuddle.rng.f64() >= ACT_RATE * self.power() * dt {
            return false;
        }
        if self.start_hug(world) {
            return true;
        }
        self.cuddle.ready_at = self.clock + RETRY_SECS;
        false
    }

    /// 안을 펫: 같은 바닥 조각 위 REACH 안의 들 수 있는 가장 가까운 펫
    fn hug_target(&self, world: &World) -> Option<PetSpot> {
        let st = self.standing?;
        let piece = world.piece_at(st.owner, self.body.x)?;
        let (x, y, size) = (self.body.x, self.body.y, self.cfg.size);
        self.hoist
            .spots
            .iter()
            .filter(|s| s.key != self.social_key && s.liftable && s.owner == Some(st.owner) && (s.y - y).abs() <= crate::juggle::SAME_LEVEL_PX)
            .filter(|s| (s.x - x).abs() <= REACH * size && (piece.x_start..=piece.x_end).contains(&s.x))
            .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
            .copied()
    }

    /// 🏃 곁의 펫에게 "Hug time!" 하고 달려가기 시작함 (안을 펫이 있을 때만). 시작했으면 true
    pub(crate) fn start_hug(&mut self, world: &World) -> bool {
        if !self.cfg.hugger {
            return false;
        }
        let Some(spot) = self.hug_target(world) else { return false };
        if (spot.x - self.body.x).abs() > 1.0 {
            self.facing = (spot.x - self.body.x).signum();
        }
        self.pacing.after_beat = None;
        self.clear_hover();
        self.cuddle.ready_at = self.clock + behavior::range(&mut self.cuddle.rng, CALM_SECS);
        self.speech = Some(Speech::HugTime);
        self.state = State::Cuddle { key: spot.key, hugging: false, t: 0.0 };
        true
    }

    /// 달려가기·안기 한 틱 (t = 이번 틱까지 흐른 시간)
    fn tick_cuddle(&mut self, dt: f64, world: &World, key: u64, hugging: bool, t: f64) {
        if self.romp_interrupted() || self.is_user_away() {
            self.state = self.rest_beat();
            return;
        }
        if hugging {
            if !self.follow_anchor(world) {
                self.start_fall();
                return;
            }
            self.state = if t < HUG_SECS { State::Cuddle { key, hugging, t } } else { self.rest_beat() };
            return;
        }
        let Some(spot) = self.hoist.spots.iter().find(|s| s.key == key).copied() else {
            self.state = self.rest_beat();
            return;
        };
        if t > RUN_SECS {
            self.state = self.rest_beat();
            return;
        }
        let gap = HUG_GAP * (self.cfg.size + spot.size);
        let dx = spot.x - self.body.x;
        let want = dx.abs() - gap;
        if want > 0.5 {
            self.facing = dx.signum();
            let step = (self.cfg.walk_speed * RUN_PACE * self.soft_power() * dt).min(want);
            if self.juggle_walk(world, self.facing, step).is_some() {
                self.state = State::Cuddle { key, hugging, t };
            }
            return;
        }
        if dx.abs() > 1.0 {
            self.facing = dx.signum();
        }
        self.cuddle.hug_now = Some((key, self.body.x));
        self.state = State::Cuddle { key, hugging: true, t: 0.0 };
    }

    /// 💗 공주 (from_x)에게 안김: 쉬거나 걷던 중이면 공주 쪽을 보고 HUG_SECS 동안 하트를 품음. 안겼으면 true
    pub fn be_hugged(&mut self, from_x: f64) -> bool {
        if !self.lift_ok() {
            return false;
        }
        self.pacing.after_beat = None;
        self.clear_hover();
        self.body.vx = 0.0;
        self.cuddle.by_x = from_x;
        if (from_x - self.body.x).abs() > 1.0 {
            self.facing = (from_x - self.body.x).signum();
        }
        self.state = State::Hugged { t: 0.0, len: HUG_SECS };
        true
    }

    /// 💗 안김 한 틱 (누구나): 디딤판을 따라 가만히 공주 쪽을 보고, 다 되면 쉼. 처리했으면 true
    pub(super) fn update_hugged(&mut self, dt: f64, world: &World) -> bool {
        let State::Hugged { t, len } = self.state else { return false };
        if !self.follow_anchor(world) {
            self.start_fall();
            return true;
        }
        let t = t + dt;
        self.state = if t < len { State::Hugged { t, len } } else { self.rest_beat() };
        true
    }

    /// 💕 덮개 창에 그릴 하트 (안는 동안 공주 앞 — 둘 사이 위)
    pub(super) fn hug_fx(&self, out: &mut Vec<MagicFx>) {
        if let State::Cuddle { hugging: true, t, .. } = self.state {
            let size = self.cfg.size;
            let x = self.body.x + self.facing * HUG_GAP * size;
            out.push(MagicFx::Hearts { x, y: self.body.y - 0.8 * size, size: HEART_SIZE * size, k: (t / HUG_SECS).clamp(0.0, 1.0) });
        }
    }
}

/// 🤗 앱이 매 틱 동물 update 뒤에 (sync_lifts가 부름): 방금 안은 펫을 안김 상태로
pub(super) fn sync_hugs<T: AsRef<Pet> + AsMut<Pet>>(pets: &mut [T]) {
    for i in 0..pets.len() {
        let Some((key, x)) = pets[i].as_mut().cuddle.hug_now.take() else { continue };
        if let Some(j) = pets.iter().position(|p| p.as_ref().social_key == key) {
            if j != i {
                pets[j].as_mut().be_hugged(x);
            }
        }
    }
}
