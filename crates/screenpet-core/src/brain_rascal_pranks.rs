//! 😜 말썽이 장난 더 — brain.rs의 자식 모듈 (brain_rascal.rs RascalAct·RascalMood를 같이 씀). 다치는 일 없는 만화 같은 장난.
//!
//! - 💥 새총 (Sling): 가끔 뒷주머니 새총을 꺼내 화면 쪽 (보는 사람 쪽)으로 돌멩이를 퓽 → PEBBLE_SECS 뒤 곁의 화면에 만화 금이 쩍 ("oops!").
//!   금은 6초쯤 있다가 짧게 흐려져 CRACK_SECS (7초)에 사라짐 (덮개 창 MagicFx::Crack — 마우스는 통과). 화면에 MAX_CRACKS개까지.
//!   🧹 빗자루로 쓸거나 (sweep_cracks) 🖐️ 펫·물건을 들고 문지르면 (wipe_cracks_line) 일찍 닦임. 💣 펑도 가끔 (BOOM_CRACK_CHANCE) 금을 남김
//! - 🦶 발 걸기 (Trip): 걷던 펫이 말썽이 쪽으로 TRIP_REACH 안에 오면 발을 쓱 → 그 펫은 꽈당 "oof!" (State::Slip) → 일어나 💢 쫓아옴.
//!   나는·들린·벽 타는 펫은 안 걸림 (걷는 State::Move만). sync_pranks가 봄
//! - 🥅 그물 (NetToss): 가까이 모인 다른 펫 둘 이상 (손님 포함)에게 큰 그물을 포물선으로 휙 → 내려앉은 그물 밑의 펫은 모두 갇혀 버둥 "hey!"
//!   (State::Stuck Net — brain_snare.rs) → NET_HOLD_SECS 뒤 그물이 찢어져 풀려나 💢 째려봄. 집어 올리면 바로 빠져나옴. 효과는 이 화면에서만 (네트워크 메시지 없음)
//! - 🔤 글자 와르르 (Dash → Kick): 앱이 이미 아는 창 사각형 (World.windows)만 보고 가까운 창 옆면 앞으로 달려가 뻥 →
//!   옆면에서 알록달록 글자가 쏟아져 바닥에 통통 튀다 LETTER_SECS 뒤 사라짐. 글자는 만들어 낸 것 (창 내용은 읽지도 건드리지도 않음).
//!   쏟아진 글자 중 LETTER_DROPS개는 LETTER_LAND_SECS에 바닥에서 진짜 글자 물건 (object.rs ObjectKind::LETTERS)이 되어 남음 —
//!   앱이 take_letter_drops로 꺼내 만들고, 똥처럼 잡아 던지고 🧹 빗자루로 쓸 수 있음 (화면에 MAX_LETTERS개까지)
//!
//! 주사위는 말썽이 주사위 (RascalMood.rng).

use super::rascal_moves::{RascalAct, GLARE_WAIT_SECS, LAUGH_SECS};
use super::*;
use crate::magic::MagicFx;

/// 💥 첫 새총 (clock 초) · 새총 사이 (초)
pub const FIRST_SLING_SECS: f64 = 25.0;
pub const SLING_CALM_SECS: (f64, f64) = (40.0, 90.0);
/// 💥 새총 그림 (sling 3칸) 시간 · 쏘는 때 (초)
pub const SLING_SECS: f64 = 0.9;
pub const SLING_RELEASE: f64 = 0.5;
/// 💥 돌멩이가 화면에 닿기까지 (초) · 돌멩이 크기 (말썽이 몸 크기 배 — 다가올수록 커짐)
pub const PEBBLE_SECS: f64 = 0.35;
pub const PEBBLE_SIZE: f64 = 0.09;
/// 💥 금 크기 (말썽이 몸 크기 배) · 있는 시간 (초 — 6초쯤 보이다 끝 CRACK_FADE_SECS 동안 흐려져 7초에 다 사라짐) · 화면에 이만큼까지
pub const CRACK_SIZE: f64 = 1.4;
pub const CRACK_SECS: f64 = 7.0;
pub const CRACK_FADE_SECS: f64 = 1.0;
pub const MAX_CRACKS: usize = 3;
/// 💥 금 자리: 발에서 위로 (몸 크기 배) · 옆으로 ± (몸 크기 배)
pub const CRACK_RISE: (f64, f64) = (1.4, 2.6);
pub const CRACK_SIDE: f64 = 1.2;
/// 💣 펑이 금을 남길 몫
pub const BOOM_CRACK_CHANCE: f64 = 0.35;

