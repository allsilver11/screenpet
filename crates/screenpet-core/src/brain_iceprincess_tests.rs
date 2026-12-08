//! ❄️ 얼음공주 (brain_iceprincess.rs): 얼음 지팡이를 휘둘러 곁의 펫 둘레에 눈꽃 회오리 (가끔 🧊 얼음 상자에 잠깐 꽁꽁 → "brr!") ·
//! 곁에 아무도 없으면 자기 둘레에 반짝 눈꽃 · ⛄ 눈사람 머리 위 눈구름 · 🦶 발 쾅에 곁의 펫 모두 꽁꽁 · 쉬는 때 (쿨다운) · 평범한 펫은 안 함

use super::hoist_moves::{notice_pets, sync_lifts};
use super::ice_moves as ice;
use super::swing_tests::resting;
use super::tests::world;
use super::*;
use crate::magic::MagicFx;
use crate::test_util::{pet_cfg, DT};

/// 얼음공주 설정 (그림 없이 — 테스트용 평범한 몸 + frost_wand)
fn ice_cfg() -> PetConfig {
    PetConfig { frost_wand: true, walk_speed: 90.0, size: 110.0, half_w: 30.0, ..pet_cfg() }
}

/// 바닥(x)에 쉬는 얼음공주 (social_key 1) — 주문은 테스트가 시작, 🦶 쾅은 테스트가 켤 때만
fn princess(x: f64, w: &World) -> Pet {
    let mut p = resting(ice_cfg(), x, 3, w);
    p.hush_stage();
    p.ice.ready_at = f64::INFINITY;
    p.ice.stomp_chance = 0.0;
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

/// 앱처럼 한 틱: 서로 보고, 움직이고, 맞춤 (꽁꽁)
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

/// 이 펫이 내놓는 덮개 창 효과
fn fx_of(p: &Pet) -> Vec<MagicFx> {
    let mut fx = Vec::new();
    p.magic_fx(&mut fx);
    fx
}

#[test]
fn the_frost_line_has_its_speech_name() {
    assert_eq!(serde_json::to_string(&Speech::Frosty).unwrap(), "\"frosty\"");
    assert_eq!(serde_json::to_string(&Speech::Brr).unwrap(), "\"brr\"");
}

/// ❄️ 곁의 펫 쪽을 보고 지팡이를 휘두름 (cast) — 너무 먼 펫은 과녁이 아니고 자기 둘레에 반짝
#[test]
fn the_wand_points_at_a_pet_in_reach_or_sparkles_around_herself() {
    let w = world(vec![]);
    let size = ice_cfg().size;
    let mut pets = vec![princess(900.0, &w), buddy(900.0 - 3.0 * size, 2, &w)];
    notice_pets(&mut pets);
    assert!(pets[0].start_frost());
    assert!(matches!(pets[0].state, State::Frost { key: Some(2), .. }), "{:?}", pets[0].state);
    assert_eq!(pets[0].facing, -1.0, "그 펫 쪽을 봄");
    assert_eq!(pets[0].render().anim, Anim::Cast);
    assert_eq!(pets[0].speech, Some(Speech::Frosty));

    let mut pets = vec![princess(900.0, &w), buddy(900.0 + (ice::REACH + 2.0) * size, 2, &w)];
    notice_pets(&mut pets);
    assert!(pets[0].start_frost());
    assert!(matches!(pets[0].state, State::Frost { key: None, freeze: false, .. }), "멀면 혼자 반짝: {:?}", pets[0].state);
}

/// 🌨️ 휘두르면 그 펫 둘레에 눈꽃 회오리 · 🧊 꽁꽁 몫이면 그 펫이 얼음 상자에 갇혀 가만히 → 녹으면 "brr!" 하고 평소대로
#[test]
fn the_flurry_lands_on_the_pet_and_sometimes_freezes_it_in_a_cube_for_a_moment() {
    let w = world(vec![]);
    let size = ice_cfg().size;
    let mut pets = vec![princess(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    pets[0].ice.freeze_chance = 1.0;
    notice_pets(&mut pets);
    assert!(pets[0].start_frost());
    let x0 = pets[1].body.x;
    let (mut flurry_near, mut frozen, mut cube, mut brr, mut still) = (false, 0usize, false, false, true);
    for _ in 0..((ice::CAST_SECS + ice::FREEZE_SECS.1 + 2.0) / DT) as usize {
        if !pets[1].is_frozen() {
            keep_still(&mut pets[1]);
        }
        step(&mut pets, &w);
        flurry_near |= fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::Flurry { x, .. } if (x - x0).abs() < 0.5 * size));
        if pets[1].is_frozen() {
            frozen += 1;
            cube |= fx_of(&pets[1]).iter().any(|f| matches!(f, MagicFx::IceCube { x, size: s, .. } if (x - x0).abs() < 1.0 && *s > 0.5 * size));
            still &= (pets[1].body.x - x0).abs() < 1.0;
        }
        brr |= pets[1].speech == Some(Speech::Brr);
    }
    assert!(flurry_near, "그 펫 둘레에 눈꽃 회오리");
    assert!(frozen as f64 * DT >= ice::FREEZE_SECS.0 - 0.1, "잠깐 꽁꽁: {}", frozen as f64 * DT);
    assert!(cube && still, "얼음 상자 · 꼼짝 안 함");
    assert!(brr && !pets[1].is_frozen(), "녹으면 brr! 하고 평소대로: {:?}", pets[1].state);
    assert!(!matches!(pets[0].state, State::Frost { .. }), "공주도 평소대로");
    assert!(fx_of(&pets[0]).is_empty(), "눈꽃도 사라짐");
}

/// 꽁꽁 몫이 아니면 눈꽃만 (얼지 않음)
#[test]
fn without_the_freeze_roll_it_is_just_snowflakes() {
    let w = world(vec![]);
    let size = ice_cfg().size;
    let mut pets = vec![princess(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    pets[0].ice.freeze_chance = 0.0;
    notice_pets(&mut pets);
    assert!(pets[0].start_frost());
    let mut flurry = false;
    for _ in 0..((ice::CAST_SECS + 1.0) / DT) as usize {
        keep_still(&mut pets[1]);
        step(&mut pets, &w);
        flurry |= fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::Flurry { .. }));
        assert!(!pets[1].is_frozen());
    }
    assert!(flurry);
}

/// 쉬는 때: 한 번 휘두르면 CALM_SECS 동안 다시 안 함 · 한가하면 저절로 (곁에 펫이 있든 없든)
#[test]
fn the_wand_waits_out_its_cooldown_and_happens_on_its_own() {
    let w = world(vec![]);
    let size = ice_cfg().size;
    let mut pets = vec![princess(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    pets[0].ice.ready_at = 0.0;
    let mut cast = false;
    for _ in 0..(240.0 / DT) as usize {
        keep_still(&mut pets[1]);
        step(&mut pets, &w);
        if matches!(pets[0].state, State::Frost { .. }) {
            cast = true;
            assert!(pets[0].ice.ready_at >= pets[0].clock + ice::CALM_SECS.0 - 2.0);
        }
    }
    assert!(cast, "한가하면 지팡이를 휘두름");
    let mut alone = vec![princess(600.0, &w)];
    alone[0].ice.ready_at = 0.0;
    let mut solo = false;
    for _ in 0..(240.0 / DT) as usize {
        step(&mut alone, &w);
        solo |= matches!(alone[0].state, State::Frost { key: None, .. });
    }
    assert!(solo, "혼자여도 자기 둘레에 반짝");
}

/// 바닥(x)에 쉬는 눈사람 (social_key key — 머리 위 눈구름을 부를 수 있음, 아직 안 뜸)
fn snowman(x: f64, key: u64, w: &World) -> Pet {
    let mut p = resting(PetConfig { snow_cloud: true, looks_up: true, ..pet_cfg() }, x, 7 + key, w);
    p.hush_stage();
    p.social_key = key;
    p
}

/// ⛄☁️ 눈사람을 만나면: 더 가까운 다른 펫보다 눈사람 쪽을 보고 지팡이를 휙 → 눈사람 머리 위에 눈구름이 떠 눈이 내리고 눈사람은 올려다봄.
/// 눈사람은 얼지 않음 (꽁꽁 몫이 다 차도), 눈꽃 회오리 대신 눈구름
#[test]
fn near_a_snowman_she_makes_snow_fall_on_its_head() {
    let w = world(vec![]);
    let size = ice_cfg().size;
    let mut pets = vec![princess(600.0, &w), buddy(600.0 + 1.0 * size, 2, &w), snowman(600.0 - 3.0 * size, 3, &w)];
    pets[0].ice.freeze_chance = 1.0;
    notice_pets(&mut pets);
    assert!(pets[0].start_frost());
    assert!(matches!(pets[0].state, State::Frost { key: Some(3), freeze: false, .. }), "눈사람 쪽, 얼리지 않음: {:?}", pets[0].state);
    assert_eq!(pets[0].facing, -1.0, "눈사람 쪽을 봄");
    let (mut cloud, mut looked_up, mut flurry_on_snowman) = (false, false, false);
    for _ in 0..((ice::CAST_SECS + 1.0) / DT) as usize {
        keep_still(&mut pets[1]);
        step(&mut pets, &w);
        cloud |= pets[2].render().cloud;
        looked_up |= matches!(pets[2].state, State::Idle { look: true, .. });
        flurry_on_snowman |= fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::Flurry { x, .. } if (x - pets[2].body.x).abs() < 0.5 * size));
        assert!(!pets[2].is_frozen() && !pets[1].is_frozen());
    }
    assert!(cloud, "눈사람 머리 위에 눈구름");
    assert!(looked_up, "눈사람이 눈구름을 올려다봄");
    assert!(!flurry_on_snowman, "눈꽃 회오리 대신 눈구름");
    // 구름은 한동안 떠 있음 (눈사람 눈구름과 같은 길이)
    for _ in 0..((crate::brain::cloud_moves::CLOUD_SECS.0 - ice::CAST_SECS - 2.0) / DT) as usize {
        keep_still(&mut pets[1]);
        step(&mut pets, &w);
    }
    assert!(pets[2].render().cloud, "구름이 금방 사라지지 않음");
}

/// 눈구름이 이미 떠 있는 눈사람은 또 고르지 않음 — 다른 펫에게 눈꽃
#[test]
fn a_snowman_already_under_its_cloud_is_left_alone() {
    let w = world(vec![]);
    let size = ice_cfg().size;
    let mut pets = vec![princess(600.0, &w), buddy(600.0 + 1.0 * size, 2, &w), snowman(600.0 - 3.0 * size, 3, &w)];
    assert!(pets[2].call_snow_cloud(), "눈사람은 구름을 부를 수 있음");
    assert!(!pets[2].call_snow_cloud(), "이미 떠 있으면 또 부르지 않음");
    notice_pets(&mut pets);
    assert!(pets[0].start_frost());
    assert!(matches!(pets[0].state, State::Frost { key: Some(2), .. }), "{:?}", pets[0].state);
    // 평범한 펫은 눈구름이 없음
    assert!(!pets[1].call_snow_cloud() && !pets[1].render().cloud);
}

/// 눈사람이 곁에 있으면 지팡이를 훨씬 자주 떠올림 (만나면 곧 눈을 내려 줌)
#[test]
fn she_is_quicker_to_wave_when_a_snowman_is_near() {
    let w = world(vec![]);
    let size = ice_cfg().size;
    let first_wave = |with_snowman: bool, seed: u64| {
        let other = if with_snowman { snowman(600.0 + 2.0 * size, 2, &w) } else { buddy(600.0 + 2.0 * size, 2, &w) };
        let mut pets = vec![princess(600.0, &w), other];
        pets[0].ice = ice::IceMood::new(seed);
        pets[0].ice.ready_at = 0.0;
        for i in 0..(30.0 / DT) as usize {
            keep_still(&mut pets[1]);
            step(&mut pets, &w);
            if matches!(pets[0].state, State::Frost { .. }) {
                return i as f64 * DT;
            }
        }
        30.0
    };
    let mean = |snow: bool| (0..24).map(|s| first_wave(snow, s)).sum::<f64>() / 24.0;
    let (snowy, plain) = (mean(true), mean(false));
    assert!(snowy * 2.5 < plain, "눈사람 곁 {snowy:.1}s vs 보통 {plain:.1}s");
}

/// 🦶 발을 쾅 구르면 ("Freeze!"): 폴짝 뛰었다 (hop) 쾅 내려서며 (land) 발밑에서 얼음 충격파가 퍼지고 (MagicFx::IceQuake),
/// STOMP_REACH 안의 펫이 모두 얼음 상자에 꽁꽁 — 멀리 있는 펫은 그대로
#[test]
fn a_stomp_freezes_every_pet_around_her() {
    let w = world(vec![]);
    let size = ice_cfg().size;
    let x0 = 900.0;
    let mut pets = vec![princess(x0, &w), buddy(x0 - 2.0 * size, 2, &w), buddy(x0 + 1.5 * size, 3, &w), buddy(x0 + (ice::STOMP_REACH + 2.5) * size, 4, &w)];
    pets[0].ice.stomp_chance = 1.0;
    notice_pets(&mut pets);
    assert!(pets[0].start_frost());
    assert!(matches!(pets[0].state, State::Stomp { .. }), "{:?}", pets[0].state);
    assert_eq!(pets[0].speech, Some(Speech::Freeze));
    assert_eq!(pets[0].render().anim, Anim::Hop, "먼저 폴짝");
    let (mut landed, mut quake, mut frozen) = (false, false, [false; 5]);
    for _ in 0..((ice::STOMP_SECS + 1.0) / DT) as usize {
        for p in pets[1..].iter_mut() {
            if !p.is_frozen() {
                keep_still(p);
            }
        }
        step(&mut pets, &w);
        landed |= matches!(pets[0].state, State::Stomp { .. }) && pets[0].render().anim == Anim::Land;
        quake |= fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::IceQuake { x, size: s, .. } if (x - x0).abs() < 1.0 && *s >= 2.0 * ice::STOMP_REACH * size - 1.0));
        for (i, p) in pets.iter().enumerate() {
            frozen[i] |= p.is_frozen();
        }
    }
    assert!(landed, "쾅 내려섬");
    assert!(quake, "발밑에서 얼음 충격파");
    assert!(frozen[1] && frozen[2], "곁의 펫은 모두 꽁꽁");
    assert!(!frozen[3] && !frozen[0], "먼 펫·공주 자신은 그대로");
    assert!(!matches!(pets[0].state, State::Stomp { .. }), "공주도 평소대로: {:?}", pets[0].state);
}

