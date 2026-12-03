//! 🏘️ 펫마다 집 (house_groups.rs) 테스트 — 나누기·합치기·옛 설정 옮기기·나란히 놓기·문간 차례
use super::*;
use crate::config::HouseSpot;

/// 테스트용 자리
fn spot(offset: f64) -> HouseSpot {
    HouseSpot { monitor: "M".into(), monitor_pos: (0, 0), offset }
}

/// 테스트용 집
fn house(pets: &[&str], spot: Option<HouseSpot>) -> HouseEntry {
    HouseEntry { pets: pets.iter().map(|p| p.to_string()).collect(), spot }
}

/// 집마다 펫 uid 목록
fn members(houses: &[HouseEntry]) -> Vec<Vec<&str>> {
    houses.iter().map(|h| h.pets.iter().map(String::as_str).collect()).collect()
}

#[test]
fn every_out_pet_gets_its_own_house_in_order() {
    let h = settle(&[], &["a", "b", "c"], None);
    assert_eq!(members(&h), vec![vec!["a"], vec!["b"], vec!["c"]]);
    assert!(h.iter().all(|h| h.spot.is_none()));
}

#[test]
fn an_old_single_house_spot_goes_to_the_first_house() {
    let h = settle(&[], &["a", "b"], Some(&spot(300.0)));
    assert_eq!(h[0].spot, Some(spot(300.0)));
    assert_eq!(h[1].spot, None);
}

#[test]
fn the_old_spot_is_ignored_once_houses_are_saved() {
    let saved = [house(&["a"], None), house(&["b"], Some(spot(5.0)))];
    let h = settle(&saved, &["a", "b"], Some(&spot(300.0)));
    assert_eq!(h, saved.to_vec());
}

#[test]
fn a_resting_pets_house_disappears_but_a_shared_house_stays() {
    let saved = [house(&["a", "b"], Some(spot(1.0))), house(&["c"], Some(spot(2.0)))];
    // a가 쉼: a·b 집은 b에게 남고, c가 쉬면 c 집은 사라짐
    let h = settle(&saved, &["b"], None);
    assert_eq!(h, vec![house(&["b"], Some(spot(1.0)))]);
}

#[test]
fn a_new_or_woken_pet_gets_a_new_house_at_the_end() {
    let saved = [house(&["a", "b"], Some(spot(1.0)))];
    let h = settle(&saved, &["a", "b", "c"], None);
    assert_eq!(members(&h), vec![vec!["a", "b"], vec!["c"]]);
    assert_eq!(h[1].spot, None);
}

#[test]
fn duplicate_and_empty_entries_are_cleaned_up() {
    let saved = [house(&[], Some(spot(9.0))), house(&["a", "a"], None), house(&["a", "b"], None)];
    let h = settle(&saved, &["a", "b"], None);
    assert_eq!(members(&h), vec![vec!["a"], vec!["b"]]);
}

#[test]
fn settle_keeps_a_settled_list_as_is() {
    let saved = vec![house(&["b"], Some(spot(1.0))), house(&["a", "c"], None)];
    assert_eq!(settle(&saved, &["a", "b", "c"], None), saved);
}

#[test]
fn merging_moves_the_dragged_houses_pets_behind_the_targets() {
    let mut h = vec![house(&["a"], Some(spot(1.0))), house(&["b"], Some(spot(2.0))), house(&["c"], None)];
    assert!(merge(&mut h, 0, 2));
    assert_eq!(members(&h), vec![vec!["b"], vec!["c", "a"]]);
    // 받는 집이 자리를 지킴
    assert_eq!(h[1].spot, None);
    assert!(merge(&mut h, 0, 1));
    assert_eq!(members(&h), vec![vec!["c", "a", "b"]]);
}

#[test]
fn merging_a_house_into_itself_or_out_of_range_does_nothing() {
    let mut h = vec![house(&["a"], None), house(&["b"], None)];
    assert!(!merge(&mut h, 1, 1));
    assert!(!merge(&mut h, 0, 5));
    assert_eq!(members(&h), vec![vec!["a"], vec!["b"]]);
}

#[test]
fn split_gives_each_pet_its_own_house_next_to_the_shared_one() {
    let mut h = vec![house(&["c", "a", "b"], Some(spot(7.0))), house(&["d"], Some(spot(1.0)))];
    assert!(can_split(&h));
    assert!(split_all(&mut h));
    assert_eq!(members(&h), vec![vec!["c"], vec!["a"], vec!["b"], vec!["d"]]);
    // 첫 펫이 그 자리를 지키고, 나머지는 자리 없음 = 그 옆에 나란히
    assert_eq!(h.iter().map(|h| h.spot.clone()).collect::<Vec<_>>(), vec![Some(spot(7.0)), None, None, Some(spot(1.0))]);
    assert!(!can_split(&h));
    assert!(!split_all(&mut h));
}