/// 🦶 첫 발 걸기 (clock 초) · 발 걸기 사이 (초)
pub const FIRST_TRIP_SECS: f64 = 15.0;
pub const TRIP_CALM_SECS: (f64, f64) = (25.0, 60.0);
/// 🦶 걷던 펫이 말썽이 쪽으로 가로 이만큼 (말썽이 몸 크기 배) 안에 오면 발을 검
pub const TRIP_REACH: f64 = 0.9;
/// 🦶 발을 내민 채 (초)
pub const TRIP_SECS: f64 = 1.0;

/// 🥅 첫 그물 (clock 초) · 그물 사이 (초)
pub const FIRST_NET_SECS: f64 = 30.0;
pub const NET_CALM_SECS: (f64, f64) = (50.0, 110.0);
/// 🥅 던질 무리 가운데: 가로 NET_MIN…NET_REACH, 세로 NET_RISE 안 (말썽이 몸 크기 배) · 무리 안 펫끼리 가로 NET_SPAN 안
pub const NET_MIN: f64 = 1.5;
pub const NET_REACH: f64 = 8.0;
pub const NET_RISE: f64 = 3.0;
pub const NET_SPAN: f64 = 2.5;
/// 🥅 던지기 그림 (throw) 시간 · 손을 떠나는 때 · 날아가는 시간 (초) · 포물선 꼭대기 (몸 크기 배)
pub const NET_TOSS_SECS: f64 = 0.6;
pub const NET_RELEASE: f64 = 0.25;
pub const NET_FLIGHT_SECS: f64 = 0.9;
pub const NET_ARC: f64 = 1.8;
/// 🥅 갇혀 있는 시간 (초) · 찢어지며 사라지는 시간 (초)
pub const NET_HOLD_SECS: (f64, f64) = (6.0, 10.0);
pub const NET_TEAR_SECS: f64 = 0.6;
/// 🥅 그물 반폭 = 무리 반폭 + 가장 큰 펫 몸 크기 × NET_PAD · 높이 (말썽이 몸 크기 배)
pub const NET_PAD: f64 = 0.55;
pub const NET_TALL: f64 = 1.1;

/// 🔤 첫 창 차기 (clock 초) · 창 차기 사이 (초)
pub const FIRST_JUMBLE_SECS: f64 = 20.0;
pub const JUMBLE_CALM_SECS: (f64, f64) = (45.0, 100.0);
/// 🔤 찰 옆면까지 가로 이만큼 (몸 크기 배) 안 · 달리는 빠르기 (걷기 배) · 이만큼 못 닿으면 그만둠 (초)
pub const JUMBLE_REACH: f64 = 9.0;
pub const DASH_PACE: f64 = 2.0;
pub const DASH_SECS: f64 = 8.0;
/// 🔤 옆면 바깥 이만큼 (몸 크기 배)에 서서 참 · 차는 높이 (발에서 몸 크기 배)
pub const KICK_GAP: f64 = 0.45;
pub const KICK_HEIGHT: f64 = 0.3;
/// 🔤 차기 그림 (trip) 시간 · 닿는 때 (초)
pub const KICK_SECS: f64 = 0.8;
pub const KICK_HIT: f64 = 0.3;
/// 🔤 글자가 쏟아져 사라지기까지 (초) · 글자 크기 (몸 크기 배)
pub const LETTER_SECS: f64 = 4.5;
pub const LETTER_SIZE: f64 = 0.2;
/// 🔤 쏟아진 글자가 바닥에 닿는 때 (초) · 그때 물건으로 남는 글자 수 (최소·최대 — 그림 16개가 다 남으면 너무 어지러움)
pub const LETTER_LAND_SECS: f64 = 1.0;
pub const LETTER_DROPS: (usize, usize) = (4, 6);
/// 🔤 남는 글자가 흩어지는 가로 거리 (옆면에서 바깥으로, 말썽이 몸 크기 배) · 떨어지기 시작하는 높이 (바닥 위 몸 크기 배)
pub const LETTER_SPREAD: (f64, f64) = (0.25, 1.8);
pub const LETTER_DROP_RISE: f64 = 0.25;

