import json
from pathlib import Path

import pytest
from PIL import Image

import draw_house
from conftest import assert_folder_matches_shipped
from sprite_spec import FRAME, STAGES

ROOT = Path(__file__).resolve().parent.parent


def _inside_arch(door, px, py, inset):
    """문 안쪽(위 반원 아치 + 아래 사각)을 inset만큼 안으로 줄인 영역인가 (픽셀 중심 기준)."""
    x, y, w = door["x"], door["y"], door["w"]
    r = w / 2
    cx, cy = x + r, y + r
    if not (x + inset <= px <= x + w - inset):
        return False
    if py >= cy:
        return True
    return (px - cx) ** 2 + (py - cy) ** 2 <= (r - inset) ** 2


@pytest.fixture(scope="module")
def built(tmp_path_factory):
    out = tmp_path_factory.mktemp("house")
    draw_house.build(out)
    return out


def test_shipped_houses_match_the_generator(built):
    """들어 있는 그림·문 자리 == 생성기 출력."""
    assert_folder_matches_shipped(built, ROOT / "ui" / "house")


def test_generated_files(built):
    for out in (built, ROOT / "ui" / "house"):
        for name in ("house.png", "house_front.png"):
            im = Image.open(out / name)
            assert im.size == (FRAME, FRAME) and im.mode == "RGBA"
        assert json.loads((out / "house.json").read_text())["door"]


def test_house_sits_on_bottom_edge(built):
    house = Image.open(built / "house.png")
    assert house.getpixel((0, 0))[3] == 0  # 투명 배경
    x0, y0, x1, y1 = house.getchannel("A").getbbox()
    assert x0 >= 1 and y0 >= 1 and x1 <= FRAME - 1  # 1px 투명 여백
    assert 121 <= y1 <= FRAME  # 바닥은 프레임 아래 끝(y 120–127)에 앉는다


def test_door_rect_inside_frame_and_pet_sized(built):
    door = json.loads((built / "house.json").read_text())["door"]
    assert set(door) == {"x", "y", "w", "h"}
    assert door["x"] >= 1 and door["y"] >= 1
    assert door["x"] + door["w"] <= FRAME - 1 and door["y"] + door["h"] <= FRAME - 1
    assert 48 <= door["w"] <= 56 and 56 <= door["h"] <= 64
    # 문 바닥 = 집 바닥: 문 안쪽 바로 위는 어둡고 불투명, 문턱 아래로는 집이 이어진다
    house = Image.open(built / "house.png")
    cx = door["x"] + door["w"] // 2
    r, g, b, a = house.getpixel((cx, door["y"] + door["h"] - 6))
    assert a == 255 and r + g + b < 3 * 140


def test_front_layer_transparent_inside_door(built):
    door = json.loads((built / "house.json").read_text())["door"]
    front = Image.open(built / "house_front.png").getchannel("A")
    assert front.getbbox() is not None  # 문틀·문턱은 있다
    sill_top = door["y"] + door["h"] - 6  # 문턱 (외곽선 포함) (펫 앞에 와야 하는 부분)
    for py in range(door["y"], sill_top):
        for px in range(door["x"], door["x"] + door["w"]):
            if _inside_arch(door, px + 0.5, py + 0.5, inset=2):
                assert front.getpixel((px, py)) == 0, f"front layer covers the doorway at {(px, py)}"
    # 아치 바깥 모서리(문 사각형 안이지만 벽)는 앞 레이어가 덮어 펫 귀가 벽 위로 삐져나오지 않는다
    assert front.getpixel((door["x"] + 1, door["y"] + 1)) > 200
    assert front.getpixel((door["x"] + door["w"] - 2, door["y"] + 1)) > 200


# ---- 단계별 집 + 귀신의 집 + 크리스마스 집 ----
ARTS = [(kind, stage) for kind in ("house", "haunted", "xmas", "castle", "shack", "charger", "cave", "modern", "igloo", "neon", "icecastle") for stage in STAGES]


def _door(out, kind, stage):
    return json.loads((out / f"{kind}_{stage}.json").read_text())["door"]


def test_stage_files_exist_everywhere(built):
    for out in (built, ROOT / "ui" / "house"):
        for kind, stage in ARTS:
            for name in (f"{kind}_{stage}.png", f"{kind}_{stage}_front.png"):
                im = Image.open(out / name)
                assert im.size == (FRAME, FRAME) and im.mode == "RGBA", name
            assert set(_door(out, kind, stage)) == {"x", "y", "w", "h"}


def test_legacy_names_alias_teenager_house(built):
    assert _door(built, "house", "teenager") == json.loads((built / "house.json").read_text())["door"]
    for a, b in (("house.png", "house_teenager.png"), ("house_front.png", "house_teenager_front.png")):
        assert Image.open(built / a).tobytes() == Image.open(built / b).tobytes()


