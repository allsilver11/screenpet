//! ❄️ 얼음공주 (pet.json `frost_wand` + cast 그림 — PetConfig::frost_wand) — brain.rs의 자식 모듈. 다치는 일 없는 가벼운 눈꽃 장난.
//!
//! - 🌨️ 눈꽃 회오리 (State::Frost — cast 그림): 가끔 (CALM_SECS마다까지) 가로 REACH·세로 RISE (몸 크기 배) 안의 가장 가까운 펫 쪽을 보고
//!   얼음 지팡이를 휙 ("Snowflakes!") → CAST_HIT에 그 펫 둘레로 FLURRY_SECS 동안 눈꽃이 빙글빙글 (덮개 창 MagicFx::Flurry).
//!   곁에 아무도 없으면 자기 둘레에 반짝 눈꽃
//! - 🧊 꽁꽁 (State::Frozen — 누구나): FREEZE_CHANCE 몫으로 그 펫이 FREEZE_SECS 동안 얼음 상자 속에 가만히 (덮개 창 MagicFx::IceCube, 끝에 녹음) →
//!   "brr!" 하고 평소대로
//! - ⛄☁️ 눈사람을 만나면 (PetSpot.snowy — 눈구름을 기다리는 눈사람): 곁에 있는 동안 지팡이를 SNOWMAN_EAGER배 자주 떠올리고,
//!   다른 펫보다 눈사람을 먼저 골라 → CAST_HIT에 눈사람 머리 위에 눈구름이 떠 눈이 내림 (brain_cloud.rs call_snow_cloud — 눈사람은 올려다봄).
//!   눈사람은 얼리지 않고 눈꽃 회오리도 없음
//! - 🦶 발 쾅 (State::Stomp — hop → land 그림): 곁 (가로 STOMP_REACH·세로 RISE)에 펫이 있으면 지팡이 대신 STOMP_SHARE 몫으로 "Freeze!" 하고
//!   폴짝 뛰었다 STOMP_HOP에 쾅 → 발밑에서 얼음 충격파 (덮개 창 MagicFx::IceQuake)가 퍼지고 그 안의 펫이 모두 🧊 꽁꽁 (눈 기다리는 눈사람이 있으면 눈이 먼저)
//! - 훅: sync_ice (앱이 매 틱 동물 update 뒤에 — sync_lifts가 부름): 방금 꽁꽁 맞은 펫을 얼림 · 눈을 맞을 눈사람에게 눈구름
//!
//! 주사위는 자기 주사위(IceMood.rng)로 굴림 — 평소 동작과 다른 동물의 주사위 순서는 그대로.

use super::hoist_moves::PetSpot;
use super::*;
use crate::magic::MagicFx;

/// 처음 지팡이를 휘두를 수 있게 되는 때 (clock 초)
pub const FIRST_SECS: f64 = 15.0;
/// 한가할 때 지팡이를 떠올리는 빈도 (초당 — 🌱 power를 곱함)
pub const ACT_RATE: f64 = 0.1;
/// 한 번 휘두른 뒤 다음까지 (초)
pub const CALM_SECS: (f64, f64) = (35.0, 80.0);
/// 과녁 펫: 가로 REACH · 세로 RISE 안 (내 몸 크기 배)
pub const REACH: f64 = 5.0;
pub const RISE: f64 = 2.0;
/// 지팡이 휘두르기 (cast 3칸 + 끝에 잠깐) · 눈꽃이 나가는 때 (초 — 마법사 주문과 같은 박자)
pub const CAST_SECS: f64 = crate::wizard::CAST_SECS;
pub const CAST_HIT: f64 = crate::wizard::CAST_HIT;
/// 🌨️ 눈꽃 회오리가 도는 시간 (초) · 크기 (그 펫 몸 크기 배)
pub const FLURRY_SECS: f64 = 2.4;
pub const FLURRY_SIZE: f64 = 1.1;
/// 🧊 과녁 펫이 얼음 상자에 갇히는 몫 · 시간 (초) · 상자 크기 (그 펫 몸 크기 배)
pub const FREEZE_CHANCE: f64 = 0.35;
pub const FREEZE_SECS: (f64, f64) = (3.0, 4.5);
pub const CUBE_SIZE: f64 = 0.8;
/// ⛄ 눈구름을 기다리는 눈사람이 곁 (REACH·RISE 안)에 있으면 지팡이를 떠올리는 빈도를 이만큼 곱함
pub const SNOWMAN_EAGER: f64 = 5.0;
/// 🦶 곁에 펫이 있을 때 지팡이 대신 발을 쾅 구르는 몫
pub const STOMP_SHARE: f64 = 0.3;
/// 🦶 쾅에 얼어붙는 거리 (가로 — 내 몸 크기 배, 세로는 RISE)
pub const STOMP_REACH: f64 = 3.0;
/// 🦶 폴짝 뛰어 있는 시간 (이때 쾅 — 초) · 쾅 전체 (초)
pub const STOMP_HOP: f64 = 0.3;
pub const STOMP_SECS: f64 = 1.1;
/// 🦶 얼음 충격파가 퍼지는 시간 (초)
pub const QUAKE_SECS: f64 = 1.2;

