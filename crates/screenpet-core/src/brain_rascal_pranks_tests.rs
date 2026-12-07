//! 😜 말썽이 장난 더 (brain_rascal_pranks.rs): 💣 더 잦은 폭탄 · 💥 새총 화면 금 (상한·빗자루·문지르기) · 🦶 발 걸기 ·
//! 🥅 그물 (밑의 펫만 갇히고 시간이 지나거나 집어 올리면 풀림) · 🔤 창 옆면을 차서 글자 와르르 (창이 있어야 함) · 혼자서도 장난

use super::hoist_moves::{notice_pets, sync_lifts};
use super::rascal_moves::{self as rs, RascalAct};
use super::rascal_pranks as rp;
use super::snare_moves::StuckKind;
use super::swing_tests::resting;
use super::tests::{place, win, world};
use super::*;
use crate::broom::Broom;
use crate::magic::MagicFx;
use crate::test_util::{pet_cfg, DT};

/// 말썽이 설정 (그림 없이 — 테스트용 평범한 몸 + prankster)
fn rascal_cfg() -> PetConfig {
    PetConfig { prankster: true, walk_speed: 90.0, size: 110.0, half_w: 30.0, ..pet_cfg() }
}

/// 바닥(x)에 쉬는 말썽이 (social_key 1) — 장난은 모두 꺼 두고 테스트가 하나씩 켬
fn rascal(x: f64, w: &World) -> Pet {
    let mut p = resting(rascal_cfg(), x, 3, w);
    p.hush_stage();
    p.social_key = 1;
    p.rascal.ready_at = f64::INFINITY;
    for r in [&mut p.rascal.bomb_ready_at, &mut p.rascal.poke_ready_at, &mut p.rascal.sling_ready_at, &mut p.rascal.trip_ready_at, &mut p.rascal.net_ready_at, &mut p.rascal.jumble_ready_at] {
        *r = f64::INFINITY;
    }
    p
}

/// 바닥(x)에 쉬는 평범한 펫 (social_key key)
fn buddy(x: f64, key: u64, w: &World) -> Pet {
    let mut p = resting(pet_cfg(), x, 7 + key, w);
    p.hush_stage();
    p.social_key = key;
    p
}

/// 앱처럼 한 틱: 서로 보고, 움직이고, 맞춤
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

/// 덮개 창 효과들
fn fx_of(p: &Pet) -> Vec<MagicFx> {
    let mut fx = Vec::new();
    p.magic_fx(&mut fx);
    fx
}

#[test]
fn new_rascal_frames_and_lines_have_their_sheet_names() {
    for (a, name) in [(Anim::Trip, "trip"), (Anim::Sling, "sling")] {
        assert_eq!(serde_json::to_string(&a).unwrap(), format!("\"{name}\""));
        assert!(crate::manifest::RASCAL_ANIMS.contains(&name));
    }
    assert!(Anim::Sling.is_front() && !Anim::Trip.is_front(), "새총은 화면 쪽 (앞모습)");
    assert_eq!(serde_json::to_string(&Speech::Kick).unwrap(), "\"kick\"");
}

