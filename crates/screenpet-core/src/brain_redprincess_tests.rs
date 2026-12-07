//! 🌹 빨간머리공주 (brain_redprincess.rs): 같은 바닥의 펫에게 다다다 달려가 꼭 안아 줌 (🤗 hug — 안긴 펫은 하트 품기, 둘 위로 💕 하트 퐁) ·
//! 다른 바닥·너무 먼 펫은 안 감 · 쉬는 때 (쿨다운) · 평범한 펫은 안 함

use super::hoist_moves::{notice_pets, sync_lifts};
use super::redprincess_moves as hug;
use super::swing_tests::resting;
use super::tests::world;
use super::*;
use crate::magic::MagicFx;
use crate::test_util::{pet_cfg, DT};

/// 빨간머리공주 설정 (그림 없이 — 테스트용 평범한 몸 + hugger)
fn red_cfg() -> PetConfig {
    PetConfig { hugger: true, walk_speed: 90.0, size: 110.0, half_w: 30.0, ..pet_cfg() }
}

/// 바닥(x)에 쉬는 빨간머리공주 (social_key 1) — 안기는 테스트가 시작
fn princess(x: f64, w: &World) -> Pet {
    let mut p = resting(red_cfg(), x, 3, w);
    p.hush_stage();
    p.cuddle.ready_at = f64::INFINITY;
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

/// 앱처럼 한 틱: 서로 보고, 움직이고, 맞춤 (안김)
fn step(pets: &mut [Pet], w: &World) {
    notice_pets(pets);
    for p in pets.iter_mut() {
        p.update(DT, w);
    }
    sync_lifts(pets);
}

/// 다른 펫이 스스로 딴 데로 가지 않게 오래 쉬게 함
fn keep_still(p: &mut Pet) {
    if matches!(p.state, State::Idle { .. } | State::Move { .. } | State::Turn { .. }) {
        p.state = State::Idle { remaining: 100.0, look: false };
        p.body.vx = 0.0;
    }
}

#[test]
fn the_hug_line_has_its_speech_name() {
    assert_eq!(serde_json::to_string(&Speech::HugTime).unwrap(), "\"hug_time\"");
    assert_eq!(serde_json::to_string(&Anim::Hug).unwrap(), "\"hug\"");
}

/// 🏃🤗 다다다 달려가 꼭 안음: 공주는 hug, 안긴 펫은 공주 쪽을 보고 하트 품기 (heart), 둘 위로 💕 하트 — 끝나면 둘 다 평소대로
#[test]
fn she_runs_over_and_hugs_a_pet_with_hearts_popping() {
    let w = world(vec![]);
    let size = red_cfg().size;
    let mut pets = vec![princess(600.0, &w), buddy(600.0 + 4.0 * size, 2, &w)];
    notice_pets(&mut pets);
    assert!(pets[0].start_hug(&w));
    assert_eq!(pets[0].speech, Some(Speech::HugTime));
    let (mut ran, mut hugged, mut held, mut hearts, mut faced) = (false, false, 0usize, false, true);
    for _ in 0..((hug::RUN_SECS + hug::HUG_SECS + 2.0) / DT) as usize {
        if !pets[1].is_hugged() {
            keep_still(&mut pets[1]);
        }
        step(&mut pets, &w);
        ran |= pets[0].render().anim == Anim::Run;
        if pets[0].render().anim == Anim::Hug {
            hugged = true;
            assert!((pets[1].body.x - pets[0].body.x).abs() < 0.9 * size, "바짝 붙어 안음");
            assert_eq!(pets[0].facing, (pets[1].body.x - pets[0].body.x).signum());
        }
        if pets[1].is_hugged() {
            held += 1;
            assert_eq!(pets[1].render().anim, Anim::Heart);
            faced &= pets[1].facing == (pets[0].body.x - pets[1].body.x).signum();
        }
        let mut fx = Vec::new();
        pets[0].magic_fx(&mut fx);
        hearts |= fx.iter().any(|f| matches!(f, MagicFx::Hearts { .. }));
    }
    assert!(ran && hugged, "달려가 {ran} 안음 {hugged}");
    assert!(held as f64 * DT >= hug::HUG_SECS - 0.2 && faced, "안긴 펫은 공주 쪽을 보고 하트 품기");
    assert!(hearts, "💕 하트 퐁");
    assert!(!pets[1].is_hugged() && !matches!(pets[0].state, State::Cuddle { .. }), "둘 다 평소대로: {:?} {:?}", pets[0].state, pets[1].state);
}

/// 너무 먼 펫 · 혼자면 안 감
#[test]
fn no_hug_without_a_pet_in_reach() {
    let w = world(vec![]);
    let size = red_cfg().size;
    let mut pets = vec![princess(300.0, &w), buddy(300.0 + (hug::REACH + 2.0) * size, 2, &w)];
    notice_pets(&mut pets);
    assert!(!pets[0].start_hug(&w));
    let mut alone = vec![princess(600.0, &w)];
    notice_pets(&mut alone);
    assert!(!alone[0].start_hug(&w));
}

/// 쉬는 때: 한 번 안으면 CALM_SECS 동안 다시 안 함 · 한가하면 저절로
#[test]
fn hugs_wait_out_their_cooldown_and_happen_on_their_own() {
    let w = world(vec![]);
    let size = red_cfg().size;
    let mut pets = vec![princess(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    notice_pets(&mut pets);
    assert!(pets[0].start_hug(&w));
    assert!(pets[0].cuddle.ready_at >= pets[0].clock + hug::CALM_SECS.0);
    pets[0].state = State::Idle { remaining: 100.0, look: false };
    let mut pets = vec![princess(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    pets[0].cuddle.ready_at = 0.0;
    let mut hugged = false;
    for _ in 0..(240.0 / DT) as usize {
        keep_still(&mut pets[1]);
        step(&mut pets, &w);
        hugged |= pets[1].is_hugged();
    }
    assert!(hugged, "한가하면 달려가 안아 줌");
}

/// 평범한 펫은 달려가 안지 않음
#[test]
fn ordinary_pets_do_not_hug() {
    let w = world(vec![]);
    let mut pets = vec![buddy(600.0, 1, &w), buddy(800.0, 2, &w)];
    notice_pets(&mut pets);
    assert!(!pets[0].start_hug(&w) && !pets[0].is_hugger());
}

/// 번들 빨간머리공주 (진짜 pet.json, 청소년): hugger가 켜지고 가끔 폴짝 (깡총 몫), 지팡이·들기는 없음
#[test]
fn the_bundled_red_princess_hugs_and_skips() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/pets/redprincess/pet.json");
    let m = crate::manifest::parse_manifest(&std::fs::read_to_string(path).unwrap()).unwrap();
    let c = PetConfig::from_manifest(&m, 1.0, m.size_mult(crate::care::Stage::Teenager), "teenager");
    assert!(c.hugger && c.hop_share > 0.3 && !c.hops && c.can_climb && !c.frost_wand && !c.juggler && c.spells.is_empty() && !c.gamekeeper);
}