/// 🦶 바닥을 따라 퍼지는 얼음 충격파 하나 (물리 px — 발밑 x, y)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quake {
    pub x: f64,
    pub y: f64,
    /// 끝에서 끝까지 폭 (물리 px)
    pub size: f64,
    /// 생긴 뒤 흐른 시간 (초)
    pub t: f64,
}

/// 🌨️ 빙글빙글 도는 눈꽃 회오리 하나 (물리 px — 가운데 x, 발밑 y)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flurry {
    pub x: f64,
    pub y: f64,
    /// 회오리 크기 (물리 px)
    pub size: f64,
    /// 생긴 뒤 흐른 시간 (초)
    pub t: f64,
}

/// 얼음공주의 기억 (지팡이·눈꽃) · 얼은 펫의 주사위 (누구나)
#[derive(Debug, Clone)]
pub struct IceMood {
    pub(super) rng: fastrand::Rng,
    /// 이 시각(clock)부터 지팡이를 휘두를 수 있음
    pub(super) ready_at: f64,
    /// 🌨️ 도는 눈꽃 회오리
    pub(super) flurries: Vec<Flurry>,
    /// 🧊 방금 꽁꽁 맞은 펫 (sync_ice가 한 번 꺼냄)
    freeze_now: Option<u64>,
    /// ⛄☁️ 방금 머리 위에 눈을 내려 줄 눈사람 (sync_ice가 한 번 꺼냄)
    snow_now: Option<u64>,
    /// 🦶 퍼지는 얼음 충격파
    pub(super) quakes: Vec<Quake>,
    /// 🦶 방금 쾅에 얼어붙을 펫들 (sync_ice가 한 번 꺼냄)
    freeze_all: Vec<u64>,
    /// 🦶 곁에 펫이 있을 때 발을 구르는 몫 (보통 STOMP_SHARE — 테스트가 바꿈)
    pub(super) stomp_chance: f64,
    /// 🧊 과녁이 얼 몫 (보통 FREEZE_CHANCE — 테스트가 바꿈)
    pub(super) freeze_chance: f64,
}

impl IceMood {
    /// 시드로 난수를 따로 둠. 첫 지팡이는 FIRST_SECS 뒤부터
    pub(super) fn new(seed: u64) -> Self {
        IceMood { rng: fastrand::Rng::with_seed(seed ^ 0x1ce_0c0d), ready_at: FIRST_SECS, flurries: Vec::new(), freeze_now: None, snow_now: None, quakes: Vec::new(), freeze_all: Vec::new(), stomp_chance: STOMP_SHARE, freeze_chance: FREEZE_CHANCE }
    }
}

impl Pet {
    /// ❄️ 얼음공주임
    pub fn is_ice_princess(&self) -> bool {
        self.cfg.frost_wand
    }

    /// 🧊 얼음 상자 속에 꽁꽁
    pub fn is_frozen(&self) -> bool {
        matches!(self.state, State::Frozen { .. })
    }

    /// 매 틱 (상태와 상관없이): 눈꽃 회오리가 돌다 때가 되면 사라짐 (얼음공주가 화면을 떠나면 바로)
    pub(super) fn ice_tick(&mut self, dt: f64) {
        if matches!(self.state, State::Away) {
            self.ice.flurries.clear();
            self.ice.quakes.clear();
            return;
        }
        for f in self.ice.flurries.iter_mut() {
            f.t += dt;
        }
        self.ice.flurries.retain(|f| f.t < FLURRY_SECS);
        for q in self.ice.quakes.iter_mut() {
            q.t += dt;
        }
        self.ice.quakes.retain(|q| q.t < QUAKE_SECS);
    }

    /// 매 틱 (해그리드 놀이 옆): 휘두르는 중이면 그 한 틱, 아니면 가끔 지팡이를 휙. 처리했으면 true
    pub(super) fn update_frost(&mut self, dt: f64, world: &World) -> bool {
        if !self.cfg.frost_wand {
            return false;
        }
        if let State::Frost { key, freeze, fired, t } = self.state {
            self.tick_wand(world, key, freeze, fired, t + dt);
            return true;
        }
        if let State::Stomp { fired, t } = self.state {
            self.tick_stomp(world, fired, t + dt);
            return true;
        }
        if !self.play_free() || self.romp_interrupted() || self.is_user_away() || self.clock < self.ice.ready_at {
            return false;
        }
        let eager = if self.frost_target().is_some_and(|s| s.snowy) { SNOWMAN_EAGER } else { 1.0 };
        if self.ice.rng.f64() >= ACT_RATE * eager * self.power() * dt {
            return false;
        }
        self.start_frost()
    }