/// 💣 더 자주: 폭탄 쉬는 때 40…90초 (첫 폭탄 ~20초), 장난 사이 8…20초, 한 펫에게도 더 멀리 (8배까지)
#[test]
fn bombs_come_much_more_often_and_reach_farther() {
    assert!(rs::BOMB_CALM_SECS.0 >= 30.0 && rs::BOMB_CALM_SECS.1 <= 100.0, "{:?}", rs::BOMB_CALM_SECS);
    assert!(rs::FIRST_BOMB_SECS <= 25.0 && rs::CALM_SECS.0 <= 10.0 && rs::CALM_SECS.1 <= 20.0);
    let w = world(vec![]);
    let size = rascal_cfg().size;
    let mut pets = vec![rascal(300.0, &w), buddy(300.0 + 7.5 * size, 2, &w)];
    pets[0].rascal.bomb_ready_at = 0.0;
    notice_pets(&mut pets);
    assert!(pets[0].start_bomb(), "7.5배 떨어진 펫에게도 던짐");
    // 다른 펫이 곁에 있으면 몇 분 안에 장난을 여러 번
    let mut pets = vec![rascal(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    pets[0].rascal = rs::RascalMood::new(5);
    pets[0].clock = 0.0;
    let mut pranks = 0;
    let mut was = false;
    for _ in 0..(180.0 / DT) as usize {
        if pets[1].rascal.grudge.is_none() && !pets[1].is_stuck() {
            keep_still(&mut pets[1]);
        }
        step(&mut pets, &w);
        let now = matches!(pets[0].state, State::Rascal { .. });
        pranks += usize::from(now && !was);
        was = now;
    }
    assert!(pranks >= 5, "3분에 장난 {pranks}번");
}

/// 💥 새총: 혼자서도 화면 쪽으로 돌멩이를 쏨 — 돌멩이가 날아와 곁에 금이 쩍 ("oops!"), 6초쯤 보이다 7초에 다 사라짐
#[test]
fn the_slingshot_cracks_the_screen_near_him_then_it_fades() {
    let w = world(vec![]);
    let mut pets = vec![rascal(900.0, &w)];
    pets[0].rascal.sling_ready_at = 0.0;
    assert!(pets[0].start_sling(&w));
    let (mut pebble, mut sling_anim, mut oops) = (false, false, false);
    for _ in 0..(3.0 / DT) as usize {
        step(&mut pets, &w);
        sling_anim |= pets[0].render().anim == Anim::Sling;
        oops |= pets[0].speech == Some(Speech::Oops);
        pebble |= fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::Pebble { .. }));
    }
    assert!(sling_anim && pebble && oops, "새총 {sling_anim} 돌멩이 {pebble} oops {oops}");
    let size = pets[0].cfg.size;
    let cracks: Vec<MagicFx> = fx_of(&pets[0]).into_iter().filter(|f| matches!(f, MagicFx::Crack { .. })).collect();
    assert_eq!(cracks.len(), 1);
    let MagicFx::Crack { x, y, alpha, .. } = cracks[0] else { unreachable!() };
    assert!((x - 900.0).abs() < 2.0 * size && y < 1040.0 - 0.8 * size && y > 0.0, "곁 화면에: {x}, {y}");
    assert!(alpha > 0.9);
    // 지금 금은 생긴 지 3 − 0.85초쯤: 6초쯤까지 또렷, 7초에 다 사라짐
    for _ in 0..(2.5 / DT) as usize {
        step(&mut pets, &w);
    }
    assert!(fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::Crack { alpha, .. } if *alpha > 0.9)), "6초쯤까지 또렷");
    for _ in 0..(2.6 / DT) as usize {
        step(&mut pets, &w);
    }
    assert!(pets[0].rascal_cracks().is_empty(), "7초에 다 사라짐");
}

/// 💥 금은 화면에 MAX_CRACKS개까지 — 꽉 차면 새총을 안 쏨
#[test]
fn at_most_a_few_cracks_per_screen() {
    let w = world(vec![]);
    let mut p = rascal(900.0, &w);
    for _ in 0..(rp::MAX_CRACKS + 2) {
        p.rascal.sling_ready_at = 0.0;
        p.state = State::Idle { remaining: 100.0, look: false };
        let started = p.start_sling(&w);
        assert_eq!(started, p.rascal_cracks().len() < rp::MAX_CRACKS);
        // 금이 사라지기 (7초) 전에 다음 새총
        for _ in 0..(1.0 / DT) as usize {
            p.update(DT, &w);
        }
        assert!(p.rascal_cracks().len() <= rp::MAX_CRACKS);
    }
    assert_eq!(p.rascal_cracks().len(), rp::MAX_CRACKS);
}

/// 🧹 빗자루로 쓸거나 🖐️ 들고 문지르면 그 금만 일찍 닦임 · 💣 펑도 가끔 금을 남김
#[test]
fn the_broom_or_rubbing_wipes_a_crack_and_a_boom_can_leave_one() {
    let w = world(vec![]);
    let mut p = rascal(900.0, &w);
    p.add_crack((300.0, 400.0));
    p.add_crack((1500.0, 400.0));
    let mut far = Broom::new((900.0, 900.0));
    far.tick(DT, (960.0, 900.0), false, false, false);
    assert!(!p.sweep_cracks(&far, 1.0));
    let mut b = Broom::new((260.0, 400.0));
    b.tick(DT, (330.0, 400.0), false, false, false);
    assert!(p.sweep_cracks(&b, 1.0));
    assert_eq!(p.rascal_cracks().len(), 1);
    assert!(!p.wipe_cracks_line((1000.0, 900.0), (1100.0, 900.0), 30.0));
    assert!(p.wipe_cracks_line((1400.0, 380.0), (1600.0, 420.0), 30.0), "문질러 닦음");
    assert!(p.rascal_cracks().is_empty());

    // 💣 펑 → 금 (BOOM_CRACK_CHANCE를 1로)
    let size = rascal_cfg().size;
    let mut pets = vec![rascal(600.0, &w), buddy(600.0 + 3.0 * size, 2, &w)];
    pets[0].rascal.bomb_ready_at = 0.0;
    pets[0].rascal.crack_chance = 1.0;
    notice_pets(&mut pets);
    assert!(pets[0].start_bomb());
    for _ in 0..((rs::TOSS_SECS + rs::Bomb::boom_at() + 0.5) / DT) as usize {
        step(&mut pets, &w);
    }
    assert_eq!(pets[0].rascal_cracks().len(), 1, "펑 자리에 금");
}