/// 💥 화면의 금 하나 (age < 0이면 아직 돌멩이가 날아오는 중)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crack {
    /// 가운데 (물리 px)
    pub x: f64,
    pub y: f64,
    /// 지름 (물리 px)
    pub size: f64,
    /// 금 모양 씨앗
    pub seed: u32,
    /// 생긴 뒤 초 (−PEBBLE_SECS…0은 돌멩이)
    pub age: f64,
    /// 이 나이에 사라짐 (초)
    pub len: f64,
    /// 돌멩이가 떠난 자리 (새총)
    pub from: (f64, f64),
    /// 쏜 말썽이 몸 크기 (돌멩이 크기)
    pub body: f64,
}

impl Crack {
    /// 보이는 몫 (끝 CRACK_FADE_SECS 동안 1 → 0, 1/20 단위 — 흐려지는 동안 앱이 매 틱 보내지 않게)
    pub fn alpha(&self) -> f64 {
        (((self.len - self.age) / CRACK_FADE_SECS).clamp(0.0, 1.0) * 20.0).ceil() / 20.0
    }
}

/// 🥅 날아가거나 덮여 있는 그물
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Net {
    /// 손을 떠난 자리
    pub from: (f64, f64),
    /// 내려앉을 바닥 가운데
    pub to: (f64, f64),
    /// 반폭 (물리 px)
    pub half: f64,
    /// 손을 떠난 뒤 초
    pub t: f64,
    /// 던진 말썽이 몸 크기 (물리 px)
    pub size: f64,
    /// 갇혀 있는 시간 (초)
    pub hold: f64,
}

impl Net {
    /// 내려앉았음
    pub fn landed(&self) -> bool {
        self.t >= NET_FLIGHT_SECS
    }

    /// 사라지는 때 (손을 떠난 뒤 초)
    pub fn gone_at(&self) -> f64 {
        NET_FLIGHT_SECS + self.hold + NET_TEAR_SECS
    }

    /// 지금 그물 자리 (날아가는 중엔 포물선 위 가운데, 내려앉은 뒤엔 바닥 가운데)
    pub fn pos(&self) -> (f64, f64) {
        if self.landed() {
            return self.to;
        }
        let u = (self.t / NET_FLIGHT_SECS).clamp(0.0, 1.0);
        let x = self.from.0 + (self.to.0 - self.from.0) * u;
        let y = self.from.1 + (self.to.1 - self.from.1) * u - 4.0 * NET_ARC * self.size * u * (1.0 - u);
        (x, y)
    }
}

/// 🔤 창 옆면에서 쏟아진 글자 한 무더기
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Letters {
    /// 옆면 x · 쏟아지는 높이
    pub x: f64,
    pub y: f64,
    /// 글자가 떨어질 바닥 y
    pub floor: f64,
    /// 쏟아지는 쪽 (±1 — 창 바깥)
    pub dir: f64,
    /// 쏟아진 뒤 초
    pub t: f64,
    /// 글자·색 씨앗
    pub seed: u32,
    /// 글자 크기 (물리 px)
    pub size: f64,
    /// 바닥에 닿아 글자 물건을 남겼음
    pub landed: bool,
}

/// 그 옆면에서 창 안쪽 부호 (왼쪽 옆면이면 +1)
fn inward(side: Side) -> f64 {
    if side == Side::Left {
        1.0
    } else {
        -1.0
    }
}

impl Pet {
    /// 💥 화면의 금 (날아오는 돌멩이 포함 — 테스트·앱이 봄)
    pub fn rascal_cracks(&self) -> &[Crack] {
        &self.rascal.cracks
    }

    /// 💥 (x, y)에 금을 바로 냄 (꽉 찼으면 안 냄)
    pub(super) fn add_crack(&mut self, at: (f64, f64)) {
        if self.rascal.cracks.len() >= MAX_CRACKS {
            return;
        }
        let size = self.cfg.size;
        let len = CRACK_SECS;
        let seed = self.rascal.rng.u32(..);
        self.rascal.cracks.push(Crack { x: at.0, y: at.1, size: CRACK_SIZE * size, seed, age: 0.0, len, from: at, body: size });
    }

    /// 💣 펑 자리 (바닥 to) 조금 위 화면에 금
    pub(super) fn boom_crack(&mut self, to: (f64, f64), size: f64) {
        self.add_crack((to.0, to.1 - 0.9 * size));
    }