@pytest.mark.parametrize("kind,stage", ARTS)
def test_stage_art_sits_on_bottom_with_dark_doorway(built, kind, stage):
    art = Image.open(built / f"{kind}_{stage}.png")
    assert art.getpixel((0, 0))[3] == 0
    x0, y0, x1, y1 = art.getchannel("A").getbbox()
    assert x0 >= 1 and y0 >= 1 and x1 <= FRAME - 1
    assert 121 <= y1 <= FRAME
    door = _door(built, kind, stage)
    assert door["x"] >= 1 and door["y"] >= 1
    assert door["x"] + door["w"] <= FRAME - 1 and door["y"] + door["h"] == 122  # 문 바닥 = 집 바닥
    r, g, b, a = art.getpixel((door["x"] + door["w"] // 2, door["y"] + door["h"] - 6))
    assert a == 255 and r + g + b < 3 * 140


@pytest.mark.parametrize("kind,stage", ARTS)
def test_stage_front_layer_open_in_doorway(built, kind, stage):
    door = _door(built, kind, stage)
    front = Image.open(built / f"{kind}_{stage}_front.png").getchannel("A")
    for py in range(door["y"], door["y"] + door["h"] - 6):
        for px in range(door["x"], door["x"] + door["w"]):
            if _inside_arch(door, px + 0.5, py + 0.5, inset=2):
                assert front.getpixel((px, py)) == 0, f"{kind}_{stage} front covers the doorway at {(px, py)}"
    assert front.getpixel((door["x"] + 1, door["y"] + 1)) > 200
    assert front.getpixel((door["x"] + door["w"] - 2, door["y"] + 1)) > 200


@pytest.mark.parametrize("kind,stage", ARTS)
def test_pet_fills_door_like_teenager(built, kind, stage):
    """앱 크기로 (집 128 × 집 배율, 문간 펫 DOOR_PET × 몸 배율) 펫이 문을 teenager 집과 같은 비율로 채운다."""
    teen = _door(built, "house", "teenager")
    teen_fill = draw_house.door_pet_size("teenager") / teen["w"]
    door = _door(built, kind, stage)
    # 귀신의 집 문은 호박·유령(v0.7.0에 빠짐) 몸 폭(평균)에 맞춘다
    body = {"haunted": draw_house.HAUNTED_FILL, "xmas": draw_house.XMAS_FILL, "castle": draw_house.CASTLE_FILL,
            "shack": draw_house.SHACK_FILL, "charger": draw_house.CHARGER_FILL, "cave": draw_house.CAVE_FILL,
            "modern": draw_house.MODERN_FILL, "igloo": draw_house.IGLOO_FILL, "neon": draw_house.NEON_FILL,
            "icecastle": draw_house.ICECASTLE_FILL}.get(kind, {}).get(stage, 1.0)
    fill = draw_house.door_pet_size(stage) * body / door["w"]
    assert abs(fill / teen_fill - 1) < 0.04, (kind, stage, fill, teen_fill)
    assert abs(door["h"] / door["w"] - teen["h"] / teen["w"]) < 0.06


def test_house_scale_grows_with_stage():
    scales = [draw_house.HOUSE_SCALE[s] for s in STAGES]
    assert scales == sorted(scales) and draw_house.HOUSE_SCALE["teenager"] == 1.0
    assert draw_house.HOUSE_SCALE == {"baby": 0.55, "kinder": 0.68, "child": 0.82, "teenager": 1.0, "adult": 1.12}


def test_baby_pet_in_door_is_clearly_visible(built):
    """아기 집에서 고양이가 문 넓이의 절반 넘게 보인다 (예전: 128 집에 0.45배 → 겨우 보였다)."""
    door = _door(built, "house", "baby")
    sheet = Image.open(ROOT / "ui" / "pets" / "cat" / "sheet_baby.png")
    pet = sheet.crop((0, 10 * FRAME, FRAME, 11 * FRAME))
    layer = draw_house.pet_in_door(pet, door, draw_house.door_pet_size("baby"))
    x0, y0, x1, y1 = layer.getchannel("A").getbbox()
    assert (x1 - x0) >= 0.9 * door["w"] and (y1 - y0) >= 0.6 * door["h"]


def _body_width(pet_id, stage):
    """sit_front 첫 프레임의 몸 폭 (프레임 px) × 몸 배율."""
    frame = draw_house.sit_frame(pet_id, stage)
    x0, _, x1, _ = frame.getchannel("A").getbbox()
    return (x1 - x0) * draw_house.body_scale(pet_id, stage)


def _design_cat_fill(built, stage):
    """문을 잰 기준: 몸 배율 1.0 고양이가 보통 집 문을 채우는 비율. (지금 고양이는 0.91로 줄었지만 문 비율의 기준은 그대로다)"""
    return draw_house.door_pet_size(stage) * _body_width("cat", stage) / draw_house.body_scale("cat", stage) / _door(built, "house", stage)["w"]


def test_kinds_include_haunted():
    assert draw_house.KINDS == ("house", "haunted", "xmas", "castle", "shack", "charger", "cave", "modern", "igloo", "neon", "hammock", "icecastle")  # 벌통은 꿀벌과 함께 v0.5.5에서 빠졌다
    assert set(draw_house.DOORS) == set(draw_house.KINDS)


@pytest.mark.parametrize("pet", ["pumpkin"])
@pytest.mark.parametrize("stage", STAGES)
def test_haunted_door_fits_the_pumpkin(built, pet, stage):
    """실제 시트로 잰 호박 몸 폭이 귀신의 집 문을 teenager 집의 고양이처럼 (±15 %) 채운다 (호박 0.9 — 크기를 되돌리며 문도 되돌렸다)."""
    teen = _door(built, "house", "teenager")
    teen_fill = draw_house.door_pet_size("teenager") * _body_width("cat", "teenager") / teen["w"]
    door = _door(built, "haunted", stage)
    fill = draw_house.door_pet_size(stage) * _body_width(pet, stage) / door["w"]
    # 고양이 몸 폭은 단계마다 조금 달라 고양이 자신도 기준 단계와 비교한다
    cat_fill = _design_cat_fill(built, stage)
    assert abs(fill / cat_fill - 1) < 0.15, (pet, stage, fill, cat_fill, teen_fill)


@pytest.mark.parametrize("pet", ["dino_green", "dino_yellow"])
@pytest.mark.parametrize("stage", STAGES)
def test_grown_pets_still_fit_the_plain_house_door(built, pet, stage):
    """보통 집 동물 (공룡은 1.2 그대로): 문은 그대로 — 문을 잰 기준 고양이보다 20 % 넘게 넓지 않다
    (예전 기준이던 강아지 — 가장 넓은 몸 — 가 기준 고양이의 1.1배 안쪽이었다)."""
    door = _door(built, "house", stage)
    fill = draw_house.door_pet_size(stage) * _body_width(pet, stage) / door["w"]
    cat_fill = _design_cat_fill(built, stage)
    assert fill <= cat_fill * 1.2, (pet, stage, fill, cat_fill)


def test_haunted_house_is_purple_with_warm_glow(built):
    """귀신의 집: 보라·회청 벽이 많고, 따뜻한 주황 불빛(다락 창·잭오랜턴)이 있다 — 무섭지 않게 파스텔."""
    for stage in STAGES:
        art = Image.open(built / f"haunted_{stage}.png").convert("RGBA")
        px = [tuple(art.getpixel((x, y))) for y in range(FRAME) for x in range(FRAME) if art.getpixel((x, y))[3] == 255]
        purple = sum(1 for r, g, b, _ in px if b > g + 15 and b >= r - 10 and r + g + b > 300)
        warm = sum(1 for r, g, b, _ in px if r > 230 and 120 < g < 225 and b < 140)
        assert purple > 0.25 * len(px), (stage, purple, len(px))
        assert warm > 40, (stage, warm)


def test_haunted_art_grows_with_stage(built):
    """아기 오두막은 작고 어른 집은 더 크다 (그림 안 불투명 넓이)."""
    areas = [sum(1 for a in Image.open(built / f"haunted_{s}.png").getchannel("A").tobytes() if a > 128) for s in STAGES]
    assert areas[0] < areas[2] < areas[4], areas


# ---- 크리스마스 벽돌집 (루돌프·산타) ----
def _rgba(im):
    b = im.convert("RGBA").tobytes()
    return [tuple(b[k:k + 4]) for k in range(0, len(b), 4)]


@pytest.mark.parametrize("stage", STAGES)
def test_xmas_door_fits_rudolph_and_santa(built, stage):
    """루돌프(넓은 귀)는 문을 고양이처럼 (±30 %) 채운다. 산타는 몸 배율 1.65로 커져서 (사용자 요청 "1.5배만") 문을 꽉 채운다 —
    고양이보다 넓지만 1.6배는 넘지 않는다 (문 그림은 그대로라 산타에겐 아늑하게 꼭 맞는 문)."""
    door = _door(built, "xmas", stage)
    cat_fill = _design_cat_fill(built, stage)
    rudolph, santa = (draw_house.door_pet_size(stage) * _body_width(p, stage) / door["w"] for p in ("rudolph", "santa"))
    assert abs(rudolph / cat_fill - 1) < 0.3, (stage, rudolph, cat_fill)
    assert 1.0 <= santa / cat_fill < 1.6, (stage, santa, cat_fill)


def test_xmas_house_is_red_brick_with_snow_and_warm_windows(built):
    for stage in STAGES:
        art = Image.open(built / f"xmas_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] == 255]
        brick = sum(1 for r, g, b, _ in px if r > 180 and 70 < g < 130 and 60 < b < 120)
        snow = sum(1 for r, g, b, _ in px if r > 240 and g > 240 and b > 240)
        warm = sum(1 for r, g, b, _ in px if r > 245 and 190 < g < 245 and b < 200)
        assert brick > 100 and snow > 0.2 * len(px) and warm > 8, (stage, brick, snow, warm, len(px))


def test_xmas_smoke_point_sits_on_the_chimney(built):
    """<art>.json "smoke": 굴뚝 입구 (불투명 굴뚝 바로 위) — 앱이 xmas_smoke.png를 여기서 피워 올린다."""
    puff = Image.open(built / "xmas_smoke.png")
    assert puff.size == (32, 32) and puff.mode == "RGBA"
    dark = [p for p in _rgba(puff) if p[3] > 200 and max(p[:3]) < 170]
    assert len(dark) > 150  # 짙은 회색 연기
    for stage in STAGES:
        meta = json.loads((built / f"xmas_{stage}.json").read_text())
        sx, sy = meta["smoke"]["x"], meta["smoke"]["y"]
        art = Image.open(built / f"xmas_{stage}.png").getchannel("A")
        assert 4 <= sy <= 60 and 60 <= sx <= 120, (stage, sx, sy)
        assert art.getpixel((round(sx), round(sy) + 6)) == 255  # 바로 아래가 굴뚝
    for kind in ("house", "haunted"):
        assert "smoke" not in json.loads((built / f"{kind}_teenager.json").read_text())


# ---- 🏰 호그와트 성 (해리·헤르미온느·해그리드) · 🏚️ 쓰러져 가는 나무집 (볼드모트·디멘터) ----
@pytest.mark.parametrize("stage", STAGES)
def test_castle_door_fits_harry_hermione_and_hagrid(built, stage):
    """성 문은 셋의 몸 폭에 맞춘다: 덩치 큰 해그리드도 고양이보다 30 % 넘게 넘치지 않고, 작은 해리도 고양이의 0.6배는 채운다."""
    door = _door(built, "castle", stage)
    cat_fill = _design_cat_fill(built, stage)
    for pet in ("harry", "hermione", "hagrid"):
        fill = draw_house.door_pet_size(stage) * _body_width(pet, stage) / door["w"]
        assert 0.6 <= fill / cat_fill <= 1.3, (pet, stage, fill, cat_fill)


@pytest.mark.parametrize("stage", STAGES)
def test_shack_door_fits_voldemort_and_the_dementor(built, stage):
    """나무집 문은 볼드모트·디멘터 몸 폭 (평균)에 맞춘다 (±30 %)."""
    door = _door(built, "shack", stage)
    cat_fill = _design_cat_fill(built, stage)
    for pet in ("voldemort", "dementor"):
        fill = draw_house.door_pet_size(stage) * _body_width(pet, stage) / door["w"]
        assert abs(fill / cat_fill - 1) < 0.3, (pet, stage, fill, cat_fill)


def test_castle_has_stone_walls_blue_spires_and_lit_windows(built):
    """성: 연보랏빛 돌 벽, 파란 뾰족 지붕, 노란 불빛 창 — 단계가 클수록 첨탑이 많고 높다."""
    tips = []
    for stage in STAGES:
        art = Image.open(built / f"castle_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] == 255]
        stone = sum(1 for r, g, b, _ in px if r > 160 and g > 155 and b > 185 and b >= r)
        spire = sum(1 for r, g, b, _ in px if b > 150 and r < 130 and g < 140)
        warm = sum(1 for r, g, b, _ in px if r > 230 and 160 < g < 245 and b < 160)
        assert stone > 0.15 * len(px) and spire > 0.1 * len(px) and warm > 6, (stage, stone, spire, warm, len(px))
        tips.append(len(draw_house.CASTLE_PLAN[stage]["towers"]))
    assert tips == sorted(tips) and tips[0] >= 3 and tips[-1] >= 5, tips


def test_shack_is_crooked_grey_brown_wood_with_a_broken_window(built):
    """나무집: 회갈색 판자가 많고, 창은 깨져 어두운 구멍이 뚫림 (초록빛 유리 사이), 벽은 기울어 있다."""
    for stage in STAGES:
        art = Image.open(built / f"shack_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] == 255]
        wood = sum(1 for r, g, b, _ in px if 130 < r < 200 and 100 < g < 160 and 80 < b < 140 and r > g > b)
        assert wood > 0.25 * len(px), (stage, wood, len(px))
        x0, y0, x1, y1 = draw_house.SHACK_PLAN[stage]["window"]
        win = [art.getpixel((x, y)) for x in range(x0, x1) for y in range(y0, y1)]
        dark = sum(1 for r, g, b, a in win if a == 255 and r + g + b < 200)
        glass = sum(1 for r, g, b, a in win if a == 255 and g > r + 15)
        assert dark > 8 and glass > 8, (stage, dark, glass)
        assert draw_house.SHACK_PLAN[stage]["lean"] > 0


def test_wizard_houses_have_no_smoke_point(built):
    for kind in ("castle", "shack", "charger", "cave", "modern", "igloo", "neon", "icecastle"):
        assert "smoke" not in json.loads((built / f"{kind}_teenager.json").read_text())


# ---- ⚡ 충전 스테이션 (무쇠인간) · 🪨 돌 동굴 (디멘터) ----
@pytest.mark.parametrize("stage", STAGES)
def test_charger_door_fits_musoe(built, stage):
    """충전 스테이션 문은 무쇠인간 몸 폭에 맞춘다 — 고양이가 보통 집 문을 채우듯 (±15 %)."""
    door = _door(built, "charger", stage)
    fill = draw_house.door_pet_size(stage) * _body_width("musoe", stage) / door["w"]
    cat_fill = _design_cat_fill(built, stage)
    assert abs(fill / cat_fill - 1) < 0.15, (stage, fill, cat_fill)


@pytest.mark.parametrize("stage", STAGES)
def test_cave_door_fits_the_dementor(built, stage):
    """동굴 입구는 디멘터 몸 폭에 맞춘다 — 고양이가 보통 집 문을 채우듯 (±15 %)."""
    door = _door(built, "cave", stage)
    fill = draw_house.door_pet_size(stage) * _body_width("dementor", stage) / door["w"]
    cat_fill = _design_cat_fill(built, stage)
    assert abs(fill / cat_fill - 1) < 0.15, (stage, fill, cat_fill)


def test_charger_is_metallic_with_a_bright_glow_and_lightning(built):
    """충전 스테이션: 은회색 금속 몸통이 많고, 밝은 하늘빛 불빛(문 테두리)과 번개 노랑(⚡ 문장), 초록 배터리 칸이 있다."""
    for stage in STAGES:
        art = Image.open(built / f"charger_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] == 255]
        metal = sum(1 for r, g, b, _ in px if 150 < r < 235 and abs(r - g) < 18 and b >= g - 4 and b - r < 40)
        glow = sum(1 for r, g, b, _ in px if b > 230 and g > 200 and r < 200)
        bolt = sum(1 for r, g, b, _ in px if r > 235 and g > 190 and b < 110)
        green = sum(1 for r, g, b, _ in px if g > 180 and g > r + 50 and g > b + 40)
        assert metal > 0.3 * len(px) and glow > 15 and bolt > 10 and green > 6, (stage, metal, glow, bolt, green, len(px))


def test_cave_is_grey_stone_with_a_dark_mouth(built):
    """동굴: 회색 각진 바위가 많고 (무채색), 입구 안은 어둡고 (안쪽 깊은 곳만 은은한 찬빛), 이끼 초록이 조금 있다."""
    for stage in STAGES:
        art = Image.open(built / f"cave_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] == 255]
        stone = sum(1 for r, g, b, _ in px if 110 < r < 210 and max(r, g, b) - min(r, g, b) < 24)
        moss = sum(1 for r, g, b, _ in px if g > r + 15 and g > b + 15)
        assert stone > 0.4 * len(px) and moss > 10, (stage, stone, moss, len(px))
        d = _door(built, "cave", stage)
        mouth = [art.getpixel((x, y)) for x in range(d["x"] + 6, d["x"] + d["w"] - 6) for y in range(d["y"] + 8, d["y"] + d["h"] - 12)]
        dark = sum(1 for r, g, b, a in mouth if a == 255 and r + g + b < 300)
        assert dark > 0.7 * len(mouth), (stage, dark, len(mouth))  # 종유석·물방울 몫만 빼고


def test_cave_is_a_jagged_lopsided_crag(built):
    """동굴은 동글동글한 언덕이 아니라 한쪽으로 치우친 뾰족 바위산 — 꼭대기가 가운데서 한참 비껴 있고 좌우 윤곽이 다르다."""
    for stage in STAGES:
        art = Image.open(built / f"cave_{stage}.png").convert("RGBA")
        x0, _, x1, _ = art.getbbox()
        tops = {x: next((y for y in range(art.height) if art.getpixel((x, y))[3] > 128), art.height) for x in range(x0, x1)}
        peak = min(tops, key=tops.get)
        assert abs(peak - (x0 + x1) / 2) > 0.12 * (x1 - x0), (stage, peak, x0, x1)
        mid = (x0 + x1) // 2
        diff = sum(abs(tops[mid - i] - tops[min(mid + i, x1 - 1)]) for i in range(1, (x1 - x0) // 2)) / ((x1 - x0) // 2)
        assert diff > 0.05 * (x1 - x0), (stage, diff)


# ---- 🖤 검은 모던 하우스 (박쥐인간) ----
@pytest.mark.parametrize("stage", STAGES)
def test_modern_door_fits_the_bat(built, stage):
    """모던 하우스 문은 박쥐인간 몸 폭에 맞춘다 — 고양이가 보통 집 문을 채우듯 (±15 %)."""
    door = _door(built, "modern", stage)
    fill = draw_house.door_pet_size(stage) * _body_width("bat", stage) / door["w"]
    cat_fill = _design_cat_fill(built, stage)
    assert abs(fill / cat_fill - 1) < 0.15, (stage, fill, cat_fill)


def test_modern_house_is_black_with_bright_glass(built):
    """모던 하우스: 무광 검정·숯빛 벽이 대부분이고, 통유리 창이 밝게 빛나며 (호박빛), 가는 은빛 테가 있다."""
    for stage in STAGES:
        art = Image.open(built / f"modern_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] == 255]
        dark = sum(1 for r, g, b, _ in px if max(r, g, b) < 90)
        glow = sum(1 for r, g, b, _ in px if r > 235 and 170 < g < 240 and b < 170)
        trim = sum(1 for r, g, b, _ in px if min(r, g, b) > 170 and max(r, g, b) - min(r, g, b) < 30)
        assert dark > 0.45 * len(px) and glow > 0.08 * len(px) and trim > 20, (stage, dark, glow, trim, len(px))


# ---- 🧊 이글루 (펭귄) ----
@pytest.mark.parametrize("stage", STAGES)
def test_igloo_door_fits_the_penguin(built, stage):
    """이글루 입구는 펭귄 몸 폭에 맞춘다 — 고양이가 보통 집 문을 채우듯 (±15 %)."""
    door = _door(built, "igloo", stage)
    fill = draw_house.door_pet_size(stage) * _body_width("penguin", stage) / door["w"]
    cat_fill = _design_cat_fill(built, stage)
    assert abs(fill / cat_fill - 1) < 0.15, (stage, fill, cat_fill)


def test_igloo_is_a_white_ice_block_dome(built):
    """이글루: 하얀·연하늘 얼음 벽돌이 대부분이고 (벽돌 줄눈은 하늘빛), 위가 둥근 반구 — 폭이 높이보다 넓다."""
    for stage in STAGES:
        art = Image.open(built / f"igloo_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] == 255]
        ice = sum(1 for r, g, b, _ in px if r > 205 and g > 220 and b > 235)
        seam = sum(1 for r, g, b, _ in px if b > 200 and b > r + 25 and g > r + 5)
        assert ice > 0.4 * len(px) and seam > 20, (stage, ice, seam, len(px))
        x0, y0, x1, y1 = art.getbbox()
        assert (x1 - x0) > 1.3 * (y1 - y0), (stage, art.getbbox())


# ---- ❄️ 얼음성 (눈사람) ----
@pytest.mark.parametrize("stage", STAGES)
def test_icecastle_door_fits_the_snowman(built, stage):
    """얼음성 문은 눈사람 몸 폭에 맞춘다 — 고양이가 보통 집 문을 채우듯 (±15 %)."""
    door = _door(built, "icecastle", stage)
    fill = draw_house.door_pet_size(stage) * _body_width("snowman", stage) / door["w"]
    cat_fill = _design_cat_fill(built, stage)
    assert abs(fill / cat_fill - 1) < 0.15, (stage, fill, cat_fill)


def test_icecastle_is_pale_ice_with_deep_blue_spires(built):
    """얼음성: 연하늘·하양 얼음 벽이 넓고, 더 짙은 얼음 파랑 고깔 지붕이 있으며, 위로 솟은 첨탑 (높이가 폭의 0.8배 넘게) —
    둥근 이글루(폭 > 1.3 × 높이)와 다르다. 따뜻한 노란 불빛 창(호그와트 성)은 없다."""
    for stage in STAGES:
        art = Image.open(built / f"icecastle_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] == 255]
        ice = sum(1 for r, g, b, _ in px if r > 190 and g > 215 and b > 235)
        spire = sum(1 for r, g, b, _ in px if b > 180 and b > r + 60 and g > r + 20)
        warm = sum(1 for r, g, b, _ in px if r > 230 and 160 < g < 245 and b < 160)
        assert ice > 0.2 * len(px) and spire > 0.12 * len(px) and warm == 0, (stage, ice, spire, warm, len(px))
        x0, y0, x1, y1 = art.getbbox()
        assert (y1 - y0) > 0.8 * (x1 - x0), (stage, art.getbbox())


@pytest.mark.parametrize("stage", STAGES)
def test_white_snowman_stands_out_in_the_icecastle_gate(built, stage):
    """하얀 눈사람이 문 안 (짙은 얼음 파랑) 에서 또렷이 보인다 — 문 안 배경은 어둡고, 눈사람 몸은 밝다."""
    art = Image.open(built / f"icecastle_{stage}.png").convert("RGBA")
    d = _door(built, "icecastle", stage)
    inside = [art.getpixel((x, y)) for x in range(d["x"] + 6, d["x"] + d["w"] - 6) for y in range(d["y"] + d["w"] // 2, d["y"] + d["h"] - 10)]
    dark = sum(1 for r, g, b, a in inside if a == 255 and r + g + b < 360 and b > r)
    assert dark > 0.7 * len(inside), (stage, dark, len(inside))


# ---- 💡 네온 집 (흐물이) ----
@pytest.mark.parametrize("stage", STAGES)
def test_neon_door_fits_heumul(built, stage):
    """네온 집 문은 흐물이 몸 폭에 맞춘다 — 고양이가 보통 집 문을 채우듯 (±15 %)."""
    door = _door(built, "neon", stage)
    fill = draw_house.door_pet_size(stage) * _body_width("heumul", stage) / door["w"]
    cat_fill = _design_cat_fill(built, stage)
    assert abs(fill / cat_fill - 1) < 0.15, (stage, fill, cat_fill)


def test_neon_house_is_glowing_tubes_on_a_dark_board(built):
    """네온 집: 어두운 간판 판이 넓고, 그 위에 분홍·하늘·노랑·초록 야광 선이 빛난다 (선이 주인공)."""
    for stage in STAGES:
        art = Image.open(built / f"neon_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] == 255]
        board = sum(1 for r, g, b, _ in px if r + g + b < 180)
        pink = sum(1 for r, g, b, _ in px if r > 230 and b > 150 and g < 150)
        cyan = sum(1 for r, g, b, _ in px if b > 230 and g > 200 and r < 140)
        yellow = sum(1 for r, g, b, _ in px if r > 230 and g > 220 and b < 140)
        green = sum(1 for r, g, b, _ in px if g > 230 and r < 170 and b < 190)
        assert board > 0.3 * len(px), (stage, board, len(px))
        assert min(pink, cyan, yellow, green) > 8, (stage, pink, cyan, yellow, green)


# ---- 🕸️ 거미줄 해먹 (거미인간) — 문 대신 해먹: 펫은 json "lie" 자리에 누워(회전) 보인다 ----
def _lie(out, stage):
    return json.loads((out / f"hammock_{stage}.json").read_text())["lie"]


def _lying_spider(out, stage, clip=True):
    """앱처럼 거미인간 sit_front를 해먹 lie 자리에 눕힌 128 레이어."""
    size = draw_house.door_pet_size(stage, draw_house.body_scale("spider", stage))
    return draw_house.pet_lying(draw_house.sit_frame("spider", stage), _lie(out, stage), _door(out, "hammock", stage), size, clip=clip)


@pytest.mark.parametrize("stage", STAGES)
def test_hammock_files_door_and_lie_point(built, stage):
    """해먹도 단계마다 그림·앞 레이어·json — 문 사각형은 바닥(122)에 닿고 (백엔드는 문 가운데 x만 씀),
    lie는 문 안의 누울 자리 {x, y}와 비스듬히 누운 각도 (CSS 시계 방향 도, 머리가 왼쪽 위로)."""
    for out in (built, ROOT / "ui" / "house"):
        for name in (f"hammock_{stage}.png", f"hammock_{stage}_front.png"):
            im = Image.open(out / name)
            assert im.size == (FRAME, FRAME) and im.mode == "RGBA", name
    art = Image.open(built / f"hammock_{stage}.png")
    assert art.getpixel((0, 0))[3] == 0
    x0, y0, x1, y1 = art.getchannel("A").getbbox()
    assert x0 >= 1 and y0 >= 1 and x1 <= FRAME - 1 and 121 <= y1 <= FRAME
    door = _door(built, "hammock", stage)
    assert door["x"] >= 1 and door["y"] >= 1 and door["x"] + door["w"] <= FRAME - 1 and door["y"] + door["h"] == 122
    assert abs(door["x"] + door["w"] / 2 - 64) < 8
    lie = _lie(built, stage)
    assert set(lie) == {"x", "y", "angle"}
    assert door["x"] < lie["x"] < door["x"] + door["w"] and door["y"] < lie["y"] < 122
    assert -95 < lie["angle"] < -60, lie


@pytest.mark.parametrize("stage", STAGES)
def test_spider_lies_in_the_hammock_without_clipping(built, stage):
    """누운 거미인간은 옆으로 길고 (폭 > 1.2 × 높이 — 아기는 머리가 커서 덜 길다), 문 사각형(앱의 잘라내기) 안에 통째로 든다."""
    whole = _lying_spider(built, stage, clip=False)
    x0, y0, x1, y1 = whole.getchannel("A").getbbox()
    assert (x1 - x0) > 1.2 * (y1 - y0), (stage, (x0, y0, x1, y1))
    door = _door(built, "hammock", stage)
    assert door["x"] <= x0 and x1 <= door["x"] + door["w"] and door["y"] <= y0 and y1 <= door["y"] + door["h"], (stage, (x0, y0, x1, y1), door)
    clipped = _lying_spider(built, stage)
    assert clipped.tobytes() == whole.tobytes()


@pytest.mark.parametrize("stage", STAGES)
def test_hammock_front_web_wraps_the_body_but_not_the_face(built, stage):
    """앞 레이어 거미줄이 누운 몸 아래쪽을 가로질러 덮고 (해먹 안에 누운 것처럼), 위쪽 (얼굴) 은 거의 열려 있다."""
    pet = _lying_spider(built, stage).getchannel("A")
    front = Image.open(built / f"hammock_{stage}_front.png").getchannel("A")
    x0, y0, x1, y1 = pet.getbbox()
    mid = (y0 + y1) / 2
    top = [(x, y) for y in range(y0, round(mid)) for x in range(x0, x1) if pet.getpixel((x, y)) > 128]
    low = [(x, y) for y in range(round(mid), y1) for x in range(x0, x1) if pet.getpixel((x, y)) > 128]
    cover = lambda pts: sum(1 for p in pts if front.getpixel(p) > 128) / len(pts)
    assert cover(top) < 0.12, (stage, cover(top))
    assert 0.15 < cover(low) < 0.85, (stage, cover(low))


def test_hammock_is_a_silvery_web_slung_between_two_anchors(built):
    """은빛 거미줄 (밝고 살짝 푸른 은회색 실·그물) 이 넉넉하고, 양 끝 기둥이 바닥까지 서 있으며, 해먹 가운데가 아래로 처진다."""
    for stage in STAGES:
        art = Image.open(built / f"hammock_{stage}.png").convert("RGBA")
        px = [p for p in _rgba(art) if p[3] > 200]
        silver = sum(1 for r, g, b, _ in px if min(r, g, b) > 150 and b >= r and max(r, g, b) - min(r, g, b) < 45)
        assert silver > 0.15 * len(px), (stage, silver, len(px))
        a = art.getchannel("A")
        x0, _, x1, _ = a.getbbox()
        # 양 끝 기둥: 바닥 근처와 해먹 높이 모두 불투명
        for xs in (range(x0, x0 + 12), range(x1 - 12, x1)):
            for y in (FRAME - 12, 70):
                assert any(a.getpixel((x, y)) > 200 for x in xs), (stage, xs, y)
        # 처짐: 해먹 아래 끝은 가운데가 기둥 근처보다 한참 낮다
        bottom = lambda x: max(y for y in range(30, FRAME - 16) if a.getpixel((x, y)) > 128)
        assert bottom(64) > bottom(x0 + 18) + 10 or bottom(64) > 90, stage


def test_baby_hammock_spider_is_readable(built):
    """아기 해먹 (화면 128 × 0.55 ≈ 70 px) 에서도 누운 거미인간이 넉넉히 보인다 — 화면 폭의 1/4 넘게, 빨간 옷이 또렷이."""
    art, front = (Image.open(built / f"hammock_baby{s}.png").convert("RGBA") for s in ("", "_front"))
    pet = _lying_spider(built, "baby")
    comp = art.copy()
    comp.alpha_composite(pet)
    comp.alpha_composite(front)
    x0, _, x1, _ = pet.getbbox()
    assert (x1 - x0) * draw_house.HOUSE_SCALE["baby"] > 70 / 4
    red = sum(1 for r, g, b, a in _rgba(comp) if a == 255 and r > 180 and g < 90 and b < 90)
    assert red > 80, red