/// 🦶 걸어오는 펫이 곁을 지나면 발을 쓱 — 꽈당 "oof!" → 일어나 💢 쫓아옴. 나는·들린 펫은 안 걸림, 쉬는 때엔 안 걺
#[test]
fn walkers_passing_close_get_tripped_then_chase_him() {
    let w = world(vec![]);
    let size = rascal_cfg().size;
    let walker = |x: f64, w: &World| {
        let mut b = buddy(x, 2, w);
        place(&mut b, w, Owner::Ground(0), x, State::Move { kind: Move::Walk, remaining: 100.0 });
        b.facing = -1.0;
        b
    };
    let mut pets = vec![rascal(800.0, &w), walker(800.0 + 3.0 * size, &w)];
    pets[0].rascal.trip_ready_at = 0.0;
    let (mut tripped, mut oof, mut foot, mut chased, mut angry) = (false, false, false, false, false);
    for _ in 0..(12.0 / DT) as usize {
        step(&mut pets, &w);
        tripped |= matches!(pets[1].state, State::Slip { .. });
        oof |= pets[1].speech == Some(Speech::Oof);
        foot |= pets[0].render().anim == Anim::Trip;
        if pets[1].is_chasing_rascal() {
            chased = true;
            angry |= fx_of(&pets[1]).iter().any(|f| matches!(f, MagicFx::Anger { .. }));
        }
    }
    assert!(tripped && oof && foot, "꽈당 {tripped} oof {oof} 발 {foot}");
    assert!(chased && angry, "💢 쫓아옴");
    assert!(pets[0].rascal.trip_ready_at > pets[0].clock - 12.0 + rp::TRIP_CALM_SECS.0 - 1.0, "쉬는 때");

    // 나는 펫 · 쉬는 때 · 들린 펫은 안 걸림
    for case in 0..3 {
        let mut pets = vec![rascal(800.0, &w), walker(800.0 + 0.6 * size, &w)];
        pets[0].rascal.trip_ready_at = if case == 1 { f64::INFINITY } else { 0.0 };
        if case == 0 {
            pets[1].cfg.flies = true;
        }
        if case == 2 {
            let (x, y) = (pets[1].body.x, pets[1].body.y - 40.0);
            pets[1].pointer_down(x, y);
        }
        for _ in 0..(1.0 / DT) as usize {
            step(&mut pets, &w);
            assert!(!matches!(pets[1].state, State::Slip { .. }), "case {case}");
        }
    }
}

