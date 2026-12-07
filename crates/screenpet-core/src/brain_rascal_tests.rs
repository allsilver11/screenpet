//! 😜 말썽이 (brain_rascal.rs): 💣 만화 폭탄 (둘레의 펫이 휙 날아가 💫 어질어질 → 💢 째려봄, 둘레 밖은 그대로) ·
//! 👊 등 뒤로 살금살금 콕 찌르고 도망 (찔린 펫은 💢 쫓다가 포기하고 씩씩) · 쉬는 때 (쿨다운)

use super::hoist_moves::{notice_pets, sync_lifts};
use super::rascal_moves::{self as rs, Bomb, RascalAct};
use super::swing_tests::resting;
use super::tests::world;
use super::*;
use crate::magic::MagicFx;
use crate::play::ObjectPlay;
use crate::test_util::{pet_cfg, DT};

/// 말썽이 설정 (그림 없이 — 테스트용 평범한 몸 + prankster)
fn rascal_cfg() -> PetConfig {
    PetConfig { prankster: true, walk_speed: 90.0, size: 110.0, half_w: 30.0, ..pet_cfg() }
}

/// 바닥(x)에 쉬는 말썽이 (social_key 1) — 장난은 테스트가 시작
fn rascal(x: f64, w: &World) -> Pet {
    let mut p = resting(rascal_cfg(), x, 3, w);
    p.hush_stage();
    p.rascal.ready_at = f64::INFINITY;
    p.rascal.bomb_ready_at = 0.0;
    p.rascal.poke_ready_at = 0.0;
    // 💥🦶🥅🔤 새 장난은 brain_rascal_pranks_tests.rs가 봄
    for r in [&mut p.rascal.sling_ready_at, &mut p.rascal.trip_ready_at, &mut p.rascal.net_ready_at, &mut p.rascal.jumble_ready_at] {
        *r = f64::INFINITY;
    }
    p.social_key = 1;
    p
}

/// 바닥(x)에 쉬는 평범한 펫 (social_key key)
fn buddy(x: f64, key: u64, w: &World) -> Pet {
    let mut p = resting(pet_cfg(), x, 7 + key, w);
    p.hush_stage();
    p.social_key = key;
    p
}

/// 앱처럼 한 틱: 서로 보고, 움직이고, 맞춤 (펑·찌르기)
fn step(pets: &mut [Pet], w: &World) {
    notice_pets(pets);
    for p in pets.iter_mut() {
        p.update(DT, w);
    }
    sync_lifts(pets);
}

/// 다른 펫들이 스스로 딴 데로 가지 않게 오래 쉬게 함
fn keep_still(p: &mut Pet) {
    if matches!(p.state, State::Idle { .. } | State::Move { .. } | State::Turn { .. }) {
        p.state = State::Idle { remaining: 100.0, look: false };
        p.body.vx = 0.0;
    }
}

#[test]
fn rascal_animations_and_lines_have_their_sheet_names() {
    for (a, name) in [(Anim::Sneak, "sneak"), (Anim::Poke, "poke"), (Anim::Toss, "toss"), (Anim::Laugh, "laugh")] {
        assert_eq!(serde_json::to_string(&a).unwrap(), format!("\"{name}\""));
        assert!(crate::manifest::RASCAL_ANIMS.contains(&name) && !a.is_front() && !a.is_back());
    }
    for (s, name) in [(Speech::HeadsUp, "heads_up"), (Speech::Bonk, "bonk"), (Speech::CatchMe, "catch_me"), (Speech::Grr, "grr"), (Speech::Hehe, "hehe"), (Speech::Hey, "hey")] {
        assert_eq!(serde_json::to_string(&s).unwrap(), format!("\"{name}\""));
    }
}