    /// 한가할 때 할 장난을 섞은 차례로 하나 시작함 (💣 폭탄 · 👊 찌르기 · 🥅 그물 · 💥 새총 · 🔤 창 차기). 시작했으면 true
    pub(super) fn start_some_prank(&mut self, world: &World) -> bool {
        let mut order = [0u8, 1, 2, 3, 4];
        self.rascal.rng.shuffle(&mut order);
        for k in order {
            let started = match k {
                0 => self.start_bomb(),
                1 => self.start_poke(world),
                2 => self.start_net(),
                3 => self.start_sling(world),
                _ => self.start_jumble(world),
            };
            if started {
                return true;
            }
        }
        false
    }

    /// 💥 새총을 꺼내기 시작함 (서 있고, 쉬는 때가 지났고, 금이 꽉 차지 않았을 때만 — 다른 펫이 없어도). 시작했으면 true
    pub(crate) fn start_sling(&mut self, _world: &World) -> bool {
        if !self.cfg.prankster || self.standing.is_none() || self.clock < self.rascal.sling_ready_at || self.rascal.cracks.len() >= MAX_CRACKS {
            return false;
        }
        self.rascal.sling_ready_at = self.clock + behavior::range(&mut self.rascal.rng, SLING_CALM_SECS);
        self.begin_rascal(RascalAct::Sling { fired: false });
        true
    }

    /// 💥 돌멩이를 퓽: 곁의 화면 (작업 영역 안) 한 자리로 — PEBBLE_SECS 뒤 금이 됨
    fn fire_pebble(&mut self, world: &World) {
        if self.rascal.cracks.len() >= MAX_CRACKS {
            return;
        }
        let size = self.cfg.size;
        let wa = world.work_area_at(self.body.x, self.body.y - 1.0);
        let r = 0.5 * CRACK_SIZE * size;
        let x = self.body.x + (self.rascal.rng.f64() * 2.0 - 1.0) * CRACK_SIDE * size;
        let y = self.body.y - behavior::range(&mut self.rascal.rng, CRACK_RISE) * size;
        let clamp = |v: f64, lo: f64, hi: f64| if lo < hi { v.clamp(lo, hi) } else { 0.5 * (lo + hi) };
        let at = (clamp(x, wa.left + r, wa.right - r), clamp(y, wa.top + r, wa.bottom - r));
        let len = CRACK_SECS;
        let seed = self.rascal.rng.u32(..);
        let from = (self.body.x, self.body.y - 0.7 * size);
        self.rascal.cracks.push(Crack { x: at.0, y: at.1, size: 2.0 * r, seed, age: -PEBBLE_SECS, len, from, body: size });
    }

    /// 🧹 빗자루가 이번 틱에 지나간 금을 닦음. 닦았으면 true
    pub fn sweep_cracks(&mut self, broom: &crate::broom::Broom, dpi: f64) -> bool {
        let before = self.rascal.cracks.len();
        self.rascal.cracks.retain(|c| c.age < 0.0 || !broom.sweeps_web(c.x, c.y, crate::web::Corner::Center, 0.4 * c.size, dpi));
        self.rascal.cracks.len() != before
    }

    /// 🖐️ 들고 있는 것이 from에서 to까지 (반지름 r) 문지름 — 그 줄에 닿은 금을 닦음. 닦았으면 true
    pub fn wipe_cracks_line(&mut self, from: (f64, f64), to: (f64, f64), r: f64) -> bool {
        if self.rascal.cracks.is_empty() || !(r.is_finite() && r > 0.0) {
            return false;
        }
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let len2 = dx * dx + dy * dy;
        let near = |c: &Crack| {
            let k = if len2 > 0.0 && len2.is_finite() { (((c.x - from.0) * dx + (c.y - from.1) * dy) / len2).clamp(0.0, 1.0) } else { 1.0 };
            let (px, py) = (from.0 + dx * k, from.1 + dy * k);
            (c.x - px).hypot(c.y - py) <= 0.35 * c.size + r
        };
        let before = self.rascal.cracks.len();
        self.rascal.cracks.retain(|c| c.age < 0.0 || !near(c));
        self.rascal.cracks.len() != before
    }

    /// 🦶 발을 걸 수 있는 때 (한가하고 쉬는 때가 지남)
    pub(super) fn can_trip(&self) -> bool {
        self.cfg.prankster && self.play_free() && self.clock >= self.rascal.trip_ready_at && !self.is_user_away() && !self.romp_interrupted()
    }

