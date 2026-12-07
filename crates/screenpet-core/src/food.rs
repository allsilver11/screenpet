//! 밥그릇·물그릇·꽃·쿠키 (phase 3 먹이 바꾸기) — 먹을 때 동물 앞 바닥에 잠깐 놓이는 작은 소품.
//! 앱은 Pet::take_prop이 돌려주는 PropEvent대로 작은 투명 창(ui/prop.html)을 띄우고 거둠

use serde::{Deserialize, Serialize};

use crate::care::Food;

/// 그릇이 놓이는 거리: 몸 중심에서 바라보는 쪽으로 (크기 128 기준 px)
pub const BOWL_GAP: f64 = 75.0;
/// 그릇까지 이 시간(초) 안에 못 가면 그 자리에서 먹음
pub const FOOD_TIMEOUT_SECS: f64 = 8.0;
/// 쿠키는 입 높이에: 발에서 몸 크기의 이 비율만큼 위
pub const COOKIE_RISE: f64 = 0.3;

/// 화면에 띄우는 소품 그림 (음식·그릇 등)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Prop {
    /// 밥그릇 (밥·좋아하는 음식)
    FoodBowl,
    /// 물그릇
    WaterBowl,
    /// 간식 — 입가에 잠깐
    Cookie,
}

impl Prop {
    /// 이 음식을 먹을 때 놓이는 소품 (나는 동물도 보통 밥그릇)
    pub fn for_food(food: Food) -> Prop {
        match food {
            Food::Snack => Prop::Cookie,
            Food::Water => Prop::WaterBowl,
            Food::Meal | Food::Favorite | Food::Special => Prop::FoodBowl,
        }
    }
}

/// 앱에 보내는 소품 변화. (x, y) = 소품 아래 가운데 (물리 px, 디딤판 높이)
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PropEvent {
    Show { prop: Prop, x: f64, y: f64 },
    /// 다 먹었음 — 흐려지며 사라짐
    Hide,
}

/// 먹이 주는 방법 (트레이·우클릭 "밥 주기"에서 고름, 설정에 저장)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedMode {
    /// 직접 주기 — 커서 끝의 음식을 동물 입에 갖다 댐
    #[default]
    Hand,
    /// 자동 주기 — 그릇이 놓이고 동물이 가서 먹음
    Auto,
}

impl FeedMode {
    /// 이 음식을 손으로 주는지 (물은 늘 물그릇)
    pub fn by_hand(self, food: Food) -> bool {
        self == FeedMode::Hand && food != Food::Water
    }
}

/// 손에 든 음식이 이만큼(몸 크기 비율) 입 가까이 오면 받아먹음
pub const HAND_REACH: f64 = 0.35;
/// 입 높이 (발에서 몸 크기의 이 비율 위) — 걷는 동물 (나는 동물은 FLY_MOUTH_HEIGHT)
pub const MOUTH_HEIGHT: f64 = 0.45;
/// 나는 동물의 입(얼굴) 높이 — 떠 있는 몸은 발 위로 더 높음
pub const FLY_MOUTH_HEIGHT: f64 = 0.55;
/// 손에 든 음식을 이 시간(초)이 지나면 저절로 거둠
pub const HAND_TIMEOUT_SECS: f64 = 30.0;
/// 음식 그림 가운데가 커서 끝에서 오른쪽 아래로 이만큼 (논리 px) — 손에 쥔 것처럼
pub const HAND_OFFSET: f64 = 14.0;
/// 🧹 빗자루 그림 (음식처럼 커서를 따라다님)
pub const BROOM_ICON: &str = "hand_broom";