    /// 과녁 펫: 디딤판에 선 다른 펫 중 가로 REACH·세로 RISE 안 — ⛄ 눈구름을 기다리는 눈사람이 있으면 그중 가장 가까운 눈사람, 없으면 가장 가까운 펫
    fn frost_target(&self) -> Option<PetSpot> {
        let (x, y, size) = (self.body.x, self.body.y, self.cfg.size);
        self.hoist
            .spots
            .iter()
            .filter(|s| s.owner.is_some() && s.key != self.social_key)
            .filter(|s| (s.x - x).abs() <= REACH * size && (s.y - y).abs() <= RISE * size)
            .min_by(|a, b| (!a.snowy, (a.x - x).abs()).partial_cmp(&(!b.snowy, (b.x - x).abs())).unwrap_or(std::cmp::Ordering::Equal))
            .copied()
    }

    /// 🦶 쾅에 얼어붙을 펫들: 디딤판에 선 다른 펫 중 가로 STOMP_REACH·세로 RISE 안
    fn stomp_targets(&self) -> Vec<u64> {
        let (x, y, size) = (self.body.x, self.body.y, self.cfg.size);
        self.hoist
            .spots
            .iter()
            .filter(|s| s.owner.is_some() && s.key != self.social_key)
            .filter(|s| (s.x - x).abs() <= STOMP_REACH * size && (s.y - y).abs() <= RISE * size)
            .map(|s| s.key)
            .collect()
    }

    /// ❄️ 지팡이를 휘두르기 시작함: 곁의 펫이 있으면 그쪽을 보고 (FREEZE_CHANCE 몫으로 꽁꽁), 없으면 자기 둘레에 반짝.
    /// 곁에 펫이 있으면 STOMP_SHARE 몫으로 대신 발을 쾅 (눈 기다리는 눈사람이 있으면 눈이 먼저). 시작했으면 true
    pub(crate) fn start_frost(&mut self) -> bool {
        if !self.cfg.frost_wand || self.standing.is_none() {
            return false;
        }
        let spot = self.frost_target();
        if !spot.is_some_and(|s| s.snowy) && !self.stomp_targets().is_empty() && self.ice.rng.f64() < self.ice.stomp_chance {
            self.pacing.after_beat = None;
            self.clear_hover();
            self.body.vx = 0.0;
            self.ice.ready_at = self.clock + behavior::range(&mut self.ice.rng, CALM_SECS);
            self.speech = Some(Speech::Freeze);
            self.state = State::Stomp { fired: false, t: 0.0 };
            return true;
        }
        let key = spot.map(|s| s.key);
        if let Some(s) = spot {
            if (s.x - self.body.x).abs() > 1.0 {
                self.facing = (s.x - self.body.x).signum();
            }
        }
        // ⛄ 눈사람은 얼리지 않음 (눈을 내려 줌)
        let freeze = spot.is_some_and(|s| s.liftable && !s.snowy) && self.ice.rng.f64() < self.ice.freeze_chance;
        self.pacing.after_beat = None;
        self.clear_hover();
        self.ice.ready_at = self.clock + behavior::range(&mut self.ice.rng, CALM_SECS);
        self.speech = Some(Speech::Frosty);
        self.state = State::Frost { key, freeze, fired: false, t: 0.0 };
        true
    }

    /// 지팡이 한 틱 (t = 이번 틱까지 흐른 시간): CAST_HIT에 눈꽃을 내보내고 CAST_SECS에 끝
    fn tick_wand(&mut self, world: &World, key: Option<u64>, freeze: bool, fired: bool, t: f64) {
        if self.romp_interrupted() || self.is_user_away() {
            self.state = self.rest_beat();
            return;
        }
        if !self.follow_anchor(world) {
            self.start_fall();
            return;
        }
        let mut fired = fired;
        if !fired && t >= CAST_HIT {
            fired = true;
            let target = key.and_then(|k| self.hoist.spots.iter().find(|s| s.key == k).copied());
            if let Some(s) = target.filter(|s| s.snowy) {
                // ⛄☁️ 눈사람 머리 위에 눈구름 (sync_ice가 띄움)
                self.ice.snow_now = Some(s.key);
            } else {
                let (x, y, size) = match target {
                    Some(s) => (s.x, s.y, s.size),
                    None => (self.body.x, self.body.y, self.cfg.size),
                };
                self.ice.flurries.push(Flurry { x, y, size: FLURRY_SIZE * size, t: 0.0 });
                if freeze && target.is_some() {
                    self.ice.freeze_now = key;
                }
            }
        }
        self.state = if t < CAST_SECS { State::Frost { key, freeze, fired, t } } else { self.rest_beat() };
    }

