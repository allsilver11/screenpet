//! 😜 말썽이 (pet.json `prankster` + RASCAL_ANIMS — PetConfig::prankster) — brain.rs의 자식 모듈. 다치는 일 없는 만화 같은 장난.
//!
//! - 💣 만화 폭탄 (Toss → Watch → Laugh): 가끔 (BOMB_CALM_SECS마다까지) 가로 BOMB_MIN…BOMB_REACH (몸 크기 배) 안에 다른 펫 (내 펫·손님)이 있으면
//!   후드에서 동그란 까만 폭탄을 꺼내 "heads up!" 포물선으로 던짐 (FLIGHT_SECS) → 그 펫 앞 바닥에서 심지가 FUSE_SECS 동안 지지직 →
//!   펑! (BOOM_SECS 동안 연기·별 — 덮개 창 MagicFx::Bomb·Boom). 둘레 BLAST_RADIUS 안의 펫은 모두 위로·바깥으로 휙 날아가고 (던진 것과 같은 공중 물리 —
//!   날아간 펫은 화면을 넘지 않음) 내려서면 💫 DIZZY_SECS 어질어질 (기절 State::Faint — 볼드모트 Stupefy와 같은 별) → 💢 말썽이 쪽을 째려봄 (GLARE_SECS).
//!   둘레의 바닥 물건도 휙 (ObjectPlay::Blast). 말썽이는 "hehe!" 하고 깔깔 (laugh)
//! - 👊 콕 찌르고 도망 (Sneak → Poke → Flee → Laugh): 가끔 (POKE_CALM_SECS마다까지) 같은 바닥 POKE_REACH 안의 펫 등 뒤로 살금살금 다가가 "bonk!" →
//!   곧장 빠르게 달아남 ("catch me!"). 맞은 펫은 💢 "hey!" 하고 CHASE_SECS 동안 쫓아오다 (State::Peeved chase) 포기하고 씩씩 "grr!"
//! - 💢 화난 표시: 째려보거나 쫓는 동안 (State::Peeved) 머리 위에 그림 (덮개 창 MagicFx::Anger — 마우스는 통과)
//! - 💥 새총 화면 금 · 🦶 발 걸기 · 🥅 그물 · 🔤 창 옆면 차서 글자 와르르 (몇 개는 진짜 글자 물건으로 남음)는 brain_rascal_pranks.rs (혼자여도 새총·글자 차기는 함)
//! - 훅: sync_rascal (앱이 매 틱 동물 update 뒤에 — sync_lifts가 부름): 펑에 날리기·찔린 펫이 쫓기·쫓는 펫에게 말썽이 자리 알려 주기
//!
//! 주사위는 자기 주사위(RascalMood.rng)로 굴림 — 평소 동작과 다른 동물의 주사위 순서는 그대로.

use super::hoist_moves::PetSpot;
use super::*;
use crate::magic::MagicFx;
use crate::play::ObjectPlay;

/// 처음 장난을 칠 수 있게 되는 때 (clock 초)
pub const FIRST_SECS: f64 = 12.0;
/// 한가할 때 장난을 떠올리는 빈도 (초당 — 🌱 power를 곱함)
pub const ACT_RATE: f64 = 0.15;
/// 장난 하나 뒤 다음 장난까지 (초)
pub const CALM_SECS: (f64, f64) = (8.0, 20.0);
/// 할 수 없던 때 (곁에 펫이 없음) 다시 굴리기까지 (초)
pub const RETRY_SECS: f64 = 5.0;

