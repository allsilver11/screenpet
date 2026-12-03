//! 🏘️ 펫마다 집 — 나온 펫마다 자기 집이 있고, 집을 끌어 다른 집 위에 놓으면 한 집에 같이 삶 (`merge`),
//! 🏘️ 집 따로 짓기로 다시 나눔 (`split_all`). 집 목록은 설정 `houses`에 남음 (없으면 옛 `house_spot`이 첫 집 자리).
//! 자리가 없는 집은 앞 집 왼쪽에 나란히 놓임 (`beside`). 같이 사는 집 문간엔 안에 있는 펫이 차례로 앉음 (`door_turn`).
//! 앱(src-tauri/src/house.rs·game_loop.rs)은 창을 놓고 보이는 일만 함.
use serde::{Deserialize, Serialize};

use crate::config::HouseSpot;

/// 같이 사는 집 문간 펫이 바뀌는 간격 (초)
pub const DOOR_TURN_SECS: f64 = 30.0;
/// 끌어 놓은 집이 다른 집과 이만큼(작은 집 너비 대비) 겹치면 합침
pub const MERGE_OVERLAP: f64 = 0.4;

/// 집 하나: 사는 펫 uid들 (첫 펫 = 집 그림 주인) + 끌어다 놓은 자리 (없으면 앞 집 옆, 첫 집이면 구석)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HouseEntry {
    /// 이 집에 사는 펫 uid (순서대로 — 첫 펫의 집 그림)
    pub pets: Vec<String>,
    /// 끌어다 놓은 자리
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spot: Option<HouseSpot>,
}

/// 집 목록을 읽되 잘못된 항목은 건너뜀 (자리만 깨졌으면 자리만 버림) — 설정 전체를 버리지 않음
pub(crate) fn lenient_houses<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<HouseEntry>, D::Error> {
    let serde_json::Value::Array(items) = serde_json::Value::deserialize(d)? else { return Ok(Vec::new()) };
    Ok(items.into_iter().filter_map(lenient_entry).collect())
}

/// 집 항목 하나를 읽음 — pets가 문자열 목록이 아니면 버리고, spot이 깨졌으면 자리 없이
fn lenient_entry(v: serde_json::Value) -> Option<HouseEntry> {
    let pets = serde_json::from_value::<Vec<String>>(v.get("pets")?.clone()).ok()?;
    let spot = v.get("spot").and_then(|s| serde_json::from_value::<HouseSpot>(s.clone()).ok());
    Some(HouseEntry { pets, spot })
}

/// 나온 펫(out, 차례대로)에 맞춰 집 목록을 고침: 없는 펫·겹친 펫은 빼고, 빈 집은 없애고, 집 없는 펫은 맨 뒤에 새 집.
/// 저장된 집이 하나도 없으면 (옛 설정) 첫 집이 옛 하우스 자리 legacy를 받음
pub fn settle(houses: &[HouseEntry], out: &[&str], legacy: Option<&HouseSpot>) -> Vec<HouseEntry> {
    let mut seen: Vec<&str> = Vec::new();
    let mut settled: Vec<HouseEntry> = Vec::new();
    for h in houses {
        let mut pets = Vec::new();
        for p in &h.pets {
            if out.contains(&p.as_str()) && !seen.contains(&p.as_str()) {
                seen.push(p);
                pets.push(p.clone());
            }
        }
        if !pets.is_empty() {
            settled.push(HouseEntry { pets, spot: h.spot.clone() });
        }
    }
    for p in out {
        if !seen.contains(p) {
            seen.push(p);
            settled.push(HouseEntry { pets: vec![p.to_string()], spot: None });
        }
    }
    if houses.is_empty() {
        if let Some(first) = settled.first_mut() {
            first.spot = legacy.cloned();
        }
    }
    settled
}

/// from 집의 펫들이 into 집으로 들어감 (into가 자리·그림을 지킴). 합쳤으면 true
pub fn merge(houses: &mut Vec<HouseEntry>, from: usize, into: usize) -> bool {
    if from == into || from >= houses.len() || into >= houses.len() {
        return false;
    }
    let moved = std::mem::take(&mut houses[from].pets);
    houses[into].pets.extend(moved);
    houses.remove(from);
    true
}