/// 손에 든 음식 그림 (ui/effects/<name>.png, tools/draw_props.py). 좋아하는 음식은 동물마다
pub fn hand_icon(food: Food, pet_id: &str) -> &'static str {
    match food {
        Food::Snack => "hand_cookie",
        Food::Special => "hand_special",
        Food::Favorite => match pet_id {
            "cat" => "hand_fish",
            "squirrel" => "hand_acorn",
            "rabbit" => "hand_carrot",
            "pumpkin" => "hand_candy",
            "rudolph" => "hand_apple",
            "santa" => "hand_milk",
            "penguin" => "hand_shrimp",
            // 흐물이는 막대사탕 (막대 같은 꼬마에게 막대사탕)
            "heumul" => "hand_lollipop",
            // 🕷️ 거미인간은 파리
            "spider" => "hand_fly",
            // 🦇 박쥐인간은 루돌프처럼 사과
            "bat" => "hand_apple",
            // 🦸 슈퍼인간은 산타처럼 우유
            "super" => "hand_milk",
            // 🛡️ 무쇠인간은 건전지 (가슴 하트 충전)
            "musoe" => "hand_battery",
            // 🧙 해리포터는 사탕 (버티 보트의 강낭콩 젤리), 📚 헤르미온느는 사과
            "harry" => "hand_candy",
            "hermione" => "hand_apple",
            // 🐍 볼드모트는 생선 (나기니와 나눠 먹음), 👻 디멘터는 차가운 빙수
            "voldemort" => "hand_fish",
            "dementor" => "hand_shaved_ice",
            // 🧔 해그리드는 큰 몸에 큰 수박
            "hagrid" => "hand_watermelon",
            // 😜 말썽이는 피자 한 조각
            "rascal" => "hand_pizza",
            // ❄️ 얼음공주는 차가운 빙수, 🌹 빨간머리공주는 막대사탕
            "iceprincess" => "hand_shaved_ice",
            "redprincess" => "hand_lollipop",
            "dino_yellow" => "hand_watermelon",
            "dino_green" => "hand_broccoli",
            "snowman" => "hand_shaved_ice",
            _ => "hand_meal",
        },
        Food::Meal | Food::Water => "hand_meal",
    }
}

/// 음식(food)이 입(mouth)에 닿았는지 — 몸 크기(size)의 HAND_REACH 반경
pub fn in_reach(mouth: (f64, f64), food: (f64, f64), size: f64) -> bool {
    (food.0 - mouth.0).hypot(food.1 - mouth.1) <= HAND_REACH * size
}

/// 손에 든 음식 — 버튼 누름(가장자리)과 시간 재기
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandInput {
    None,
    /// 왼쪽 버튼을 새로 눌렀음 (닿아 있으면 주기, 빈 곳이면 거두기)
    Click,
    /// 오른쪽 버튼·Esc·30초 — 거둠 (먹지 않음)
    Cancel,
}

/// 손에 든 음식 주기 (메뉴로 고른 음식을 커서 끝에 들고 있음)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandFeed {
    /// 든 음식
    pub food: Food,
    elapsed: f64,
    /// 지난 틱의 왼쪽·오른쪽 버튼·Esc (처음엔 눌린 것으로 쳐서, 메뉴를 고른 그 누름은 세지 않음)
    was: (bool, bool, bool),
}

impl HandFeed {
    /// 막 고른 음식을 듦 (고른 그 누름은 세지 않음)
    pub fn new(food: Food) -> Self {
        Self { food, elapsed: 0.0, was: (true, true, true) }
    }

    /// 한 틱: 새로 누른 버튼과 시간으로 할 일을 돌려줌
    pub fn tick(&mut self, dt: f64, left: bool, right: bool, esc: bool) -> HandInput {
        self.elapsed += dt;
        let pressed = (left && !self.was.0, right && !self.was.1, esc && !self.was.2);
        self.was = (left, right, esc);
        if pressed.1 || pressed.2 || self.elapsed >= HAND_TIMEOUT_SECS - 1e-9 {
            HandInput::Cancel
        } else if pressed.0 {
            HandInput::Click
        } else {
            HandInput::None
        }
    }
}