    /// 🦶 이 펫이 말썽이 (rx, ry — 디딤판 owner, 몸 크기 size) 발에 걸릴 수 있음: 같은 디딤판을 말썽이 쪽으로 걷는 중이고 아주 가까움
    pub(super) fn trippable_by(&self, rx: f64, ry: f64, owner: Option<Owner>, size: f64) -> bool {
        let dx = rx - self.body.x;
        matches!(self.state, State::Move { .. })
            && !self.cfg.flies
            && self.lift_ok()
            && !self.is_controlled()
            && self.standing.map(|s| s.owner) == owner
            && (self.body.y - ry).abs() <= crate::juggle::SAME_LEVEL_PX
            && dx.abs() <= TRIP_REACH * size
            && (dx.abs() < 1.0 || dx.signum() == self.facing.signum())
    }

    /// 🦶 지나가는 펫 (key, x)에게 발을 쓱 내밂 (sync_pranks)
    pub(super) fn start_foot_trip(&mut self, key: u64, x: f64) {
        if (x - self.body.x).abs() > 1.0 {
            self.facing = (x - self.body.x).signum();
        }
        self.rascal.trip_ready_at = self.clock + behavior::range(&mut self.rascal.rng, TRIP_CALM_SECS);
        self.speech = Some(Speech::Hehe);
        self.begin_rascal(RascalAct::Trip { key });
    }

    /// 🦶 말썽이 (by, from_x) 발에 걸려 꽈당 "oof!" → 일어나 💢 쫓아감. 넘어졌으면 true
    pub(super) fn be_tripped(&mut self, by: u64, from_x: f64) -> bool {
        if !matches!(self.state, State::Move { .. }) || !self.lift_ok() || self.cfg.flies {
            return false;
        }
        self.pacing.after_beat = None;
        self.clear_hover();
        self.speech = Some(Speech::Oof);
        self.state = State::Slip { remaining: super::poop_moves::SLIP_SECS, dir: self.facing };
        self.rascal.grudge = Some(by);
        self.rascal.grudge_x = Some(from_x);
        self.rascal.chase_next = true;
        self.rascal.glare_until = self.clock + super::poop_moves::SLIP_SECS + GLARE_WAIT_SECS;
        true
    }

    /// 🥅 그물에서 빠져나옴: 그 말썽이 (by)를 💢 째려봄 (내려서면)
    pub(super) fn net_grudge(&mut self, by: u64) {
        self.rascal.grudge = Some(by);
        self.rascal.grudge_x = None;
        self.rascal.chase_next = false;
        self.rascal.glare_until = self.clock + GLARE_WAIT_SECS;
    }

    /// 🥅 그물을 던질 무리: 같은 높이 디딤판에 선 다른 펫 둘 이상이 가로 NET_SPAN 안에 모였고 그 가운데가 NET_MIN…NET_REACH 안 (말썽이는 그물 밖).
    /// 가장 가까운 무리의 (가운데 x, 바닥 y, 반폭)
    fn net_target(&self) -> Option<(f64, f64, f64)> {
        let (x, y, size) = (self.body.x, self.body.y, self.cfg.size);
        let mut spots: Vec<_> = self.hoist.spots.iter().filter(|s| s.owner.is_some() && s.key != self.social_key && (s.y - y).abs() <= NET_RISE * size).copied().collect();
        spots.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut best: Option<(f64, f64, f64)> = None;
        for (i, a) in spots.iter().enumerate() {
            let group: Vec<_> = spots[i..].iter().filter(|s| s.x - a.x <= NET_SPAN * size && (s.y - a.y).abs() <= crate::juggle::SAME_LEVEL_PX && s.owner == a.owner).collect();
            if group.len() < 2 {
                continue;
            }
            let hi = group.iter().map(|s| s.x).fold(a.x, f64::max);
            let big = group.iter().map(|s| s.size).fold(0.0, f64::max);
            let (cx, half) = (0.5 * (a.x + hi), 0.5 * (hi - a.x) + NET_PAD * big);
            let d = (cx - x).abs();
            if d > NET_REACH * size || d - half < NET_MIN * 0.5 * size || d < NET_MIN * size {
                continue;
            }
            if best.is_none_or(|b| d < (b.0 - x).abs()) {
                best = Some((cx, a.y, half));
            }
        }
        best
    }

    /// 🥅 모인 펫들에게 그물을 던지기 시작함 (서 있고, 쉬는 때가 지났고, 무리가 있을 때만). 시작했으면 true
    pub(crate) fn start_net(&mut self) -> bool {
        if !self.cfg.prankster || self.standing.is_none() || self.rascal.net.is_some() || self.clock < self.rascal.net_ready_at {
            return false;
        }
        let Some((cx, y, half)) = self.net_target() else { return false };
        self.facing = (cx - self.body.x).signum();
        self.rascal.net_ready_at = self.clock + behavior::range(&mut self.rascal.rng, NET_CALM_SECS);
        self.speech = Some(Speech::Gotcha);
        self.begin_rascal(RascalAct::NetToss { to: (cx, y), half, thrown: false });
        true
    }