/// 💣 폭탄 사이 (초 — 1분 남짓에 한 번) · 첫 폭탄은 이 시각(clock)부터
pub const BOMB_CALM_SECS: (f64, f64) = (40.0, 90.0);
pub const FIRST_BOMB_SECS: f64 = 20.0;
/// 💣 던질 펫: 가로 BOMB_MIN…BOMB_REACH (내 몸 크기 배), 세로 BOMB_RISE 안 (나까지 날아가지 않게 너무 가까우면 안 던짐)
pub const BOMB_MIN: f64 = 1.8;
pub const BOMB_REACH: f64 = 8.0;
pub const BOMB_RISE: f64 = 3.0;
/// 💣 그 펫 몸 크기의 이만큼 말썽이 쪽 앞에 떨어짐 (그 펫은 바깥으로 날아감)
pub const BOMB_SHORT: f64 = 0.35;
/// 💣 던지기 그림 (toss 3칸) 시간 · 손을 떠나는 때 (초)
pub const TOSS_SECS: f64 = 0.9;
pub const TOSS_RELEASE: f64 = 0.55;
/// 💣 날아가는 시간 · 포물선 꼭대기 (말썽이 몸 크기 배) · 심지가 타는 시간 · 펑 연기 (초)
pub const FLIGHT_SECS: f64 = 0.9;
pub const FLIGHT_RISE: f64 = 1.6;
pub const FUSE_SECS: f64 = 2.0;
pub const BOOM_SECS: f64 = 0.9;
/// 💣 폭탄 크기 · 펑 크기 (말썽이 몸 크기 배 — 덮개 창이 그림)
pub const BOMB_SIZE: f64 = 0.24;
pub const BOOM_SIZE: f64 = 1.6;
/// 💥 날리는 둘레 (말썽이 몸 크기 배 — 가로, 세로는 BLAST_TALL배)
pub const BLAST_RADIUS: f64 = 1.8;
pub const BLAST_TALL: f64 = 0.8;
/// 💥 날아가는 높이 · 가로 거리 (그 펫 몸 크기 배 — 폭탄에 가까울수록 이만큼, 둘레 끝은 BLAST_EDGE배)
pub const BLAST_RISE: f64 = 1.6;
pub const BLAST_FAR: f64 = 1.6;
pub const BLAST_EDGE: f64 = 0.6;
/// 💫 내려선 뒤 어질어질 (초) · 이만큼 안에 못 내려서면 잊음 (초)
pub const DIZZY_SECS: f64 = 2.5;
pub const DAZE_WAIT_SECS: f64 = 6.0;
/// 💢 어질어질 뒤 째려보기 (초) · 그걸 기다리는 최대 시간 (초)
pub const GLARE_SECS: f64 = 2.0;
pub const GLARE_WAIT_SECS: f64 = 15.0;
/// 😆 깔깔 (초)
pub const LAUGH_SECS: f64 = 1.6;

/// 👊 찌르기 사이 (초) · 첫 찌르기는 이 시각(clock)부터
pub const POKE_CALM_SECS: (f64, f64) = (35.0, 80.0);
pub const FIRST_POKE_SECS: f64 = 15.0;
/// 👊 찌를 펫: 같은 바닥 가로 이만큼 (내 몸 크기 배) 안
pub const POKE_REACH: f64 = 6.0;
/// 👊 살금살금 빠르기 (걷기 배) · 이만큼 못 닿으면 그만둠 (초)
pub const SNEAK_PACE: f64 = 0.7;
pub const SNEAK_SECS: f64 = 8.0;
/// 👊 콕 (poke 2칸) 시간 · 맞는 때 (초)
pub const POKE_SECS: f64 = 0.5;
pub const POKE_HIT: f64 = 0.25;
/// 🏃 달아나는 빠르기 (걷기 배 — 🌱 soft_power) · 시간 (초)
pub const FLEE_PACE: f64 = 2.6;
pub const FLEE_SECS: (f64, f64) = (4.0, 5.5);
/// 💢 쫓는 시간 (초) · 빠르기 (걷기 배) · 이만큼 (그 펫 몸 크기 배) 가까우면 더 다가가지 않음 · 포기하고 씩씩 (초)
pub const CHASE_SECS: (f64, f64) = (3.0, 4.5);
pub const CHASE_PACE: f64 = 2.0;
pub const CATCH_GAP: f64 = 0.5;
pub const HUFF_SECS: f64 = 1.8;
/// 💢 화난 표시 크기 (그 펫 몸 크기 배)
pub const ANGER_SIZE: f64 = 0.22;

/// 💣 날아가는·지지직 타는·펑 터진 폭탄 (물리 px)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bomb {
    /// 손을 떠난 자리
    pub from: (f64, f64),
    /// 떨어지는 바닥 자리
    pub to: (f64, f64),
    /// 손을 떠난 뒤 흐른 시간 (초)
    pub t: f64,
    /// 던진 말썽이 몸 크기 (물리 px — 둘레·그림 크기)
    pub size: f64,
}

impl Bomb {
    /// 펑 터지는 때 (손을 떠난 뒤 초)
    pub fn boom_at() -> f64 {
        FLIGHT_SECS + FUSE_SECS
    }

    /// 지금 폭탄 가운데 (날아가는 중엔 포물선, 떨어진 뒤엔 바닥 위)
    pub fn pos(&self) -> (f64, f64) {
        let r = BOMB_SIZE * self.size * 0.5;
        if self.t >= FLIGHT_SECS {
            return (self.to.0, self.to.1 - r);
        }
        let u = (self.t / FLIGHT_SECS).clamp(0.0, 1.0);
        let x = self.from.0 + (self.to.0 - self.from.0) * u;
        let y = self.from.1 + (self.to.1 - r - self.from.1) * u - 4.0 * FLIGHT_RISE * self.size * u * (1.0 - u);
        (x, y)
    }

    /// 펑 터졌음
    pub fn exploded(&self) -> bool {
        self.t >= Self::boom_at()
    }
}