/// 그릇 x: 몸 중심(x)에서 바라보는 쪽(facing)으로 gap만큼, 동물이 설 수 있는 범위 [lo, hi] 안으로.
/// 범위가 비었으면(좁은 디딤판) 지금 자리
pub fn bowl_x(x: f64, facing: f64, gap: f64, lo: f64, hi: f64) -> f64 {
    if lo > hi {
        return x;
    }
    (x + facing.signum() * gap).clamp(lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bowl_goes_in_front_and_stays_on_the_surface() {
        assert_eq!(bowl_x(500.0, 1.0, 75.0, 100.0, 900.0), 575.0);
        assert_eq!(bowl_x(500.0, -1.0, 75.0, 100.0, 900.0), 425.0);
        assert_eq!(bowl_x(880.0, 1.0, 75.0, 100.0, 900.0), 900.0);
        assert_eq!(bowl_x(120.0, -1.0, 75.0, 100.0, 900.0), 100.0);
        assert_eq!(bowl_x(500.0, 1.0, 75.0, 600.0, 580.0), 500.0);
    }

    #[test]
    fn props_per_food() {
        assert_eq!(Prop::for_food(Food::Meal), Prop::FoodBowl);
        assert_eq!(Prop::for_food(Food::Favorite), Prop::FoodBowl);
        assert_eq!(Prop::for_food(Food::Special), Prop::FoodBowl);
        assert_eq!(Prop::for_food(Food::Water), Prop::WaterBowl);
        assert_eq!(Prop::for_food(Food::Snack), Prop::Cookie);
    }

    #[test]
    fn feed_mode_defaults_to_hand_and_serializes_snake_case() {
        assert_eq!(FeedMode::default(), FeedMode::Hand);
        assert_eq!(serde_json::to_string(&FeedMode::Auto).unwrap(), "\"auto\"");
        assert_eq!(serde_json::from_str::<FeedMode>("\"hand\"").unwrap(), FeedMode::Hand);
        // 물은 늘 그릇, 나머지는 모드대로
        assert!(FeedMode::Hand.by_hand(Food::Meal) && FeedMode::Hand.by_hand(Food::Favorite) && FeedMode::Hand.by_hand(Food::Snack));
        assert!(!FeedMode::Hand.by_hand(Food::Water));
        assert!(!FeedMode::Auto.by_hand(Food::Meal));
    }

    #[test]
    fn hand_icons_per_food_and_species() {
        assert_eq!(hand_icon(Food::Meal, "cat"), "hand_meal");
        assert_eq!(hand_icon(Food::Snack, "rabbit"), "hand_cookie");
        let favs: Vec<_> = ["cat", "rabbit", "spider", "pumpkin", "heumul", "unknown"].iter().map(|id| hand_icon(Food::Favorite, id)).collect();
        assert_eq!(favs, ["hand_fish", "hand_carrot", "hand_fly", "hand_candy", "hand_lollipop", "hand_meal"]);
        // 곰·꿀벌·강아지(v0.5.5)·유령(v0.7.0)·오리·개구리·보라 공룡·페르시안(v0.7.1)은 빠졌다: 예전 친구가 보낸 동물이어도 그냥 밥 — 없는 그림(뼈다귀·꿀·빵·포도)을 찾지 않는다
        for gone in ["bear", "bee", "dog", "ghost", "duck", "frog", "dino_purple", "persian"] {
            assert_eq!(hand_icon(Food::Favorite, gone), "hand_meal", "{gone}");
        }
        // 할로윈 동물도 밥·간식은 다른 동물과 같다
        assert_eq!(hand_icon(Food::Meal, "pumpkin"), "hand_meal");
        assert_eq!(hand_icon(Food::Snack, "pumpkin"), "hand_cookie");
        // 크리스마스: 루돌프는 사과, 산타는 우유 (밥·간식은 같다)
        assert_eq!((hand_icon(Food::Favorite, "rudolph"), hand_icon(Food::Favorite, "santa")), ("hand_apple", "hand_milk"));
        // 다람쥐는 도토리를 두 앞발로 오물오물
        assert_eq!((hand_icon(Food::Favorite, "squirrel"), hand_icon(Food::Snack, "squirrel")), ("hand_acorn", "hand_cookie"));
        assert_eq!(hand_icon(Food::Snack, "santa"), "hand_cookie");
        // 펭귄은 새우를 냠냠
        assert_eq!((hand_icon(Food::Favorite, "penguin"), hand_icon(Food::Snack, "penguin")), ("hand_shrimp", "hand_cookie"));
        assert_eq!((hand_icon(Food::Favorite, "spider"), hand_icon(Food::Meal, "spider")), ("hand_fly", "hand_meal"));
        assert_eq!(hand_icon(Food::Favorite, "bat"), "hand_apple");
        assert_eq!(hand_icon(Food::Favorite, "super"), "hand_milk");
        assert_eq!(hand_icon(Food::Favorite, "musoe"), "hand_battery");
        assert_eq!(hand_icon(Food::Favorite, "rascal"), "hand_pizza");
        assert_eq!((hand_icon(Food::Favorite, "iceprincess"), hand_icon(Food::Favorite, "redprincess")), ("hand_shaved_ice", "hand_lollipop"));
        assert_eq!((hand_icon(Food::Favorite, "harry"), hand_icon(Food::Favorite, "hermione")), ("hand_candy", "hand_apple"));
        assert_eq!((hand_icon(Food::Favorite, "voldemort"), hand_icon(Food::Favorite, "dementor")), ("hand_fish", "hand_shaved_ice"));
        assert_eq!(hand_icon(Food::Favorite, "hagrid"), "hand_watermelon");
        assert_eq!(
            ["dino_yellow", "dino_green"].map(|id| hand_icon(Food::Favorite, id)),
            ["hand_watermelon", "hand_broccoli"]
        );
        assert_eq!(hand_icon(Food::Snack, "dino_green"), "hand_cookie");
        assert_eq!(hand_icon(Food::Favorite, "snowman"), "hand_shaved_ice");
        assert_eq!(hand_icon(Food::Meal, "snowman"), "hand_meal");
        for id in ["cat", "squirrel", "snowman", "unknown"] {
            assert_eq!(hand_icon(Food::Special, id), "hand_special");
            assert!(FeedMode::Hand.by_hand(Food::Special) && !FeedMode::Auto.by_hand(Food::Special));
        }
    }

    #[test]
    fn food_is_in_reach_near_the_mouth() {
        // 크기 128 → 반경 44.8
        assert!(in_reach((500.0, 300.0), (530.0, 320.0), 128.0));
        assert!(!in_reach((500.0, 300.0), (545.0, 300.0), 128.0));
        assert!(in_reach((500.0, 300.0), (520.0, 300.0), 64.0));
        assert!(!in_reach((500.0, 300.0), (525.0, 300.0), 64.0));
    }

    #[test]
    fn hand_feed_cancels_clicks_and_times_out() {
        // 메뉴를 누른 버튼이 아직 눌려 있어도 클릭으로 치지 않는다
        let mut h = HandFeed::new(Food::Meal);
        assert_eq!(h.tick(0.016, true, false, false), HandInput::None);
        assert_eq!(h.tick(0.016, false, false, false), HandInput::None);
        assert_eq!(h.tick(0.016, true, false, false), HandInput::Click);
        assert_eq!(h.tick(0.016, true, false, false), HandInput::None, "held is not another click");
        assert_eq!(h.food, Food::Meal);
        let mut h = HandFeed::new(Food::Snack);
        h.tick(0.016, false, false, false);
        assert_eq!(h.tick(0.016, false, true, false), HandInput::Cancel);
        let mut h = HandFeed::new(Food::Snack);
        h.tick(0.016, false, false, false);
        assert_eq!(h.tick(0.016, false, false, true), HandInput::Cancel);
        // 30초가 지나면 저절로 거둔다
        let mut h = HandFeed::new(Food::Favorite);
        let mut out = HandInput::None;
        let mut t = 0.0;
        while out == HandInput::None && t < 40.0 {
            out = h.tick(0.1, false, false, false);
            t += 0.1;
        }
        assert_eq!(out, HandInput::Cancel);
        assert!((t - HAND_TIMEOUT_SECS).abs() < 0.2, "{t}");
    }

    #[test]
    fn events_serialize_for_the_webview() {
        let show = PropEvent::Show { prop: Prop::WaterBowl, x: 1.0, y: 2.0 };
        assert_eq!(serde_json::to_string(&show).unwrap(), r#"{"kind":"show","prop":"water_bowl","x":1.0,"y":2.0}"#);
        assert_eq!(serde_json::to_string(&PropEvent::Hide).unwrap(), r#"{"kind":"hide"}"#);
    }
}