/// 🥅 가까이 모인 펫 둘 이상에게 그물 — 그물 밑의 펫만 갇혀 버둥 ("hey!"), 둘레 밖은 그대로, NET_HOLD_SECS 뒤 풀려나 💢
#[test]
fn a_net_traps_only_the_pets_under_it_until_it_tears() {
    let w = world(vec![]);
    let size = rascal_cfg().size;
    let mut pets = vec![rascal(400.0, &w), buddy(400.0 + 4.0 * size, 2, &w), buddy(400.0 + 4.6 * size, 3, &w), buddy(400.0 + 9.5 * size, 4, &w)];
    pets[0].rascal.net_ready_at = 0.0;
    notice_pets(&mut pets);
    assert!(pets[0].start_net());
    assert_eq!(pets[0].speech, Some(Speech::Gotcha));
    let (mut net_fx, mut trapped_at, mut hey, mut annoyed) = (false, None, false, false);
    for i in 0..((rp::NET_TOSS_SECS + rp::NET_FLIGHT_SECS + rp::NET_HOLD_SECS.1 + 1.5) / DT) as usize {
        for p in pets[1..].iter_mut() {
            if p.rascal.grudge.is_none() && !p.is_stuck() {
                keep_still(p);
            }
        }
        step(&mut pets, &w);
        net_fx |= fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::Net { .. }));
        if trapped_at.is_none() && pets[1].is_stuck() {
            trapped_at = Some(i);
            assert!(matches!(pets[1].state, State::Stuck { kind: StuckKind::Net { by: 1 }, .. }));
            assert!(pets[2].is_stuck() && !pets[3].is_stuck(), "그물 밑의 둘만");
            assert!(pets[1].render().wobble, "버둥버둥");
        }
        hey |= pets[2].speech == Some(Speech::Hey);
        annoyed |= trapped_at.is_some() && !pets[1].is_stuck() && pets[1].is_peeved();
        assert!(!pets[3].is_stuck());
    }
    assert!(net_fx && trapped_at.is_some() && hey);
    assert!(!pets[1].is_stuck() && !pets[2].is_stuck(), "찢고 풀려남");
    assert!(annoyed, "풀려나 💢 째려봄");
    // 펫 하나뿐이면 그물을 안 던짐
    let mut pets = vec![rascal(400.0, &w), buddy(400.0 + 4.0 * size, 2, &w)];
    pets[0].rascal.net_ready_at = 0.0;
    notice_pets(&mut pets);
    assert!(!pets[0].start_net());
}

/// 🥅🖱️ 그물에 갇힌 펫을 집어 올리면 바로 빠져나와 들림 — 다른 펫은 그대로 갇혀 있음
#[test]
fn picking_a_pet_up_pulls_it_out_of_the_net() {
    let w = world(vec![]);
    let size = rascal_cfg().size;
    let mut pets = vec![rascal(400.0, &w), buddy(400.0 + 4.0 * size, 2, &w), buddy(400.0 + 4.6 * size, 3, &w)];
    pets[0].rascal.net_ready_at = 0.0;
    notice_pets(&mut pets);
    assert!(pets[0].start_net());
    for _ in 0..((rp::NET_TOSS_SECS + rp::NET_FLIGHT_SECS + 0.3) / DT) as usize {
        step(&mut pets, &w);
    }
    assert!(pets[1].is_stuck() && pets[2].is_stuck());
    let (x, y) = (pets[1].body.x, pets[1].body.y - 40.0);
    pets[1].pointer_down(x, y);
    assert!(!pets[1].is_stuck() && pets[1].is_held(), "집어 올리면 빠져나옴: {:?}", pets[1].state);
    step(&mut pets, &w);
    assert!(pets[2].is_stuck(), "다른 펫은 그대로");
}

/// 🔤 창 옆면으로 달려가 뻥 — 알록달록 글자가 옆면에서 쏟아져 바닥에 통통 (그림일 뿐). 창이 없으면 안 함
#[test]
fn kicking_a_window_edge_spills_letters_and_needs_a_window() {
    let w = world(vec![]);
    let mut p = rascal(400.0, &w);
    p.rascal.jumble_ready_at = 0.0;
    assert!(!p.start_jumble(&w), "창이 없으면 안 함");

    let w = world(vec![win(9, 900.0, 500.0, 1500.0, 1040.0)]);
    let mut pets = vec![rascal(400.0, &w)];
    pets[0].rascal.jumble_ready_at = 0.0;
    assert!(pets[0].start_jumble(&w));
    let (mut kicked, mut letters, mut ran) = (false, None, false);
    for _ in 0..(10.0 / DT) as usize {
        step(&mut pets, &w);
        ran |= pets[0].render().anim == Anim::Run;
        kicked |= matches!(pets[0].state, State::Rascal { act: RascalAct::Kick { .. }, .. }) && pets[0].render().anim == Anim::Trip;
        if letters.is_none() {
            letters = fx_of(&pets[0]).into_iter().find(|f| matches!(f, MagicFx::Letters { .. }));
        }
    }
    assert!(ran && kicked, "달려가 {ran} 뻥 {kicked}");
    let Some(MagicFx::Letters { x, y, floor, dir, .. }) = letters else { panic!("글자가 없음") };
    assert!((x - 900.0).abs() < 1.0 && dir < 0.0, "창 왼쪽 옆면에서 바깥 (왼쪽)으로: {x} {dir}");
    assert!(y < floor && (floor - 1040.0).abs() < 1.0);
    assert!(pets[0].body.x < 900.0, "창 바깥에 섬");
    for _ in 0..((rp::LETTER_SECS + 0.5) / DT) as usize {
        step(&mut pets, &w);
    }
    assert!(!fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::Letters { .. })), "몇 초 뒤 사라짐");
}