/// 말썽이가 하는 일 (State::Rascal — t는 이 단계에 들어선 뒤 흐른 시간)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RascalAct {
    /// 💣 후드에서 꺼내 던짐 (to = 떨어질 바닥 자리, thrown = 이미 손을 떠남)
    Toss { to: (f64, f64), thrown: bool },
    /// 💣 심지가 타는 걸 보며 킥킥 (펑 하면 깔깔로)
    Watch,
    /// 👊 그 펫 등 뒤 x로 살금살금
    Sneak { key: u64, x: f64 },
    /// 👊 콕! (hit = 이미 찔렀음)
    Poke { key: u64, hit: bool },
    /// 🏃 dir 쪽으로 냅다 달아남 (len초)
    Flee { len: f64 },
    /// 😆 깔깔 (len초)
    Laugh { len: f64 },
    /// 💥 새총을 화면 쪽으로 당겼다 퓽 (fired = 이미 쏨 — brain_rascal_pranks.rs)
    Sling { fired: bool },
    /// 🦶 지나가는 그 펫 (key)에게 발을 쓱
    Trip { key: u64 },
    /// 🥅 그물을 휙 (to = 떨어질 바닥 가운데, half = 반폭, thrown = 이미 손을 떠남)
    NetToss { to: (f64, f64), half: f64, thrown: bool },
    /// 🔤 창(window) 옆면(side) 앞 x로 달려감
    Dash { window: u64, side: Side, x: f64 },
    /// 🔤 그 창 옆면을 뻥 (hit = 이미 참)
    Kick { window: u64, side: Side, hit: bool },
}

/// 말썽이의 기억 (폭탄·찌르기) · 당한 펫의 기억 (어질어질·째려보기·쫓기 — 누구나)
#[derive(Debug, Clone)]
pub struct RascalMood {
    pub(super) rng: fastrand::Rng,
    /// 이 시각(clock)부터 새 장난을 떠올림
    pub(super) ready_at: f64,
    /// 💣 이 시각부터 폭탄을 던질 수 있음
    pub(super) bomb_ready_at: f64,
    /// 👊 이 시각부터 찌를 수 있음
    pub(super) poke_ready_at: f64,
    /// 💣 날아가거나 타거나 터진 폭탄
    pub(super) bomb: Option<Bomb>,
    /// 💥 방금 펑 (가운데 x, 바닥 y, 가로 둘레 — sync_rascal이 한 번 꺼냄)
    boom_now: Option<(f64, f64, f64)>,
    /// 👊 방금 찌른 펫 (sync_rascal이 한 번 꺼냄)
    poke_now: Option<u64>,
    /// 💢 (당한 쪽) 나에게 장난친 말썽이 (social_key)
    pub(super) grudge: Option<u64>,
    /// 💢 (당한 쪽) 그 말썽이의 지금 x (sync_rascal이 매 틱 — 없으면 화면에 없음)
    pub(super) grudge_x: Option<f64>,
    /// 💫 (당한 쪽) 날아간 뒤 이 시각까지 내려서면 어질어질
    pub(super) daze_until: f64,
    /// 💢 (당한 쪽) 어질어질이 끝나면 이 시각까지 째려봄
    pub(super) glare_until: f64,
    /// 💢 (당한 쪽) 째려보는 대신 쫓아감 (발 걸려 넘어졌을 때)
    pub(super) chase_next: bool,
    /// 💥 이 시각부터 새총을 쏠 수 있음 · 🦶 발을 걸 수 있음 · 🥅 그물 · 🔤 창 차기
    pub(super) sling_ready_at: f64,
    pub(super) trip_ready_at: f64,
    pub(super) net_ready_at: f64,
    pub(super) jumble_ready_at: f64,
    /// 💥 화면의 금 (날아가는 돌멩이 포함 — brain_rascal_pranks.rs)
    pub(super) cracks: Vec<super::rascal_pranks::Crack>,
    /// 💣 펑이 금을 남길 몫 (보통 BOOM_CRACK_CHANCE — 테스트가 바꿈)
    pub(super) crack_chance: f64,
    /// 🥅 날아가거나 덮여 있는 그물
    pub(super) net: Option<super::rascal_pranks::Net>,
    /// 🥅 방금 그물이 내려앉음 (가운데 x, 바닥 y, 반폭, 갇히는 초 — sync_rascal이 한 번 꺼냄)
    pub(super) net_now: Option<(f64, f64, f64, f64)>,
    /// 🔤 쏟아진 글자
    pub(super) letters: Option<super::rascal_pranks::Letters>,
    /// 🔤 바닥에 닿아 물건으로 남을 글자 (종류, 바닥 가운데 x, 떨어지기 시작할 y — 앱이 take_letter_drops로 한 번 꺼냄)
    pub(super) letter_drops: Vec<(crate::object::ObjectKind, f64, f64)>,
}

