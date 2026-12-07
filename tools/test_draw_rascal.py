"""말썽이 시트 검사: 줄 순서 (필수 21 + climb·slide·lookup + 😜 장난 + sneak·poke·toss·laugh)·모든 칸 여백·바닥선·
pet.json (prankster, 크리스마스 집, 피자, 짧은 영어 말, 꼬마 키)·생김새 (초록·빨강 털모자에 빨간 방울, 짙은 갈색 머리, 주황 후드티, 파란 반바지,
빨간 운동화, 코 반창고, 목도리·지팡이 없음, 옆모습은 오른쪽)·폭탄 던지기 그림·뒷모습은 머리가 팔 위 (말썽이와 같은 몸을 쓰는 마법사 모두)·
저장소 그림과 같음."""
import json
from pathlib import Path

import numpy as np
import pytest

import draw_harry
import draw_hagrid
import draw_hermione
import draw_pets
import draw_rascal as dr
import draw_voldemort
import draw_wizard as wz
from conftest import anim_names as names, assert_eat_has_no_bowl, assert_folder_matches_shipped, assert_frames_inside_cell, assert_roll_fits_circle, cell
from sprite_spec import ANIMS, OPTIONAL_ANIMS, STAGES, sheet_128

ROOT = Path(__file__).resolve().parent.parent
SHIPPED = ROOT / "ui" / "pets" / "rascal"
STANDING = ("walk", "idle", "look", "sit_front", "wave", "tilt", "heart", "tickle", "hungry", "eat", "level_up", "sleep", "annoyed", "sneak",
            "poke", "toss", "laugh", "trip", "sling")


@pytest.fixture(scope="module")
def out(tmp_path_factory):
    """말썽이만 임시 폴더에 그림 (한 번)."""
    root = tmp_path_factory.mktemp("pets")
    with pytest.MonkeyPatch.context() as mp:
        mp.setattr(draw_pets, "SPECIES", {"rascal": dr.RASCAL})
        draw_pets.build(root)
    return root


def frame(out, st, anim, i):
    """그 단계·동작·칸 (128 칸)."""
    return cell(sheet_128(out / "rascal" / f"sheet_{st}.png"), names(dr.RASCAL).index(anim), i)


def near(im, col, tol=40):
    """이 색에 가까운 불투명 픽셀 마스크."""
    a = np.asarray(im.convert("RGBA")).astype(int)
    return (np.abs(a[..., :3] - np.array(col)).sum(axis=2) < tol) & (a[..., 3] > 200)


def test_registered_with_climb_and_the_rascal_rows_at_the_end():
    assert draw_pets.SPECIES["rascal"] is dr.RASCAL
    assert [o[0] for o in OPTIONAL_ANIMS[-6:]] == dr.RASCAL_ANIMS == ["sneak", "poke", "toss", "laugh", "trip", "sling"]  # 맨 끝에 이어 붙인다
    assert names(dr.RASCAL) == [a for a, *_ in ANIMS] + ["climb", "slide", "lookup"] + wz.PRANK_ANIMS + dr.RASCAL_ANIMS
    assert [o[1:] for o in OPTIONAL_ANIMS[-6:]] == [(4, 6, True, False), (2, 4, False, False), (3, 4, False, False), (2, 5, True, False),
                                                    (2, 4, False, False), (3, 4, False, True)]  # 🦶 trip 한 번 · 💥 sling 앞모습 한 번


def test_every_frame_is_drawn_inside_the_cell(out):
    assert_frames_inside_cell(out / "rascal", dr.RASCAL, STAGES, grounded=STANDING)
    assert_roll_fits_circle(out / "rascal", dr.RASCAL, STAGES, slack=2)
    for st in STAGES:
        assert_eat_has_no_bowl(out / "rascal" / f"sheet_{st}.png", dr.RASCAL)


def test_manifest_is_a_christmas_prankster_who_loves_pizza(out):
    m = json.loads((out / "rascal" / "pet.json").read_text(encoding="utf-8"))
    assert m["name"] == "말썽이"
    assert m["favorite_food"] == {"emoji": "🍕", "name": "피자"}
    assert m["prankster"] is True and m["house"] == "xmas" and m["personality"] == "playful"
    assert m["juggler"] is True and m["pranks"] == ["hoist", "hide"] and "spells" not in m and "broom_rider" not in m
    for key in ("chatter", "heads_up", "hehe", "bonk", "catch_me", "oops", "gotcha", "kick"):
        assert m["speech"][key] and all(len(s) <= 20 and s.isascii() for s in m["speech"][key]), key
    assert "bonk!" in m["speech"]["bonk"] and "catch me!" in m["speech"]["catch_me"]
    assert m["stage_size"] == dict.fromkeys(STAGES, dr.SIZE) and dr.SIZE == 0.85
    assert m["frame_sizes"] == {"adult": 256}