/// 🔤 쏟아진 글자 중 몇 개 (LETTER_DROPS)는 바닥에 닿을 때 진짜 글자 물건이 되어 남음 — 앱이 take_letter_drops로 꺼내 만듦 (한 번만)
#[test]
fn a_handful_of_spilled_letters_land_as_real_letter_objects() {
    let w = world(vec![win(9, 900.0, 500.0, 1500.0, 1040.0)]);
    let mut pets = vec![rascal(400.0, &w)];
    pets[0].rascal.jumble_ready_at = 0.0;
    assert!(pets[0].start_jumble(&w));
    let (mut drops, mut kicked_at, mut dropped_at) = (Vec::new(), None, None);
    let mut t = 0.0;
    for _ in 0..(12.0 / DT) as usize {
        step(&mut pets, &w);
        t += DT;
        if kicked_at.is_none() && fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::Letters { .. })) {
            kicked_at = Some(t);
        }
        let got = pets[0].take_letter_drops();
        if !got.is_empty() {
            assert!(dropped_at.is_none(), "한 번만");
            dropped_at = Some(t);
            drops = got;
        }
    }
    let (kicked_at, dropped_at) = (kicked_at.expect("찼음"), dropped_at.expect("글자가 떨어짐"));
    assert!((dropped_at - kicked_at - rp::LETTER_LAND_SECS).abs() < 0.1, "쏟아진 글자가 바닥에 닿을 때: {kicked_at} {dropped_at}");
    assert!((rp::LETTER_DROPS.0..=rp::LETTER_DROPS.1).contains(&drops.len()), "16개가 아니라 몇 개만: {}", drops.len());
    let size = rascal_cfg().size;
    for &(kind, x, y) in &drops {
        assert!(kind.is_letter(), "{kind:?}");
        assert!(x < 900.0 && x > 900.0 - 2.5 * size, "창 옆면 바깥 (말썽이 쪽)에 흩어짐: {x}");
        assert!(y <= 1040.0 && y > 1040.0 - size, "바닥 조금 위에서 떨어짐: {y}");
    }
    let xs: Vec<i64> = drops.iter().map(|d| d.1.round() as i64).collect();
    assert!(xs.iter().any(|&x| x != xs[0]), "한 자리에 겹치지 않음: {xs:?}");
}

/// 🔤 글자가 바닥에 닿기 전에 자리를 비우면 (Away) 글자 물건도 생기지 않음
#[test]
fn letters_cut_short_by_going_away_leave_nothing_behind() {
    let w = world(vec![win(9, 900.0, 500.0, 1500.0, 1040.0)]);
    let mut pets = vec![rascal(400.0, &w)];
    pets[0].rascal.jumble_ready_at = 0.0;
    assert!(pets[0].start_jumble(&w));
    for _ in 0..(10.0 / DT) as usize {
        step(&mut pets, &w);
        if fx_of(&pets[0]).iter().any(|f| matches!(f, MagicFx::Letters { .. })) {
            break;
        }
    }
    pets[0].state = State::Away;
    pets[0].rascal_pranks_tick(rp::LETTER_LAND_SECS + 0.5);
    assert!(pets[0].take_letter_drops().is_empty());
}

/// 혼자여도 심심하지 않음: 새총 (창이 있으면 글자 차기도) — 다른 펫이 없으니 폭탄·찌르기·그물·발 걸기는 안 함
#[test]
fn alone_he_still_does_solo_mischief() {
    let w = world(vec![]);
    let mut alone = vec![rascal(600.0, &w)];
    alone[0].rascal = rs::RascalMood::new(9);
    alone[0].clock = 0.0;
    let mut slung = false;
    for _ in 0..(150.0 / DT) as usize {
        step(&mut alone, &w);
        if let State::Rascal { act, .. } = alone[0].state {
            assert!(!matches!(act, RascalAct::Toss { .. } | RascalAct::Sneak { .. } | RascalAct::NetToss { .. } | RascalAct::Trip { .. }), "{act:?}");
            slung |= matches!(act, RascalAct::Sling { .. });
        }
    }
    assert!(slung, "혼자서도 새총");
}