impl RascalMood {
    /// 시드로 난수를 따로 둠. 첫 장난은 FIRST_SECS 뒤부터
    pub(super) fn new(seed: u64) -> Self {
        RascalMood {
            rng: fastrand::Rng::with_seed(seed ^ 0x7261_7363),
            ready_at: FIRST_SECS,
            bomb_ready_at: FIRST_BOMB_SECS,
            poke_ready_at: FIRST_POKE_SECS,
            bomb: None,
            boom_now: None,
            poke_now: None,
            grudge: None,
            grudge_x: None,
            daze_until: f64::NEG_INFINITY,
            glare_until: f64::NEG_INFINITY,
            chase_next: false,
            sling_ready_at: super::rascal_pranks::FIRST_SLING_SECS,
            trip_ready_at: super::rascal_pranks::FIRST_TRIP_SECS,
            net_ready_at: super::rascal_pranks::FIRST_NET_SECS,
            jumble_ready_at: super::rascal_pranks::FIRST_JUMBLE_SECS,
            cracks: Vec::new(),
            crack_chance: super::rascal_pranks::BOOM_CRACK_CHANCE,
            net: None,
            net_now: None,
            letters: None,
            letter_drops: Vec::new(),
        }
    }
}

impl Pet {
    /// 😜 말썽이임 (다른 펫이 봄)
    pub fn is_rascal(&self) -> bool {
        self.cfg.prankster
    }

    /// 💣 지금 날아가거나 타거나 터진 폭탄 (테스트·다른 펫이 봄)
    pub fn rascal_bomb(&self) -> Option<Bomb> {
        self.rascal.bomb
    }

    /// 💢 화가 나 있음 (째려보거나 쫓는 중)
    pub fn is_peeved(&self) -> bool {
        matches!(self.state, State::Peeved { .. })
    }

    /// 💢 쫓는 중
    pub fn is_chasing_rascal(&self) -> bool {
        matches!(self.state, State::Peeved { chase: true, .. })
    }

    /// 하는 일별 그림
    pub(super) fn rascal_anim(&self, act: RascalAct) -> Anim {
        match act {
            RascalAct::Toss { .. } => Anim::Toss,
            RascalAct::Watch | RascalAct::Laugh { .. } => Anim::Laugh,
            RascalAct::Sneak { .. } => Anim::Sneak,
            RascalAct::Poke { .. } => Anim::Poke,
            RascalAct::Flee { .. } | RascalAct::Dash { .. } => Anim::Run,
            RascalAct::Sling { .. } => Anim::Sling,
            RascalAct::Trip { .. } | RascalAct::Kick { .. } => Anim::Trip,
            RascalAct::NetToss { .. } => Anim::Throw,
        }
    }

    /// 💢 화난 펫의 그림: 쫓으면 달리기, 아니면 씩씩 (옆모습이라 말썽이 쪽을 봄)
    pub(super) fn peeved_anim(&self, chase: bool) -> Anim {
        match (chase, self.cfg.hops) {
            (true, true) => self.hop_anim(Move::Run),
            (true, false) => Anim::Run,
            (false, _) => Anim::Annoyed,
        }
    }

    /// 매 틱 (상태와 상관없이): 폭탄이 날고 타다가 때가 되면 펑 (말썽이가 화면을 떠나면 사라짐)
    pub(super) fn rascal_tick(&mut self, dt: f64) {
        // 💥 금 · 🥅 그물 · 🔤 글자 (brain_rascal_pranks.rs)
        self.rascal_pranks_tick(dt);
        let Some(mut b) = self.rascal.bomb else { return };
        if matches!(self.state, State::Away) {
            self.rascal.bomb = None;
            return;
        }
        let was = b.exploded();
        b.t += dt;
        if !was && b.exploded() {
            let r = BLAST_RADIUS * b.size;
            self.rascal.boom_now = Some((b.to.0, b.to.1, r));
            self.play.event = Some(ObjectPlay::Blast { x: b.to.0, y: b.to.1, reach: r });
            self.speech = Some(Speech::Hehe);
            // 💥 가끔 펑이 화면에 금을 남김
            if self.rascal.rng.f64() < self.rascal.crack_chance {
                self.boom_crack(b.to, b.size);
            }
        }
        self.rascal.bomb = if b.t < Bomb::boom_at() + BOOM_SECS { Some(b) } else { None };
    }

    /// 매 틱 (해그리드 놀이 옆): 하는 중이면 그 한 틱, 아니면 가끔 💣 폭탄 또는 👊 찌르기. 처리했으면 true
    pub(super) fn update_rascal(&mut self, dt: f64, world: &World) -> bool {
        if !self.cfg.prankster {
            return false;
        }
        if let State::Rascal { act, t } = self.state {
            self.tick_rascal(dt, world, act, t + dt);
            return true;
        }
        if !self.play_free() || self.romp_interrupted() || self.is_user_away() || self.clock < self.rascal.ready_at {
            return false;
        }
        if self.rascal.rng.f64() >= ACT_RATE * self.power() * dt {
            return false;
        }
        if self.start_some_prank(world) {
            return true;
        }
        // 할 수 없던 것 (곁에 펫이 없음·아직 쉬는 때) — 조금 뒤 다시
        self.rascal.ready_at = self.clock + RETRY_SECS;
        false
    }