/// 혼자면 발을 구르지 않음 (얼릴 펫이 없음) · 눈구름을 기다리는 눈사람이 곁이면 쾅보다 눈 내리기가 먼저
#[test]
fn no_stomp_when_alone_and_snow_first_for_a_snowman() {
    let w = world(vec![]);
    let size = ice_cfg().size;
    let mut alone = vec![princess(900.0, &w)];
    alone[0].ice.stomp_chance = 1.0;
    notice_pets(&mut alone);
    assert!(alone[0].start_frost());
    assert!(matches!(alone[0].state, State::Frost { key: None, .. }), "{:?}", alone[0].state);
    let mut pets = vec![princess(900.0, &w), snowman(900.0 + 2.0 * size, 3, &w)];
    pets[0].ice.stomp_chance = 1.0;
    notice_pets(&mut pets);
    assert!(pets[0].start_frost());
    assert!(matches!(pets[0].state, State::Frost { key: Some(3), .. }), "{:?}", pets[0].state);
}

/// 쾅 구르기는 가끔 (STOMP_SHARE 몫) — 지팡이가 더 흔함
#[test]
fn the_stomp_is_the_rarer_trick_and_has_its_speech_name() {
    assert_eq!(serde_json::to_string(&Speech::Freeze).unwrap(), "\"freeze\"");
    assert!(ice::STOMP_SHARE > 0.1 && ice::STOMP_SHARE < 0.5);
    let w = world(vec![]);
    let size = ice_cfg().size;
    let stomps = (0..200)
        .filter(|&seed| {
            let mut pets = vec![princess(900.0, &w), buddy(900.0 + 2.0 * size, 2, &w)];
            pets[0].ice = ice::IceMood::new(seed);
            notice_pets(&mut pets);
            pets[0].start_frost();
            matches!(pets[0].state, State::Stomp { .. })
        })
        .count() as f64
        / 200.0;
    assert!((ice::STOMP_SHARE - 0.1..=ice::STOMP_SHARE + 0.1).contains(&stomps), "{stomps}");
}

/// 평범한 펫은 지팡이가 없음
#[test]
fn ordinary_pets_do_not_frost() {
    let w = world(vec![]);
    let mut pets = vec![buddy(600.0, 1, &w), buddy(900.0, 2, &w)];
    notice_pets(&mut pets);
    assert!(!pets[0].start_frost() && !pets[0].is_ice_princess());
}

/// 번들 얼음공주 (진짜 pet.json, 청소년): frost_wand가 켜지고 지팡이 끝 (grip.cast)이 있음, 주문·빗자루는 없음
#[test]
fn the_bundled_ice_princess_has_a_frost_wand() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/pets/iceprincess/pet.json");
    let m = crate::manifest::parse_manifest(&std::fs::read_to_string(path).unwrap()).unwrap();
    let c = PetConfig::from_manifest(&m, 1.0, m.size_mult(crate::care::Stage::Teenager), "teenager");
    assert!(c.frost_wand && c.can_climb && !c.rides_broom && c.spells.is_empty() && c.grip.cast.n == 3);
}