    /// 🔤 찰 수 있는 창 옆면: 그 창이 차는 높이를 덮고 그 자리 맨 앞이며, 옆면 바깥 설 자리가 지금 바닥 조각 위·화면 안일 때 → 설 x
    fn kick_x(&self, world: &World, window: u64, side: Side) -> Option<f64> {
        let st = self.standing?;
        if st.owner == Owner::Window(window) {
            return None;
        }
        let r = world.window(window)?.rect;
        let size = self.cfg.size;
        let edge = if side == Side::Left { r.left } else { r.right };
        let ky = self.body.y - KICK_HEIGHT * size;
        if !(r.top <= ky - 0.1 * size && ky <= r.bottom) {
            return None;
        }
        if world.front_window_at(edge + inward(side), ky).map(|w| w.id) != Some(window) {
            return None;
        }
        let x = edge - inward(side) * KICK_GAP * size;
        let piece = world.piece_at(st.owner, self.body.x)?;
        let room = (piece.x_start + self.cfg.half_w..=piece.x_end - self.cfg.half_w).contains(&x) && (world.bounds.left..world.bounds.right).contains(&x);
        room.then_some(x)
    }

    /// 🔤 창 옆면으로 달려가기 시작함 (쉬는 때가 지났고 JUMBLE_REACH 안에 찰 옆면이 있을 때만 — 다른 펫이 없어도). 시작했으면 true
    pub(crate) fn start_jumble(&mut self, world: &World) -> bool {
        if !self.cfg.prankster || self.standing.is_none() || self.clock < self.rascal.jumble_ready_at || self.rascal.letters.is_some() {
            return false;
        }
        let reach = JUMBLE_REACH * self.cfg.size;
        let Some((window, side, x)) = world
            .windows
            .iter()
            .flat_map(|w| [(w.id, Side::Left), (w.id, Side::Right)])
            .filter_map(|(id, side)| self.kick_x(world, id, side).map(|x| (id, side, x)))
            .filter(|&(_, _, x)| (x - self.body.x).abs() <= reach)
            .min_by(|a, b| (a.2 - self.body.x).abs().total_cmp(&(b.2 - self.body.x).abs()))
        else {
            return false;
        };
        self.rascal.jumble_ready_at = self.clock + behavior::range(&mut self.rascal.rng, JUMBLE_CALM_SECS);
        self.begin_rascal(RascalAct::Dash { window, side, x });
        true
    }

    /// 깔깔로 넘어감
    fn rascal_laugh(&mut self, extra: f64) {
        self.state = State::Rascal { act: RascalAct::Laugh { len: LAUGH_SECS + extra }, t: 0.0 };
    }