    /// 새 장난을 시작함: 쉬는 박자를 지우고 다음 장난 때를 정함
    pub(super) fn begin_rascal(&mut self, act: RascalAct) {
        self.pacing.after_beat = None;
        self.clear_hover();
        self.rascal.ready_at = self.clock + behavior::range(&mut self.rascal.rng, CALM_SECS);
        self.state = State::Rascal { act, t: 0.0 };
    }

    /// 장난을 끝내고 쉬는 박자로
    pub(super) fn end_rascal(&mut self) {
        self.state = self.rest_beat();
    }

    /// 💣 던질 펫: 디딤판에 선 다른 펫 중 가로 BOMB_MIN…BOMB_REACH, 세로 BOMB_RISE 안의 가장 가까운 펫
    fn bomb_target(&self) -> Option<PetSpot> {
        let (x, y, size) = (self.body.x, self.body.y, self.cfg.size);
        self.hoist
            .spots
            .iter()
            .filter(|s| s.owner.is_some() && s.key != self.social_key)
            .filter(|s| (BOMB_MIN * size..=BOMB_REACH * size).contains(&(s.x - x).abs()) && (s.y - y).abs() <= BOMB_RISE * size)
            .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
            .copied()
    }

    /// 💣 곁의 펫에게 폭탄을 던지기 시작함 (서 있고, 폭탄 쉬는 때가 지났고, 던질 펫이 있을 때만). 시작했으면 true
    pub(crate) fn start_bomb(&mut self) -> bool {
        if !self.cfg.prankster || self.standing.is_none() || self.rascal.bomb.is_some() || self.clock < self.rascal.bomb_ready_at {
            return false;
        }
        let Some(spot) = self.bomb_target() else { return false };
        let dir = (spot.x - self.body.x).signum();
        self.facing = dir;
        let to = (spot.x - dir * BOMB_SHORT * spot.size, spot.y);
        self.rascal.bomb_ready_at = self.clock + behavior::range(&mut self.rascal.rng, BOMB_CALM_SECS);
        self.speech = Some(Speech::HeadsUp);
        self.begin_rascal(RascalAct::Toss { to, thrown: false });
        true
    }

    /// 👊 찌를 펫: 같은 바닥 조각 위 POKE_REACH 안의 들 수 있는 가장 가까운 펫
    fn poke_target(&self, world: &World) -> Option<PetSpot> {
        let st = self.standing?;
        let piece = world.piece_at(st.owner, self.body.x)?;
        let (x, y, size) = (self.body.x, self.body.y, self.cfg.size);
        self.hoist
            .spots
            .iter()
            .filter(|s| s.liftable && s.owner == Some(st.owner) && (s.y - y).abs() <= crate::juggle::SAME_LEVEL_PX)
            .filter(|s| (s.x - x).abs() <= POKE_REACH * size && (piece.x_start..=piece.x_end).contains(&s.x))
            .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
            .copied()
    }

    /// 👊 그 펫 등 뒤 자리 (보는 쪽의 반대편 — 바닥 조각 안으로). 설 자리가 없으면 None
    fn behind_x(&self, spot: &PetSpot, world: &World) -> Option<f64> {
        let st = self.standing?;
        let piece = world.piece_at(st.owner, self.body.x)?;
        let gap = 0.3 * self.cfg.size + 0.3 * spot.size;
        let (lo, hi) = (piece.x_start + self.cfg.half_w, piece.x_end - self.cfg.half_w);
        if lo > hi {
            return None;
        }
        // 등 뒤가 막혔으면 (바닥 끝) 앞쪽이라도
        [spot.x - spot.facing * gap, spot.x + spot.facing * gap].into_iter().find(|x| (lo..=hi).contains(x))
    }

    /// 👊 곁의 펫 등 뒤로 살금살금 다가가기 시작함 (찌르기 쉬는 때가 지났고 찌를 펫이 있을 때만). 시작했으면 true
    pub(crate) fn start_poke(&mut self, world: &World) -> bool {
        if !self.cfg.prankster || self.clock < self.rascal.poke_ready_at {
            return false;
        }
        let Some(spot) = self.poke_target(world) else { return false };
        let Some(x) = self.behind_x(&spot, world) else { return false };
        self.rascal.poke_ready_at = self.clock + behavior::range(&mut self.rascal.rng, POKE_CALM_SECS);
        self.begin_rascal(RascalAct::Sneak { key: spot.key, x });
        true
    }