#[test]
fn index_of_finds_a_pets_house() {
    let h = vec![house(&["a"], None), house(&["b", "c"], None)];
    assert_eq!(index_of(&h, "c"), Some(1));
    assert_eq!(index_of(&h, "a"), Some(0));
    assert_eq!(index_of(&h, "z"), None);
}

#[test]
fn overlap_counts_against_the_smaller_house() {
    let big = Span { ground: 0, left: 0.0, width: 200.0 };
    let small = |left| Span { ground: 0, left, width: 100.0 };
    assert!(overlaps_enough(small(150.0), big), "50 of 100 overlap");
    assert!(overlaps_enough(small(160.0), big), "exactly 40%");
    assert!(!overlaps_enough(small(170.0), big), "30% only");
    assert!(!overlaps_enough(small(-100.0), big), "touching edges");
    assert!(!overlaps_enough(Span { ground: 1, ..small(50.0) }, big), "other monitor");
}

#[test]
fn merge_target_picks_the_house_overlapping_most() {
    let dragged = Span { ground: 0, left: 100.0, width: 100.0 };
    let others = [(0, Span { ground: 0, left: 40.0, width: 100.0 }), (2, Span { ground: 0, left: 130.0, width: 100.0 }), (3, Span { ground: 1, left: 100.0, width: 100.0 })];
    assert_eq!(merge_target(dragged, &others), Some(2));
    assert_eq!(merge_target(dragged, &others[..1]), Some(0));
    assert_eq!(merge_target(Span { left: 400.0, ..dragged }, &others), None);
}

#[test]
fn the_next_house_goes_left_of_the_previous_with_a_gap() {
    let placed = [(1000.0, 100.0)];
    assert_eq!(beside(&placed, (1000.0, 100.0), 80.0, 8.0, 0.0, 1200.0), 912.0);
}

#[test]
fn the_next_house_skips_left_past_all_placed_houses() {
    // 앞 집(1000) 왼쪽 자리에 다른 집(900)이 있으면 그 집 왼쪽으로
    let placed = [(1000.0, 100.0), (900.0, 90.0)];
    assert_eq!(beside(&placed, (1000.0, 100.0), 80.0, 8.0, 0.0, 1200.0), 812.0);
}

#[test]
fn the_next_house_goes_right_when_the_left_is_full() {
    let placed = [(10.0, 100.0)];
    assert_eq!(beside(&placed, (10.0, 100.0), 80.0, 8.0, 0.0, 1200.0), 118.0);
}

#[test]
fn the_next_house_never_leaves_the_work_area() {
    // 화면이 좁아 둘 곳이 없으면 앞 집 왼쪽으로 당겨 겹쳐 둠
    let placed = [(0.0, 100.0)];
    assert_eq!(beside(&placed, (0.0, 100.0), 80.0, 8.0, 0.0, 150.0), 0.0);
}

#[test]
fn door_turns_rotate_through_the_pets_inside() {
    assert_eq!(door_turn(1, 999.0), 0);
    assert_eq!(door_turn(0, 5.0), 0);
    assert_eq!(door_turn(3, 0.0), 0);
    assert_eq!(door_turn(3, DOOR_TURN_SECS + 0.1), 1);
    assert_eq!(door_turn(3, 2.0 * DOOR_TURN_SECS + 0.1), 2);
    assert_eq!(door_turn(3, 3.0 * DOOR_TURN_SECS + 0.1), 0);
}

#[test]
fn houses_roundtrip_and_a_malformed_entry_is_skipped() {
    let mut c = crate::config::Config::default();
    c.houses = vec![house(&["a", "b"], Some(spot(3.0))), house(&["c"], None)];
    let text = serde_json::to_string(&c).unwrap();
    let back: crate::config::Config = serde_json::from_str(&text).unwrap();
    assert_eq!(back.houses, c.houses);
    let odd: crate::config::Config = serde_json::from_str(r#"{"housed": true, "houses": [{"pets": "x"}, {"pets": ["a"], "spot": {"offset": "far"}}, {"pets": ["b"]}]}"#).unwrap();
    assert!(odd.housed);
    assert_eq!(odd.houses, vec![house(&["a"], None), house(&["b"], None)]);
    let not_a_list: crate::config::Config = serde_json::from_str(r#"{"houses": 5}"#).unwrap();
    assert!(not_a_list.houses.is_empty());
    assert!(!serde_json::to_string(&crate::config::Config::default()).unwrap().contains("houses"), "not written while empty");
}