    /// 새 장난 (💥 새총 · 🦶 발 · 🥅 그물 · 🔤 달리기·차기) 한 틱 (t = 이번 틱까지 흐른 시간 — brain_rascal.rs tick_rascal이 넘겨줌)
    pub(super) fn tick_rascal_more(&mut self, dt: f64, world: &World, act: RascalAct, t: f64) {
        let next = State::Rascal { act, t };
        match act {
            RascalAct::Sling { fired } => {
                if !self.follow_anchor(world) {
                    self.start_fall();
                    return;
                }
                if !fired && t >= SLING_RELEASE {
                    self.fire_pebble(world);
                    self.state = State::Rascal { act: RascalAct::Sling { fired: true }, t };
                } else if t >= SLING_SECS {
                    self.rascal_laugh(0.0);
                } else {
                    self.state = next;
                }
            }
            RascalAct::Trip { .. } => {
                if !self.follow_anchor(world) {
                    self.start_fall();
                    return;
                }
                if t >= TRIP_SECS {
                    self.speech = Some(Speech::Hehe);
                    self.rascal_laugh(0.0);
                } else {
                    self.state = next;
                }
            }
            RascalAct::NetToss { to, half, thrown } => {
                if !self.follow_anchor(world) {
                    self.start_fall();
                    return;
                }
                if !thrown && t >= NET_RELEASE {
                    let size = self.cfg.size;
                    let from = (self.body.x + self.facing * 0.3 * size, self.body.y - 0.9 * size);
                    let hold = behavior::range(&mut self.rascal.rng, NET_HOLD_SECS);
                    self.rascal.net = Some(Net { from, to, half, t: 0.0, size, hold });
                    self.state = State::Rascal { act: RascalAct::NetToss { to, half, thrown: true }, t };
                } else if t >= NET_TOSS_SECS {
                    self.rascal_laugh(NET_FLIGHT_SECS);
                } else {
                    self.state = next;
                }
            }
            RascalAct::Dash { window, side, x } => {
                if t > DASH_SECS || world.window(window).is_none() {
                    self.end_rascal();
                    return;
                }
                let x = self.kick_x(world, window, side).unwrap_or(x);
                let dx = x - self.body.x;
                let step = self.cfg.walk_speed * DASH_PACE * self.soft_power() * dt;
                if dx.abs() > step {
                    self.facing = dx.signum();
                    if self.juggle_walk(world, self.facing, step).is_some() {
                        self.state = State::Rascal { act: RascalAct::Dash { window, side, x }, t };
                    }
                    return;
                }
                if self.juggle_walk(world, dx.signum(), dx.abs()).is_none() {
                    return;
                }
                self.facing = inward(side);
                self.state = State::Rascal { act: RascalAct::Kick { window, side, hit: false }, t: 0.0 };
            }
            RascalAct::Kick { window, side, hit } => {
                if !self.follow_anchor(world) {
                    self.start_fall();
                    return;
                }
                if !hit && t >= KICK_HIT {
                    if let Some(w) = world.window(window) {
                        let size = self.cfg.size;
                        let edge = if side == Side::Left { w.rect.left } else { w.rect.right };
                        let seed = self.rascal.rng.u32(..);
                        self.rascal.letters =
                            Some(Letters { x: edge, y: self.body.y - KICK_HEIGHT * size - 0.2 * size, floor: self.body.y, dir: -inward(side), t: 0.0, seed, size: LETTER_SIZE * size, landed: false });
                        self.speech = Some(Speech::Kick);
                    }
                    self.state = State::Rascal { act: RascalAct::Kick { window, side, hit: true }, t };
                } else if t >= KICK_SECS {
                    self.rascal_laugh(0.0);
                } else {
                    self.state = next;
                }
            }
            _ => self.end_rascal(),
        }
    }

    /// 매 틱 (상태와 상관없이): 💥 돌멩이가 닿으면 금 ("oops!")·오래된 금은 사라짐 · 🥅 그물이 내려앉고 찢어짐 · 🔤 글자가 사라짐
    pub(super) fn rascal_pranks_tick(&mut self, dt: f64) {
        let mut hit = false;
        for c in self.rascal.cracks.iter_mut() {
            let was = c.age < 0.0;
            c.age += dt;
            hit |= was && c.age >= 0.0;
        }
        self.rascal.cracks.retain(|c| c.age < c.len);
        if hit {
            self.speech = Some(Speech::Oops);
        }
        if matches!(self.state, State::Away) {
            self.rascal.net = None;
            self.rascal.letters = None;
            return;
        }
        if let Some(mut n) = self.rascal.net {
            let was = n.landed();
            n.t += dt;
            if !was && n.landed() {
                self.rascal.net_now = Some((n.to.0, n.to.1, n.half, n.hold));
            }
            self.rascal.net = (n.t < n.gone_at()).then_some(n);
        }
        if let Some(mut l) = self.rascal.letters {
            l.t += dt;
            if !l.landed && l.t >= LETTER_LAND_SECS {
                l.landed = true;
                self.drop_letters(&l);
            }
            self.rascal.letters = (l.t < LETTER_SECS).then_some(l);
        }
    }

    /// 🔤 바닥에 닿은 글자 몇 개를 물건으로 남김: 옆면 바깥 LETTER_SPREAD 안에 고르게 흩어 (한데 겹치지 않게) 바닥 조금 위에서 떨어뜨림
    fn drop_letters(&mut self, l: &Letters) {
        let rng = &mut self.rascal.rng;
        let n = rng.usize(LETTER_DROPS.0..=LETTER_DROPS.1);
        let body = self.cfg.size;
        let (near, far) = LETTER_SPREAD;
        let kinds = crate::object::ObjectKind::LETTERS;
        for i in 0..n {
            // 칸을 n개로 나눠 칸마다 하나씩 (칸 안에선 아무 데나)
            let k = (i as f64 + rng.f64()) / n as f64;
            let x = l.x + l.dir * body * (near + (far - near) * k);
            let kind = kinds[rng.usize(..kinds.len())];
            self.rascal.letter_drops.push((kind, x, l.floor - LETTER_DROP_RISE * body));
        }
    }