    /// 말썽이 장난 한 틱 (t = 이번 틱까지 흐른 시간)
    fn tick_rascal(&mut self, dt: f64, world: &World, act: RascalAct, t: f64) {
        if self.romp_interrupted() || self.is_user_away() {
            self.end_rascal();
            return;
        }
        let next = |act| State::Rascal { act, t };
        match act {
            RascalAct::Toss { to, thrown } => {
                if !self.follow_anchor(world) {
                    self.start_fall();
                    return;
                }
                if !thrown && t >= TOSS_RELEASE {
                    let size = self.cfg.size;
                    let from = (self.body.x + self.facing * 0.3 * size, self.body.y - 0.75 * size);
                    self.rascal.bomb = Some(Bomb { from, to, t: 0.0, size });
                    self.state = next(RascalAct::Toss { to, thrown: true });
                } else if t >= TOSS_SECS {
                    self.state = State::Rascal { act: RascalAct::Watch, t: 0.0 };
                } else {
                    self.state = next(act);
                }
            }
            RascalAct::Watch => {
                if !self.follow_anchor(world) {
                    self.start_fall();
                    return;
                }
                let done = self.rascal.bomb.is_none_or(|b| b.exploded());
                self.state = if done || t > Bomb::boom_at() + 1.0 { State::Rascal { act: RascalAct::Laugh { len: LAUGH_SECS }, t: 0.0 } } else { next(act) };
            }
            RascalAct::Sneak { key, x } => {
                let Some(spot) = self.hoist.spots.iter().find(|s| s.key == key).copied().filter(|s| s.liftable) else {
                    self.end_rascal();
                    return;
                };
                if t > SNEAK_SECS {
                    self.end_rascal();
                    return;
                }
                let x = self.behind_x(&spot, world).unwrap_or(x);
                let dx = x - self.body.x;
                let step = self.cfg.walk_speed * SNEAK_PACE * dt;
                if dx.abs() > step {
                    self.facing = dx.signum();
                    if self.juggle_walk(world, self.facing, step).is_some() {
                        self.state = next(RascalAct::Sneak { key, x });
                    }
                    return;
                }
                if self.juggle_walk(world, dx.signum(), dx.abs()).is_none() {
                    return;
                }
                if (spot.x - self.body.x).abs() > 1.0 {
                    self.facing = (spot.x - self.body.x).signum();
                }
                self.state = State::Rascal { act: RascalAct::Poke { key, hit: false }, t: 0.0 };
            }
            RascalAct::Poke { key, hit } => {
                if !self.follow_anchor(world) {
                    self.start_fall();
                    return;
                }
                if !hit && t >= POKE_HIT {
                    self.rascal.poke_now = Some(key);
                    self.speech = Some(Speech::Bonk);
                    self.state = next(RascalAct::Poke { key, hit: true });
                } else if t >= POKE_SECS {
                    // 찌른 펫 반대쪽으로 냅다
                    let away = self.hoist.spots.iter().find(|s| s.key == key).map_or(-self.facing, |s| {
                        let d = self.body.x - s.x;
                        if d.abs() > 1.0 { d.signum() } else { -self.facing }
                    });
                    self.facing = away;
                    self.speech = Some(Speech::CatchMe);
                    let len = behavior::range(&mut self.rascal.rng, FLEE_SECS);
                    self.state = State::Rascal { act: RascalAct::Flee { len }, t: 0.0 };
                } else {
                    self.state = next(act);
                }
            }
            RascalAct::Flee { len } => {
                let step = self.cfg.walk_speed * FLEE_PACE * self.soft_power() * dt;
                let Some(blocked) = self.juggle_walk(world, self.facing, step) else { return };
                if blocked {
                    self.facing = -self.facing;
                }
                if t < len {
                    self.state = next(act);
                } else {
                    self.speech = Some(Speech::Hehe);
                    self.state = State::Rascal { act: RascalAct::Laugh { len: LAUGH_SECS }, t: 0.0 };
                }
            }
            RascalAct::Sling { .. } | RascalAct::Trip { .. } | RascalAct::NetToss { .. } | RascalAct::Dash { .. } | RascalAct::Kick { .. } => {
                self.tick_rascal_more(dt, world, act, t);
            }
            RascalAct::Laugh { len } => {
                if !self.follow_anchor(world) {
                    self.start_fall();
                    return;
                }
                if t < len {
                    self.state = next(act);
                } else {
                    self.end_rascal();
                }
            }
        }
    }

    /// 💥 펑에 날아갈 수 있는 때: 디딤판 위 (또는 나는 동물) 평범하게 쉬거나 걷거나 자거나 화난 중 — 잡힘·들림·집·창 안·먹는 중·떠나는 길은 아님
    fn blast_ok(&self) -> bool {
        if self.housed || self.inside.is_some() || self.food.is_some() || self.is_held() || self.is_heading_out() || self.home_trip.is_some() {
            return false;
        }
        (self.standing.is_some() || self.cfg.flies)
            && matches!(
                self.state,
                State::Move { .. }
                    | State::Idle { .. }
                    | State::Turn { .. }
                    | State::Land { .. }
                    | State::Sleep { .. }
                    | State::Trick { .. }
                    | State::Tickled { .. }
                    | State::Annoyed { .. }
                    | State::Hungry { .. }
                    | State::Huff { .. }
                    | State::Special { .. }
                    | State::Greet { .. }
                    | State::Chase { .. }
                    | State::Flee { .. }
                    | State::Faint { .. }
                    | State::Gloom { .. }
                    | State::Peeved { .. }
            )
    }

