"""빨간머리공주 시트 검사: 줄 순서 (필수 21 + climb·slide·lookup + hug)·모든 칸 여백·바닥선·pet.json (hugger, 막대사탕, 폴짝 깡총 몫, 짧은 영어 말,
꼬마 키, 보통 집)·생김새 (크고 몽글몽글한 빨간 곱슬머리 + 작은 금관 + 분홍 장미, 주근깨, 산호색 퐁신한 드레스 + 크림색 앞판·금색 띠, 갈색 장화,
지팡이·목도리 없음, 옆모습은 오른쪽)·안기 칸은 두 팔을 앞으로 + 하트·뒷모습은 머리가 팔 위·저장소 그림과 같음."""
import json
from pathlib import Path

import numpy as np
import pytest

import draw_pets
import draw_redprincess as dr
import draw_wizard as wz
from conftest import anim_names as names, assert_eat_has_no_bowl, assert_folder_matches_shipped, assert_frames_inside_cell, assert_roll_fits_circle, cell
from sprite_spec import ANIMS, STAGES, sheet_128

ROOT = Path(__file__).resolve().parent.parent
SHIPPED = ROOT / "ui" / "pets" / "redprincess"
STANDING = ("walk", "idle", "look", "sit_front", "wave", "tilt", "heart", "tickle", "hungry", "eat", "level_up", "sleep", "annoyed", "hug")


@pytest.fixture(scope="module")
def out(tmp_path_factory):
    """빨간머리공주만 임시 폴더에 그림 (한 번)."""
    root = tmp_path_factory.mktemp("pets")
    with pytest.MonkeyPatch.context() as mp:
        mp.setattr(draw_pets, "SPECIES", {"redprincess": dr.RED})
        draw_pets.build(root)
    return root


def frame(out, st, anim, i):
    """그 단계·동작·칸 (128 칸)."""
    return cell(sheet_128(out / "redprincess" / f"sheet_{st}.png"), names(dr.RED).index(anim), i)


def near(im, col, tol=40):
    """이 색에 가까운 불투명 픽셀 마스크."""
    a = np.asarray(im.convert("RGBA")).astype(int)
    return (np.abs(a[..., :3] - np.array(col)).sum(axis=2) < tol) & (a[..., 3] > 200)


def test_registered_with_climb_and_the_hug():
    assert draw_pets.SPECIES["redprincess"] is dr.RED
    assert names(dr.RED) == [a for a, *_ in ANIMS] + ["climb", "slide", "lookup", "hug"]


def test_every_frame_is_drawn_inside_the_cell(out):
    assert_frames_inside_cell(out / "redprincess", dr.RED, STAGES, grounded=STANDING)
    assert_roll_fits_circle(out / "redprincess", dr.RED, STAGES, slack=2)
    for st in STAGES:
        assert_eat_has_no_bowl(out / "redprincess" / f"sheet_{st}.png", dr.RED)


def test_manifest_is_a_bouncy_hugger_who_loves_lollipops(out):
    m = json.loads((out / "redprincess" / "pet.json").read_text(encoding="utf-8"))
    assert m["name"] == "빨간머리공주"
    assert m["favorite_food"] == {"emoji": "🍭", "name": "막대사탕"}
    assert m["hugger"] is True and m["house"] == "icecastle" and m["personality"] == "playful" and m["hop_share"] == 0.35
    assert "spells" not in m and "juggler" not in m and "frost_wand" not in m
    for key in ("chatter", "tickle", "grumpy", "hug_time"):
        assert m["speech"][key] and all(len(s) <= 20 and s.isascii() for s in m["speech"][key]), key
    assert m["stage_size"] == dict.fromkeys(STAGES, dr.SIZE) and dr.SIZE == 0.85


@pytest.mark.parametrize("st", STAGES)
def test_big_red_curls_gold_crown_rose_freckles_coral_dress_brown_boots(out, st):
    im = frame(out, st, "sit_front", 0)
    hair = np.nonzero(near(im, dr.HAIR, 30))
    assert hair[0].size > 300, st  # 크고 몽글몽글한 빨간 머리
    assert hair[1].max() - hair[1].min() > 60, st  # 얼굴보다 넓게 부풂
    crown = np.nonzero(near(im, dr.GOLD, 40))
    assert crown[0].size > 10 and crown[0].min() <= hair[0].min() + 4, st  # 머리 꼭대기 금관
    assert near(im, dr.ROSE, 40).sum() > 6, st  # 분홍 장미
    assert near(im, dr.FRECKLE, 24).sum() > 3, st  # 주근깨
    assert near(im, dr.DRESS, 30).sum() > 150, st  # 산호색 드레스
    assert near(im, dr.BODICE, 30).sum() > 10, st  # 크림색 앞판
    assert not dr.RED_LOOK.scarf and near(im, wz.SCARF_GOLD, 12).sum() < near(im, dr.GOLD, 12).sum(), st  # 목도리 없음 (금색은 금관·단뿐)
    boots = near(im, dr.BOOT, 30)[108:127]
    xs = np.nonzero(boots)[1]
    assert (xs < 64).sum() > 5 and (xs > 64).sum() > 5, st  # 장화 둘


@pytest.mark.parametrize("st", STAGES)
def test_side_views_face_right(out, st):
    for anim in ("walk", "idle", "hug"):
        im = frame(out, st, anim, 0)
        a = np.asarray(im.getchannel("A")) > 128
        hair = np.nonzero(near(im, dr.HAIR, 30))[1]  # 부푼 머리는 뒤쪽 (왼쪽)으로
        assert hair.size and hair.mean() < np.nonzero(a)[1].mean() - 3, (st, anim)


@pytest.mark.parametrize("st", STAGES)
def test_the_hug_reaches_both_arms_forward_with_a_heart(out, st):
    hug, idle = frame(out, st, "hug", 0), frame(out, st, "idle", 0)
    skin = lambda im: np.nonzero(near(im, dr.RED_LOOK.skin, 16))[1]  # noqa: E731 — 얼굴·손
    assert skin(hug).max() > skin(idle).max() + 2, st  # 두 손이 얼굴 끝보다 앞으로
    assert near(hug, dr.HEART, 40).sum() > 6, st  # 하트 퐁


def test_the_build_reproduces_the_committed_redprincess(out):
    assert_folder_matches_shipped(out / "redprincess", SHIPPED)


def test_back_view_head_covers_the_arms(monkeypatch):
    """뒷모습 (벽 타기·미끄러지기): 모든 단계에서 머리가 맨 나중 (팔보다 위)."""
    seen = []
    real = wz.dp.compose
    monkeypatch.setattr(wz.dp, "compose", lambda parts, *a, **k: (seen.append(list(parts)), real(parts, *a, **k))[1])
    wz._LOOK["cur"] = dr.RED_LOOK
    try:
        for st in STAGES:
            with draw_pets.stage(st):
                for r in ((1.0, 1.0), (1.0, 0.2), (0.2, 1.0)):
                    wz.wizard_back(r)
                    parts = seen.pop()
                    assert parts[-1].base == dr.RED_LOOK.skin, (st, "머리가 맨 나중 (팔보다 위)")
                    assert all(p.base != dr.RED_LOOK.skin for p in parts[:-1]), st
    finally:
        wz._LOOK.pop("cur", None)