    /// 🔤 바닥에 닿아 물건으로 남을 글자들 (종류, 바닥 가운데 x, 떨어지기 시작할 y — 물리 px). 앱이 매 틱 꺼내 글자 물건을 만듦
    pub fn take_letter_drops(&mut self) -> Vec<(crate::object::ObjectKind, f64, f64)> {
        std::mem::take(&mut self.rascal.letter_drops)
    }

    /// 💥🥅🔤 덮개 창에 그릴 돌멩이·금·그물·글자
    pub(super) fn rascal_pranks_fx(&self, out: &mut Vec<MagicFx>) {
        for c in &self.rascal.cracks {
            if c.age < 0.0 {
                let k = 1.0 + c.age / PEBBLE_SECS;
                let (x, y) = (c.from.0 + (c.x - c.from.0) * k, c.from.1 + (c.y - c.from.1) * k);
                out.push(MagicFx::Pebble { x, y, size: PEBBLE_SIZE * c.body * (0.6 + 2.4 * k * k), k });
            } else {
                out.push(MagicFx::Crack { x: c.x.round(), y: c.y.round(), size: c.size.round(), seed: c.seed, alpha: c.alpha() });
            }
        }
        if let Some(n) = self.rascal.net {
            let (x, y) = n.pos();
            let k = (n.t / NET_FLIGHT_SECS).clamp(0.0, 1.0);
            let tear = (((n.t - NET_FLIGHT_SECS - n.hold) / NET_TEAR_SECS).clamp(0.0, 1.0) * 20.0).ceil() / 20.0;
            out.push(MagicFx::Net { x, y, w: 2.0 * n.half, h: NET_TALL * n.size, k, tear });
        }
        if let Some(l) = self.rascal.letters {
            out.push(MagicFx::Letters { x: l.x, y: l.y, floor: l.floor, dir: l.dir, size: l.size, t: l.t, seed: l.seed });
        }
    }
}

/// 🥅🦶 sync_rascal이 말썽이 (pets[i])마다: 방금 내려앉은 그물 밑의 펫을 가두고, 한가하면 곁을 지나 걸어오는 펫에게 발을 걺
pub(super) fn sync_pranks<T: AsRef<Pet> + AsMut<Pet>>(pets: &mut [T], i: usize) {
    let me = pets[i].as_ref().social_key;
    if let Some((cx, y, half, secs)) = pets[i].as_mut().rascal.net_now.take() {
        for j in 0..pets.len() {
            let p = pets[j].as_ref();
            if j != i && (p.body.x - cx).abs() <= half && (p.body.y - y).abs() <= 0.5 * p.cfg.size {
                pets[j].as_mut().be_netted(me, secs);
            }
        }
    }
    if !pets[i].as_ref().can_trip() {
        return;
    }
    let r = pets[i].as_ref();
    let (rx, ry, size, owner) = (r.body.x, r.body.y, r.cfg.size, r.standing.map(|s| s.owner));
    let Some(j) = (0..pets.len()).find(|&j| j != i && pets[j].as_ref().trippable_by(rx, ry, owner, size)) else { return };
    let (key, x) = (pets[j].as_ref().social_key, pets[j].as_ref().body.x);
    if pets[j].as_mut().be_tripped(me, rx) {
        pets[i].as_mut().start_foot_trip(key, x);
    }
}

#[cfg(test)]
mod unit {
    use super::*;

    #[test]
    fn pranks_stay_frequent_and_cheap() {
        assert_eq!(MAX_CRACKS, 3);
        assert_eq!((CRACK_SECS, CRACK_FADE_SECS), (7.0, 1.0), "6초쯤 보이고 7초에 다 사라짐");
        assert!(NET_HOLD_SECS.0 >= 6.0 && NET_HOLD_SECS.1 <= 10.0);
        let c = Crack { x: 0.0, y: 0.0, size: 10.0, seed: 1, age: 0.0, len: CRACK_SECS, from: (0.0, 0.0), body: 10.0 };
        assert_eq!(c.alpha(), 1.0);
        assert_eq!(Crack { age: 5.9, ..c }.alpha(), 1.0);
        assert_eq!(Crack { age: 6.75, ..c }.alpha(), 0.25);
    }
}
