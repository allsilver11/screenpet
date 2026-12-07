"""얼음공주 시트 검사: 줄 순서 (필수 21 + climb·slide·lookup + cast)·모든 칸 여백·바닥선·pet.json (frost_wand, 빙수, 짧은 영어 말, 꼬마 키, 보통 집)·
생김새 (은빛 라일락 단발 + 높은 쌍둥이 머리 방울, 눈꽃 수정 티아라, 하늘색 퐁신한 짧은 드레스 + 흰 눈꽃 단, 흰 털 목깃, 파란 벙어리장갑, 얼음 지팡이,
목도리 없음, 옆모습은 오른쪽)·주문 칸 지팡이 끝 눈꽃·뒷모습은 머리가 팔 위·저장소 그림과 같음."""
import json
from pathlib import Path

import numpy as np
import pytest

import draw_iceprincess as di
import draw_pets
import draw_wizard as wz
from conftest import anim_names as names, assert_eat_has_no_bowl, assert_folder_matches_shipped, assert_frames_inside_cell, assert_roll_fits_circle, cell
from sprite_spec import ANIMS, STAGES, sheet_128

ROOT = Path(__file__).resolve().parent.parent
SHIPPED = ROOT / "ui" / "pets" / "iceprincess"
STANDING = ("walk", "idle", "look", "sit_front", "wave", "tilt", "heart", "tickle", "hungry", "eat", "level_up", "sleep", "annoyed", "cast")


@pytest.fixture(scope="module")
def out(tmp_path_factory):
    """얼음공주만 임시 폴더에 그림 (한 번)."""
    root = tmp_path_factory.mktemp("pets")
    with pytest.MonkeyPatch.context() as mp:
        mp.setattr(draw_pets, "SPECIES", {"iceprincess": di.ICE})
        draw_pets.build(root)
    return root


def frame(out, st, anim, i):
    """그 단계·동작·칸 (128 칸)."""
    return cell(sheet_128(out / "iceprincess" / f"sheet_{st}.png"), names(di.ICE).index(anim), i)


def near(im, col, tol=40):
    """이 색에 가까운 불투명 픽셀 마스크."""
    a = np.asarray(im.convert("RGBA")).astype(int)
    return (np.abs(a[..., :3] - np.array(col)).sum(axis=2) < tol) & (a[..., 3] > 200)


def test_registered_with_climb_and_the_wand_cast():
    assert draw_pets.SPECIES["iceprincess"] is di.ICE
    assert names(di.ICE) == [a for a, *_ in ANIMS] + ["climb", "slide", "lookup", "cast"]


def test_every_frame_is_drawn_inside_the_cell(out):
    assert_frames_inside_cell(out / "iceprincess", di.ICE, STAGES, grounded=STANDING)
    assert_roll_fits_circle(out / "iceprincess", di.ICE, STAGES, slack=2)
    for st in STAGES:
        assert_eat_has_no_bowl(out / "iceprincess" / f"sheet_{st}.png", di.ICE)


def test_manifest_is_a_frost_wand_princess_who_loves_shaved_ice(out):
    m = json.loads((out / "iceprincess" / "pet.json").read_text(encoding="utf-8"))
    assert m["name"] == "얼음공주"
    assert m["favorite_food"] == {"emoji": "🍧", "name": "빙수"}
    assert m["frost_wand"] is True and m["house"] == "icecastle" and m["personality"] == "friendly"
    assert "spells" not in m and "broom_rider" not in m and "juggler" not in m and "hugger" not in m
    for key in ("chatter", "tickle", "grumpy", "frosty"):
        assert m["speech"][key] and all(len(s) <= 20 and s.isascii() for s in m["speech"][key]), key
    assert m["stage_size"] == dict.fromkeys(STAGES, di.SIZE) and di.SIZE == 0.85
    assert m["frame_sizes"] == {"adult": 256}


@pytest.mark.parametrize("st", STAGES)
def test_lilac_bob_with_twin_buns_tiara_puffy_blue_dress_fluffy_collar_mittens(out, st):
    im = frame(out, st, "sit_front", 0)
    hair = np.nonzero(near(im, di.HAIR, 30))
    assert hair[0].size > 150, st  # 은빛 라일락 머리
    top = hair[0].min()
    xs = hair[1][hair[0] < top + 8]
    assert (xs < 58).any() and (xs > 70).any() and not ((xs > 60) & (xs < 68)).any(), st  # 꼭대기엔 머리 방울 둘 (가운데는 비어 있음)
    assert near(im, di.CRYSTAL, 40).sum() > 8, st  # 눈꽃 수정 티아라
    assert near(im, di.DRESS, 30).sum() > 150, st  # 하늘색 드레스
    assert near(im, di.FUR, 16).sum() > 20, st  # 흰 털 목깃·눈꽃 단
    assert near(im, di.MITTEN, 30).sum() > 10, st  # 벙어리장갑
    assert near(im, wz.SCARF_GOLD, 40).sum() == 0 and near(im, wz.SCARF, 40).sum() == 0, st  # 목도리 없음
    boots = near(im, di.BOOT, 30)[108:127]
    xs = np.nonzero(boots)[1]
    assert (xs < 64).sum() > 5 and (xs > 64).sum() > 5, st  # 장화 둘


@pytest.mark.parametrize("st", STAGES)
def test_side_views_face_right(out, st):
    for anim in ("walk", "idle", "cast"):
        im = frame(out, st, anim, 0)
        a = np.asarray(im.getchannel("A")) > 128
        hair = np.nonzero(near(im, di.HAIR, 30))[1]  # 단발 뒤통수는 뒤쪽 (왼쪽)
        assert hair.size and hair.mean() < np.nonzero(a)[1].mean() - 3, (st, anim)


@pytest.mark.parametrize("st", STAGES)
def test_the_cast_waves_an_ice_wand_with_a_snowflake_tip(out, st):
    sparkle = [near(frame(out, st, "cast", i), di.CRYSTAL, 40).sum() + near(frame(out, st, "cast", i), di.CRYSTAL_HI, 16).sum() for i in range(3)]
    assert sparkle[2] > sparkle[0] + 20, sparkle  # 쭉 뻗은 칸에 눈꽃 반짝이 더


def test_the_build_reproduces_the_committed_iceprincess(out):
    assert_folder_matches_shipped(out / "iceprincess", SHIPPED)


def test_back_view_head_covers_the_arms_and_mittens(monkeypatch):
    """뒷모습 (벽 타기·미끄러지기): 모든 단계에서 머리가 맨 나중 (팔·장갑·목깃보다 위)."""
    seen = []
    real = wz.dp.compose
    monkeypatch.setattr(wz.dp, "compose", lambda parts, *a, **k: (seen.append(list(parts)), real(parts, *a, **k))[1])
    wz._LOOK["cur"] = di.ICE_LOOK
    try:
        for st in STAGES:
            with draw_pets.stage(st):
                for r in ((1.0, 1.0), (1.0, 0.2), (0.2, 1.0)):
                    wz.wizard_back(r)
                    parts = seen.pop()
                    assert parts[-1].base == di.ICE_LOOK.skin, (st, "머리가 맨 나중 (팔보다 위)")
                    assert all(p.base != di.ICE_LOOK.skin for p in parts[:-1]), st
    finally:
        wz._LOOK.pop("cur", None)