    /// 💥 (bx, by) 펑 둘레 (가로 reach)에 들었음
    fn in_blast(&self, bx: f64, by: f64, reach: f64) -> bool {
        (self.body.x - bx).abs() <= reach && (self.body.y - by).abs() <= reach * BLAST_TALL
    }

    /// 💥 말썽이 (by_key)의 폭탄이 (bx, by)에서 펑 (가로 둘레 reach): 날아갈 수 있으면 위로·바깥으로 휙 (가까울수록 멀리) →
    /// 걷는 펫은 내려서면 💫 어질어질 → 💢 째려봄. 날아갔으면 true
    pub fn be_blasted(&mut self, bx: f64, by: f64, reach: f64, by_key: u64) -> bool {
        if !self.in_blast(bx, by, reach) || !self.blast_ok() {
            return false;
        }
        let dx = self.body.x - bx;
        let dir = if dx.abs() > 1.0 { dx.signum() } else { self.facing };
        let k = 1.0 - (1.0 - BLAST_EDGE) * (dx.abs() / reach.max(1.0)).min(1.0);
        let size = self.cfg.size;
        let g = crate::physics::GRAVITY;
        let vy = -(2.0 * g * BLAST_RISE * size * k).sqrt();
        let flight = 2.0 * vy.abs() / g;
        self.pacing.after_beat = None;
        self.clear_hover();
        self.standing = None;
        self.thrown = false;
        self.flight = None;
        self.hover_at = None;
        self.body.vx = dir * BLAST_FAR * size * k / flight;
        self.body.vy = vy;
        self.facing = -dir;
        self.state = State::Air { anim: Anim::Fall };
        self.speech = Some(Speech::Whoa);
        self.rascal.grudge = Some(by_key);
        self.rascal.grudge_x = None;
        if !self.cfg.flies {
            self.rascal.daze_until = self.clock + DAZE_WAIT_SECS;
        }
        self.rascal.glare_until = self.clock + GLARE_WAIT_SECS;
        true
    }

    /// 👊 말썽이 (by_key, from_x)에게 콕 찔림: 쉬거나 걷던 중이면 💢 "hey!" 하고 쫓아감. 쫓기 시작했으면 true
    pub fn be_poked(&mut self, from_x: f64, by_key: u64) -> bool {
        if !self.lift_ok() || self.cfg.flies {
            return false;
        }
        self.pacing.after_beat = None;
        self.clear_hover();
        self.wobble_timer = stomp_moves::WOBBLE_SECS;
        self.rascal.grudge = Some(by_key);
        self.rascal.grudge_x = Some(from_x);
        if (from_x - self.body.x).abs() > 1.0 {
            self.facing = (from_x - self.body.x).signum();
        }
        self.speech = Some(Speech::Hey);
        let len = behavior::range(&mut self.rascal.rng, CHASE_SECS);
        self.state = State::Peeved { t: 0.0, len, chase: true };
        true
    }

    /// 💢 말썽이가 지금 x에 있음 (sync_rascal이 매 틱 — None이면 화면에 없음)
    pub fn see_rascal(&mut self, x: Option<f64>) {
        self.rascal.grudge_x = x;
    }