@pytest.mark.parametrize("st", STAGES)
def test_beanie_with_pompom_brown_hair_orange_hoodie_blue_shorts_red_sneakers(out, st):
    im = frame(out, st, "sit_front", 0)
    assert near(im, dr.BEANIE, 30).sum() > 150, st  # 초록 털모자
    cuff = np.nonzero(near(im, dr.CUFF, 40))
    assert cuff[0].size > 80, st  # 빨간 단·줄·방울
    beanie_top = np.nonzero(near(im, dr.BEANIE, 30))[0].min()
    assert cuff[0].min() < beanie_top, st  # 방울이 꼭대기에
    assert near(im, dr.HAIR, 24).sum() > 10, st  # 단 아래 삐죽 머리
    assert near(im, dr.HOODIE, 30).sum() > 150, st
    assert near(im, dr.SHORTS, 30).sum() > 8, st  # 후드티 아래 반바지
    assert near(im, dr.SKIN, 20)[100:126].sum() > 10, st  # 무릎 아래 맨다리
    assert near(im, dr.BANDAID, 30).sum() + near(im, dr.GAUZE, 20).sum() > 3, st  # 코 반창고
    assert near(im, wz.SCARF_GOLD, 40).sum() == 0, st  # 목도리 없음
    shoes = near(im, dr.SNEAKER, 40)[108:127]
    xs = np.nonzero(shoes)[1]
    assert (xs < 64).sum() > 5 and (xs > 64).sum() > 5, st  # 운동화 둘


@pytest.mark.parametrize("st", STAGES)
def test_side_views_face_right(out, st):
    for anim in ("walk", "idle", "sneak", "poke", "toss", "trip"):
        im = frame(out, st, anim, 0)
        a = np.asarray(im.getchannel("A")) > 128
        nape = np.nonzero(near(im, dr.HAIR, 24))[1]  # 털모자 아래 뒤통수·목덜미 머리는 뒤쪽 (왼쪽)
        assert nape.size and nape.mean() < np.nonzero(a)[1].mean() - 6, (st, anim)


@pytest.mark.parametrize("st", STAGES)
def test_the_bomb_comes_out_of_the_hoodie_and_leaves_the_hand(out, st):
    bombs = [near(frame(out, st, "toss", i), dr.BOMB, 30).sum() for i in range(3)]
    # 꺼내고 젖힌 칸엔 손에 폭탄, 던진 칸엔 없음 (폭탄은 앱 덮개 창으로) — 까만 눈동자는 세 칸 모두에 있음
    assert bombs[0] > bombs[2] + 50 and bombs[1] > bombs[2] + 50, bombs
    assert near(frame(out, st, "toss", 1), dr.SPARK, 50).sum() > 0  # 심지 불꽃


def test_the_build_reproduces_the_committed_rascal(out):
    assert_folder_matches_shipped(out / "rascal", SHIPPED)


@pytest.mark.parametrize("look", [dr.RASCAL_LOOK, draw_harry.HARRY_LOOK, draw_hermione.HERMIONE_LOOK, draw_voldemort.VOLDEMORT_LOOK, draw_hagrid.HAGRID_LOOK],
                         ids=["rascal", "harry", "hermione", "voldemort", "hagrid"])
def test_back_view_head_covers_the_arms(monkeypatch, look):
    """뒷모습 (벽 타기·미끄러지기): 같은 몸을 쓰는 모든 종의 모든 단계에서 머리가 맨 나중 (팔·새총보다 위)."""
    seen = []
    real = wz.dp.compose
    monkeypatch.setattr(wz.dp, "compose", lambda parts, *a, **k: (seen.append(list(parts)), real(parts, *a, **k))[1])
    wz._LOOK["cur"] = look
    try:
        for st in STAGES:
            with draw_pets.stage(st):
                for r in ((1.0, 1.0), (1.0, 0.2), (0.2, 1.0)):
                    wz.wizard_back(r)
                    parts = seen.pop()
                    assert parts[-1].base == look.skin, (st, "머리가 맨 나중 (팔보다 위)")
                    assert all(p.base != look.skin for p in parts[:-1]), st
    finally:
        wz._LOOK.pop("cur", None)



@pytest.mark.parametrize("st", STAGES)
def test_trip_sticks_the_near_foot_out_in_front(out, st):
    """🦶 발 걸기: 쭉 내민 칸은 털모자 가운데보다 운동화 끝이 서 있을 때보다 훨씬 앞 (오른쪽)."""
    def toe(im):
        return np.nonzero(near(im, dr.SNEAKER, 40)[100:])[1].max() - np.nonzero(near(im, dr.BEANIE, 30))[1].mean()
    assert toe(frame(out, st, "trip", 1)) > toe(frame(out, st, "idle", 0)) + 10, st


@pytest.mark.parametrize("st", STAGES)
def test_sling_aims_a_slingshot_at_the_screen_and_lets_go(out, st):
    """💥 새총 (앞모습): 세 칸 모두 나무 Y자 새총을 들고, 쏜 칸에만 노란 반짝 · 운동화 둘이 좌우로 (앞모습)."""
    wood = [near(frame(out, st, "sling", i), dr.WOOD, 40).sum() for i in range(3)]
    assert min(wood) > 5, wood
    spark = [near(frame(out, st, "sling", i), (255, 222, 92), 50).sum() for i in range(3)]
    assert spark[2] > 5 and spark[0] == spark[1] == 0, spark
    xs = np.nonzero(near(frame(out, st, "sling", 1), dr.SNEAKER, 40)[108:127])[1]
    assert (xs < 64).sum() > 3 and (xs > 64).sum() > 3, st