    /// 🦶 쾅 한 틱 (t = 이번 틱까지 흐른 시간): STOMP_HOP에 발밑에서 충격파 + 곁의 펫 모두 꽁꽁, STOMP_SECS에 끝
    fn tick_stomp(&mut self, world: &World, fired: bool, t: f64) {
        if self.romp_interrupted() || self.is_user_away() {
            self.state = self.rest_beat();
            return;
        }
        if !self.follow_anchor(world) {
            self.start_fall();
            return;
        }
        let mut fired = fired;
        if !fired && t >= STOMP_HOP {
            fired = true;
            self.ice.quakes.push(Quake { x: self.body.x, y: self.body.y, size: 2.0 * STOMP_REACH * self.cfg.size, t: 0.0 });
            self.ice.freeze_all = self.stomp_targets();
        }
        self.state = if t < STOMP_SECS { State::Stomp { fired, t } } else { self.rest_beat() };
    }

    /// 🧊 얼음공주 지팡이에 꽁꽁: 쉬거나 걷던 중이면 FREEZE_SECS 동안 얼음 상자 속에 가만히. 얼었으면 true
    pub fn be_frozen(&mut self) -> bool {
        if !self.lift_ok() || self.cfg.flies {
            return false;
        }
        self.pacing.after_beat = None;
        self.clear_hover();
        self.body.vx = 0.0;
        let len = behavior::range(&mut self.ice.rng, FREEZE_SECS);
        self.state = State::Frozen { t: 0.0, len };
        true
    }

    /// 🧊 꽁꽁 한 틱 (누구나): 디딤판을 따라 가만히, 다 녹으면 "brr!" 하고 쉼. 처리했으면 true
    pub(super) fn update_frozen(&mut self, dt: f64, world: &World) -> bool {
        let State::Frozen { t, len } = self.state else { return false };
        if !self.follow_anchor(world) {
            self.start_fall();
            return true;
        }
        let t = t + dt;
        if t < len {
            self.state = State::Frozen { t, len };
        } else {
            self.speech = Some(Speech::Brr);
            self.state = self.rest_beat();
        }
        true
    }

    /// 🌨️🧊 덮개 창에 그릴 눈꽃 회오리 (얼음공주) · 얼음 상자 (얼은 펫)
    pub(super) fn ice_fx(&self, out: &mut Vec<MagicFx>) {
        for f in &self.ice.flurries {
            out.push(MagicFx::Flurry { x: f.x, y: f.y, size: f.size, k: (f.t / FLURRY_SECS).clamp(0.0, 1.0) });
        }
        for q in &self.ice.quakes {
            out.push(MagicFx::IceQuake { x: q.x, y: q.y, size: q.size, k: (q.t / QUAKE_SECS).clamp(0.0, 1.0) });
        }
        if let State::Frozen { t, len } = self.state {
            out.push(MagicFx::IceCube { x: self.body.x, y: self.body.y, size: CUBE_SIZE * self.cfg.size, k: (t / len.max(0.01)).clamp(0.0, 1.0) });
        }
    }
}

/// 🧊 앱이 매 틱 동물 update 뒤에 (sync_lifts가 부름): 방금 꽁꽁 맞은 펫 (🦶 쾅이면 곁의 펫 모두)을 얼림 · ⛄☁️ 눈을 맞을 눈사람 머리 위에 눈구름
pub(super) fn sync_ice<T: AsRef<Pet> + AsMut<Pet>>(pets: &mut [T]) {
    for i in 0..pets.len() {
        let me = pets[i].as_mut();
        let (freeze, snow) = (me.ice.freeze_now.take(), me.ice.snow_now.take());
        let all = std::mem::take(&mut me.ice.freeze_all);
        let hits = [(freeze, false), (snow, true)].into_iter().chain(all.into_iter().map(|k| (Some(k), false)));
        for (key, snowing) in hits {
            let Some(key) = key else { continue };
            let Some(j) = pets.iter().position(|p| p.as_ref().social_key == key).filter(|&j| j != i) else { continue };
            if snowing {
                pets[j].as_mut().call_snow_cloud();
            } else {
                pets[j].as_mut().be_frozen();
            }
        }
    }
}