    /// 💫💢 당한 펫 한 틱 (누구나 — 기절 확인 앞에서): 날아갔다 내려서면 어질어질, 어질어질이 끝나면 째려봄, 화난 중이면 쫓거나 씩씩.
    /// 이번 틱을 여기서 처리했으면 true (어질어질을 막 시작했으면 false — 기절 틱이 이어서 처리)
    pub(super) fn update_rascal_victim(&mut self, dt: f64, world: &World) -> bool {
        let landed = self.standing.is_some() && matches!(self.state, State::Land { .. } | State::Idle { .. } | State::Move { .. } | State::Turn { .. });
        if self.clock < self.rascal.daze_until && landed && !self.housed {
            self.rascal.daze_until = f64::NEG_INFINITY;
            self.pacing.after_beat = None;
            self.speech = Some(Speech::Dazed);
            self.state = State::Faint { t: 0.0, len: DIZZY_SECS };
            return false;
        }
        let waiting = self.clock < self.rascal.daze_until || self.is_fainted();
        if self.clock < self.rascal.glare_until && !waiting && landed && !self.housed {
            self.rascal.glare_until = f64::NEG_INFINITY;
            self.pacing.after_beat = None;
            if std::mem::take(&mut self.rascal.chase_next) {
                // 🦶 발 걸려 넘어진 펫은 일어나 쫓아감
                self.speech = Some(Speech::Hey);
                let len = behavior::range(&mut self.rascal.rng, CHASE_SECS);
                self.state = State::Peeved { t: 0.0, len, chase: true };
            } else {
                self.speech = Some(Speech::Grr);
                self.state = State::Peeved { t: 0.0, len: GLARE_SECS, chase: false };
            }
        }
        let State::Peeved { t, len, chase } = self.state else { return false };
        if self.romp_interrupted() {
            self.end_peeve();
            return false;
        }
        let t = t + dt;
        if let Some(rx) = self.rascal.grudge_x {
            let dx = rx - self.body.x;
            if dx.abs() > 1.0 {
                self.facing = dx.signum();
            }
            if chase && dx.abs() > CATCH_GAP * self.cfg.size {
                let step = (self.cfg.walk_speed * CHASE_PACE * dt).min(dx.abs() - CATCH_GAP * self.cfg.size);
                if self.juggle_walk(world, self.facing, step).is_none() {
                    return true;
                }
            } else if !self.follow_anchor(world) {
                self.start_fall();
                return true;
            }
        } else if !self.follow_anchor(world) {
            self.start_fall();
            return true;
        }
        self.state = if t < len {
            State::Peeved { t, len, chase }
        } else if chase {
            // 못 잡고 포기: 씩씩
            self.speech = Some(Speech::Grr);
            State::Peeved { t: 0.0, len: HUFF_SECS, chase: false }
        } else {
            self.rascal.grudge = None;
            self.rest_beat()
        };
        true
    }

    /// 💢 화를 그만둠 (사용자 볼일 등): 잊고 쉼
    fn end_peeve(&mut self) {
        self.rascal.grudge = None;
        self.rascal.glare_until = f64::NEG_INFINITY;
        self.rascal.chase_next = false;
        self.state = self.rest_beat();
    }

    /// 💣💥💢 덮개 창에 그릴 폭탄·펑 (말썽이) · 화난 표시 (당한 펫)
    pub(super) fn rascal_fx(&self, out: &mut Vec<MagicFx>) {
        if let Some(b) = self.rascal.bomb {
            let size = BOMB_SIZE * b.size;
            if b.exploded() {
                let k = ((b.t - Bomb::boom_at()) / BOOM_SECS).clamp(0.0, 1.0);
                out.push(MagicFx::Boom { x: b.to.0, y: b.to.1, size: BOOM_SIZE * b.size, k });
            } else {
                let (x, y) = b.pos();
                let fuse = if b.t < FLIGHT_SECS { 1.0 } else { 1.0 - (b.t - FLIGHT_SECS) / FUSE_SECS };
                out.push(MagicFx::Bomb { x, y, size, fuse: fuse.clamp(0.0, 1.0), t: b.t });
            }
        }
        if self.is_peeved() {
            let (_, top) = self.window_pos();
            let size = self.cfg.size;
            out.push(MagicFx::Anger { x: self.body.x + self.facing * 0.22 * size, y: top + 0.12 * size, size: ANGER_SIZE * size, t: self.clock });
        }
        // 💥 금·돌멩이 · 🥅 그물 · 🔤 글자 (brain_rascal_pranks.rs)
        self.rascal_pranks_fx(out);
    }
}

/// 💥👊 앱이 매 틱 동물 update 뒤에 (sync_lifts가 부름): 펑 둘레의 펫을 날리고, 찔린 펫이 쫓게 하고, 화난 펫에게 말썽이 자리를 알려 줌
pub(super) fn sync_rascal<T: AsRef<Pet> + AsMut<Pet>>(pets: &mut [T]) {
    for i in 0..pets.len() {
        let me = pets[i].as_ref().social_key;
        if let Some((bx, by, reach)) = pets[i].as_mut().rascal.boom_now.take() {
            for j in 0..pets.len() {
                if j != i {
                    pets[j].as_mut().be_blasted(bx, by, reach, me);
                }
            }
        }
        // 🥅 그물이 내려앉음 · 🦶 지나가는 펫 발 걸기 (brain_rascal_pranks.rs)
        super::rascal_pranks::sync_pranks(pets, i);
        if let Some(key) = pets[i].as_mut().rascal.poke_now.take() {
            let x = pets[i].as_ref().body.x;
            if let Some(j) = pets.iter().position(|p| p.as_ref().social_key == key) {
                if j != i {
                    pets[j].as_mut().be_poked(x, me);
                }
            }
        }
    }
    for j in 0..pets.len() {
        let Some(key) = pets[j].as_ref().rascal.grudge else { continue };
        let x = pets.iter().find(|p| p.as_ref().social_key == key && !p.as_ref().is_away()).map(|p| p.as_ref().body.x);
        pets[j].as_mut().see_rascal(x);
    }
}