/// 💣 던질 펫은 가로 BOMB_MIN…BOMB_REACH 안 — 너무 멀거나 너무 가까우면 안 던짐 (자기도 날아가지 않게)
#[test]
fn a_bomb_picks_a_pet_in_reach_but_not_one_too_far_or_too_close() {
    let w = world(vec![]);
    let size = rascal_cfg().size;
    for (dx, ok) in [(3.0, true), (rs::BOMB_REACH + 1.0, false), (rs::BOMB_MIN * 0.5, false)] {
        let mut pets = vec![rascal(900.0, &w), buddy(900.0 + dx * size, 2, &w)];
        notice_pets(&mut pets);
        assert_eq!(pets[0].start_bomb(), ok, "dx {dx}");
        if ok {
            assert_eq!(pets[0].speech, Some(Speech::HeadsUp));
            assert!(matches!(pets[0].state, State::Rascal { act: RascalAct::Toss { .. }, .. }));
            assert_eq!(pets[0].facing, 1.0, "그 펫 쪽을 봄");
        }
    }
    // 🐶 손님 펫도 과녁이 됨
    let mut pets = vec![rascal(900.0, &w), buddy(900.0 - 3.0 * size, 2, &w)];
    pets[1].set_guest(Side::Left, 600.0);
    notice_pets(&mut pets);
    assert!(pets[0].start_bomb());
}

/// 💥 폭탄이 포물선으로 날아가 지지직 타다 펑 — 둘레 안의 펫은 위·바깥으로 날아가고 둘레 밖의 펫과 말썽이는 그대로
#[test]
fn the_blast_flings_pets_in_the_radius_and_not_outside() {
    let w = world(vec![]);
    let size = rascal_cfg().size;
    let mut pets = vec![rascal(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w), buddy(600.0 + 3.0 * size + 2.5 * rs::BLAST_RADIUS * size, 3, &w)];
    notice_pets(&mut pets);
    assert!(pets[0].start_bomb());
    let far_x = pets[2].body.x;
    let (mut flew, mut rose, mut boom_seen, mut bomb_seen, mut blast_event) = (false, 0.0f64, false, false, None);
    let mut peak_y = f64::INFINITY;
    for _ in 0..((rs::TOSS_SECS + Bomb::boom_at() + 0.5) / DT) as usize {
        for p in pets[1..].iter_mut() {
            keep_still(p);
        }
        step(&mut pets, &w);
        if let Some(e) = pets[0].play.event.take() {
            blast_event = Some(e);
        }
        let mut fx = Vec::new();
        pets[0].magic_fx(&mut fx);
        if let Some(MagicFx::Bomb { y, fuse, .. }) = fx.iter().find(|f| matches!(f, MagicFx::Bomb { .. })).copied() {
            bomb_seen = true;
            peak_y = peak_y.min(y);
            assert!((0.0..=1.0).contains(&fuse));
        }
        boom_seen |= fx.iter().any(|f| matches!(f, MagicFx::Boom { .. }));
        if matches!(pets[1].state, State::Air { .. }) {
            flew = true;
            rose = rose.max(1040.0 - pets[1].body.y);
        }
    }
    assert!(bomb_seen && boom_seen, "폭탄과 펑이 덮개 창에");
    assert!(peak_y < 1040.0 - 1.0 * size, "포물선으로 높이: {peak_y}");
    assert!(flew && rose > 0.5 * pets[1].cfg.size, "둘레 안의 펫은 휙 날아감: {rose}");
    assert!(pets[1].body.vx >= 0.0 || pets[1].standing.is_some(), "바깥 (말썽이 반대쪽)으로");
    assert!(pets[2].standing.is_some() && (pets[2].body.x - far_x).abs() < 1.0, "둘레 밖은 그대로");
    assert!(pets[0].standing.is_some() && !matches!(pets[0].state, State::Air { .. }), "말썽이는 안 날아감");
    assert!(matches!(blast_event, Some(ObjectPlay::Blast { reach, .. }) if (reach - rs::BLAST_RADIUS * size).abs() < 1e-6), "바닥 물건도 휙: {blast_event:?}");
    assert!(matches!(pets[0].state, State::Rascal { act: RascalAct::Laugh { .. }, .. }), "펑 하면 깔깔: {:?}", pets[0].state);
}