/// 두 마리 넘게 사는 집이 있음 (🏘️ 집 따로 짓기를 켤 때)
pub fn can_split(houses: &[HouseEntry]) -> bool {
    houses.iter().any(|h| h.pets.len() >= 2)
}

/// 같이 사는 집을 모두 나눔: 첫 펫이 그 자리를 지키고, 나머지는 자리 없이 바로 뒤에 (= 그 옆에 나란히). 나눴으면 true
pub fn split_all(houses: &mut Vec<HouseEntry>) -> bool {
    if !can_split(houses) {
        return false;
    }
    let mut split = Vec::new();
    for h in houses.drain(..) {
        for (k, p) in h.pets.into_iter().enumerate() {
            split.push(HouseEntry { pets: vec![p], spot: if k == 0 { h.spot.clone() } else { None } });
        }
    }
    *houses = split;
    true
}

/// 펫 uid가 사는 집 번호
pub fn index_of(houses: &[HouseEntry], uid: &str) -> Option<usize> {
    houses.iter().position(|h| h.pets.iter().any(|p| p == uid))
}

/// 바닥 위 집 창의 가로 자리 (물리 px)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    /// 놓인 바닥 (작업 영역 번호)
    pub ground: usize,
    /// 창 왼쪽
    pub left: f64,
    /// 창 너비
    pub width: f64,
}

/// 두 집이 같은 바닥에서 작은 집 너비의 MERGE_OVERLAP 넘게 겹침
pub fn overlaps_enough(a: Span, b: Span) -> bool {
    overlap(a, b) > 0.0 && overlap(a, b) + 1e-9 >= MERGE_OVERLAP * a.width.min(b.width)
}

/// 두 자리가 겹치는 너비 (다른 바닥이면 0)
fn overlap(a: Span, b: Span) -> f64 {
    if a.ground != b.ground {
        return 0.0;
    }
    ((a.left + a.width).min(b.left + b.width) - a.left.max(b.left)).max(0.0)
}

/// 끌어 놓은 집(dragged)이 합쳐질 집 번호 — others (번호, 자리) 중 충분히 겹치는 것 가운데 가장 많이 겹치는 집
pub fn merge_target(dragged: Span, others: &[(usize, Span)]) -> Option<usize> {
    others
        .iter()
        .filter(|(_, s)| overlaps_enough(dragged, *s))
        .max_by(|(_, a), (_, b)| overlap(dragged, *a).total_cmp(&overlap(dragged, *b)))
        .map(|(i, _)| *i)
}

/// 자리 없는 집의 왼쪽 (물리 px): 앞 집 prev (왼쪽, 너비) 왼쪽에 gap 띄워 놓되, 이미 놓인 집들(placed)과 겹치면 더 왼쪽,
/// 왼쪽에 자리가 없으면 오른쪽. 어디에도 없으면 앞 집 왼쪽에 작업 영역 안으로 당겨 둠 (겹쳐도 화면 밖으로는 안 나감)
pub fn beside(placed: &[(f64, f64)], prev: (f64, f64), width: f64, gap: f64, wa_left: f64, wa_right: f64) -> f64 {
    let fits = |left: f64| left >= wa_left && left + width <= wa_right && placed.iter().all(|&(l, w)| left >= l + w || left + width <= l);
    let mut by_left: Vec<(f64, f64)> = placed.to_vec();
    by_left.sort_by(|a, b| a.0.total_cmp(&b.0));
    let first = prev.0 - gap - width;
    let lefts = by_left.iter().rev().map(|&(l, _)| l - gap - width);
    let rights = by_left.iter().map(|&(l, w)| l + w + gap);
    std::iter::once(first).chain(lefts).chain(rights).find(|&l| fits(l)).unwrap_or_else(|| crate::config::clamp_house_left(first, width, wa_left, wa_right))
}

/// 같이 사는 집 문간에 앉을 차례 (안에 있는 펫 inside마리, 시작부터 elapsed초) — DOOR_TURN_SECS마다 다음 펫
pub fn door_turn(inside: usize, elapsed: f64) -> usize {
    if inside == 0 {
        return 0;
    }
    (elapsed.max(0.0) / DOOR_TURN_SECS) as usize % inside
}

#[cfg(test)]
#[path = "house_groups_tests.rs"]
mod tests;