/// 💫 날아간 펫은 내려서면 어질어질 (기절 별) → 💢 말썽이 쪽을 째려보고 (화난 표시) → 다시 평소대로
#[test]
fn blasted_pets_land_dizzy_then_glare_angrily_at_the_rascal() {
    let w = world(vec![]);
    let size = rascal_cfg().size;
    let mut pets = vec![rascal(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    notice_pets(&mut pets);
    assert!(pets[0].start_bomb());
    let (mut dizzy, mut stars, mut glared, mut angry_fx, mut faced) = (false, false, false, false, true);
    for _ in 0..((rs::TOSS_SECS + Bomb::boom_at() + 3.0 + rs::DIZZY_SECS + rs::GLARE_SECS + 1.0) / DT) as usize {
        if pets[1].rascal.grudge.is_none() {
            keep_still(&mut pets[1]);
        }
        step(&mut pets, &w);
        if pets[1].is_fainted() {
            dizzy = true;
            stars |= pets[1].render().thud;
        }
        if let State::Peeved { chase: false, .. } = pets[1].state {
            glared = true;
            assert_eq!(pets[1].render().anim, Anim::Annoyed);
            faced &= (pets[0].body.x - pets[1].body.x).signum() == pets[1].facing;
            let mut fx = Vec::new();
            pets[1].magic_fx(&mut fx);
            angry_fx |= fx.iter().any(|f| matches!(f, MagicFx::Anger { .. }));
        }
    }
    assert!(dizzy && stars, "내려서서 어질어질 💫");
    assert!(glared && angry_fx && faced, "💢 말썽이 쪽을 째려봄");
    assert!(!pets[1].is_peeved() && !pets[1].is_fainted(), "끝나면 평소대로: {:?}", pets[1].state);
}

/// 👊 등 뒤로 살금살금 → "bonk!" → 냅다 "catch me!" — 찔린 펫은 💢 "hey!" 하고 쫓아오다 포기하고 "grr!"
#[test]
fn poke_and_run_makes_the_victim_chase_then_give_up() {
    let w = world(vec![]);
    let size = rascal_cfg().size;
    let mut pets = vec![rascal(800.0, &w), buddy(800.0 + 3.0 * size, 2, &w)];
    pets[1].facing = -1.0; // 말썽이 쪽을 보고 있음 → 등 뒤 (오른쪽)로 돌아감
    notice_pets(&mut pets);
    assert!(pets[0].start_poke(&w));
    let State::Rascal { act: RascalAct::Sneak { x, .. }, .. } = pets[0].state else { panic!("{:?}", pets[0].state) };
    assert!(x > pets[1].body.x, "등 뒤 자리: {x}");
    let (mut sneaked, mut bonked, mut fled, mut hey, mut chased, mut gave_up, mut angry_fx) = (false, false, false, false, 0usize, false, false);
    let victim_start = pets[1].body.x;
    let mut victim_far = 0.0f64;
    for _ in 0..(20.0 / DT) as usize {
        if pets[1].rascal.grudge.is_none() {
            keep_still(&mut pets[1]);
        }
        step(&mut pets, &w);
        let r = pets[0].render().anim;
        sneaked |= r == Anim::Sneak;
        bonked |= pets[0].speech == Some(Speech::Bonk);
        if matches!(pets[0].state, State::Rascal { act: RascalAct::Flee { .. }, .. }) {
            fled = true;
            assert_eq!(r, Anim::Run);
        }
        hey |= pets[1].speech == Some(Speech::Hey);
        if pets[1].is_chasing_rascal() {
            chased += 1;
            assert_eq!(pets[1].render().anim, Anim::Run);
            victim_far = victim_far.max((pets[1].body.x - victim_start).abs());
            let mut fx = Vec::new();
            pets[1].magic_fx(&mut fx);
            angry_fx |= fx.iter().any(|f| matches!(f, MagicFx::Anger { .. }));
        }
        gave_up |= chased > 0 && matches!(pets[1].state, State::Peeved { chase: false, .. }) && pets[1].speech == Some(Speech::Grr);
    }
    assert!(sneaked && bonked && fled && hey, "살금살금 {sneaked} 콕 {bonked} 도망 {fled} hey {hey}");
    assert!(chased as f64 * DT >= rs::CHASE_SECS.0 - 0.1, "쫓음: {}", chased as f64 * DT);
    assert!(victim_far > size, "정말 쫓아감: {victim_far}");
    assert!(angry_fx && gave_up, "💢 화난 표시 · 포기하고 grr");
    assert!(!pets[1].is_peeved() && !matches!(pets[0].state, State::Rascal { .. }), "둘 다 평소대로");
}

/// 💣👊 쉬는 때: 던진 뒤엔 BOMB_CALM_SECS 동안 다시 안 던지고, 찌른 뒤엔 POKE_CALM_SECS 동안 다시 안 찌름. 한가할 때 저절로 하기도 함
#[test]
fn bombs_and_pokes_wait_out_their_cooldowns_and_happen_on_their_own() {
    let w = world(vec![]);
    let size = rascal_cfg().size;
    let mut pets = vec![rascal(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    notice_pets(&mut pets);
    assert!(pets[0].start_bomb());
    let clock = pets[0].clock;
    assert!(pets[0].rascal.bomb_ready_at >= clock + rs::BOMB_CALM_SECS.0);
    pets[0].state = State::Idle { remaining: 100.0, look: false };
    pets[0].rascal.bomb = None;
    assert!(!pets[0].start_bomb(), "쉬는 때엔 다시 안 던짐");
    assert!(pets[0].start_poke(&w));
    assert!(pets[0].rascal.poke_ready_at >= clock + rs::POKE_CALM_SECS.0);
    pets[0].state = State::Idle { remaining: 100.0, look: false };
    assert!(!pets[0].start_poke(&w), "쉬는 때엔 다시 안 찌름");

    // 저절로: 몇 분 두면 장난을 침
    let mut pets = vec![rascal(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    pets[0].rascal.ready_at = 0.0;
    let mut pranked = false;
    for _ in 0..(240.0 / DT) as usize {
        keep_still(&mut pets[1]);
        step(&mut pets, &w);
        pranked |= matches!(pets[0].state, State::Rascal { act: RascalAct::Toss { .. } | RascalAct::Sneak { .. }, .. });
    }
    assert!(pranked, "한가하면 장난을 침");
    // 혼자면 폭탄·찌르기는 안 함 (새총 같은 혼자 장난은 brain_rascal_pranks_tests.rs)
    let mut alone = vec![rascal(600.0, &w)];
    alone[0].rascal.ready_at = 0.0;
    for _ in 0..(120.0 / DT) as usize {
        step(&mut alone, &w);
        assert!(!matches!(alone[0].state, State::Rascal { act: RascalAct::Toss { .. } | RascalAct::Sneak { .. }, .. }));
    }
}

/// 평범한 펫은 말썽이 장난을 치지 않음 (prankster 아님)
#[test]
fn ordinary_pets_do_not_prank() {
    let w = world(vec![]);
    let mut pets = vec![buddy(600.0, 1, &w), buddy(900.0, 2, &w)];
    pets[0].rascal.bomb_ready_at = 0.0;
    notice_pets(&mut pets);
    assert!(!pets[0].start_bomb() && !pets[0].start_poke(&w) && !pets[0].is_rascal());
}

/// 번들 말썽이 (진짜 pet.json, 청소년): prankster가 켜지고 곁의 펫에게 폭탄을 던짐 — 그림 이름이 다 맞음
#[test]
fn the_bundled_rascal_is_a_prankster() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/pets/rascal/pet.json");
    let m = crate::manifest::parse_manifest(&std::fs::read_to_string(path).unwrap()).unwrap();
    let c = PetConfig::from_manifest(&m, 1.0, m.size_mult(crate::care::Stage::Teenager), "teenager");
    assert!(c.prankster && c.can_climb && c.juggler && !c.rides_broom);
    let w = world(vec![]);
    let mut p = resting(c, 600.0, 3, &w);
    p.social_key = 1;
    p.rascal.bomb_ready_at = 0.0;
    let mut pets = vec![p, buddy(600.0 + 3.0 * pets_size(), 2, &w)];
    notice_pets(&mut pets);
    assert!(pets[0].start_bomb());
}

/// 번들 말썽이 청소년 몸 크기 (물리 px)
fn pets_size() -> f64 {
    0.85 * 128.0
}
