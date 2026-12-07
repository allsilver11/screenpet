"""빨간머리공주 🌹 — 어깨까지 크게 부푼 몽글몽글 구릿빛 빨간 곱슬머리, 작은 금관, 귀 위에 꽂은 장미 한 송이, 주근깨, 산호색 퐁신한 드레스
(크림색 앞판 · 금색 단), 흰 타이츠, 갈색 장화의 씩씩한 꼬마 공주 (우리만의 그림). 몸·공통 동작은 draw_wizard (로브 = 짧은 드레스 — Look.dims robe,
단 무늬 Look.trim, 지팡이 없음)를 쓰고, 여기서는 생김새·빨간머리공주만의 동작·등록만.

    python tools/draw_redprincess.py → ui/pets/redprincess/{sheet_<stage>.png ×5, pet.json} + tools/preview/{stages_redprincess,climb_redprincess,wizard_redprincess}.png
    (python tools/draw_pets.py도 함께 만든다 — draw_pets 맨 끝에서 이 모듈을 불러 SPECIES에 등록)

특기 (코어 brain_redprincess.rs): 🤗 hug — 두 팔을 앞으로 벌려 꼭 안음, 눈 ^^ + 하트 퐁 (2칸 반복). 통통 튀는 걸음은 pet.json hop_share.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import draw_pets as dp  # noqa: E402
import draw_wizard as wz  # noqa: E402
from draw_pets import C, E, L, T, Species  # noqa: E402
from sprite_spec import STAGES  # noqa: E402

HAIR = (228, 96, 46)  # 구릿빛 빨간 곱슬머리
HAIR_DARK = (184, 64, 30)  # 곱슬 결
HAIR_HI = (255, 164, 112)  # 머리 윤기
GOLD, GOLD_DARK = (246, 196, 60), (200, 146, 30)  # 작은 금관 · 금색 단
GEM = (90, 170, 230)  # 금관 가운데 파란 보석
ROSE, ROSE_DARK = (200, 30, 64), (140, 16, 40)  # 장미
LEAF = (86, 160, 70)
DRESS, DRESS_FAR = (250, 132, 108), (222, 108, 88)  # 산호색 드레스 · 먼 쪽 소매
DRESS_IN = (255, 214, 196)  # 펄럭일 때 보이는 안쪽
BODICE = (255, 232, 176)  # 크림색 앞판
TIGHTS, TIGHTS_FAR = (252, 244, 232), (226, 214, 200)  # 흰 타이츠
BOOT, BOOT_FAR = (132, 80, 46), (104, 62, 36)  # 갈색 장화
SKIN, SKIN_SHADE = (255, 224, 200), (238, 190, 164)
FRECKLE = (206, 124, 84)  # 주근깨
EYES = ((92, 70, 40), (150, 120, 70))  # 호박빛 갈색 눈
HEART = dp.HEART  # 안을 때 퐁 하트
SIZE = 0.85  # 다른 꼬마들과 같은 키


# =====================================================================
# 곱슬머리 + 금관 + 장미 (Look.hair)
# =====================================================================
def curl(x, y, r, a0=30, w=1.0):
    """동그랗게 말린 곱슬 한 올 (C자 고리)."""
    return L(dp.arc(x, y, r, r, a0, a0 + 270, 9), w)


def crown(P, hrx, dx=0.0):
    """작은 금관 (머리 꼭대기 — 뾰족 셋 끝에 동그란 알, 가운데 파란 보석) → (실루엣 도형, 칠 무늬)."""
    base, tip = -1.3, -1.64
    body = T(P(dx - 0.34, base), P(dx + 0.34, base), P(dx + 0.38, tip + 0.08), P(dx + 0.18, base - 0.16), P(dx, tip),
             P(dx - 0.18, base - 0.16), P(dx - 0.38, tip + 0.08))
    balls = [C(*P(dx + a, b), 0.07 * hrx) for a, b in ((-0.38, tip + 0.06), (0.0, tip - 0.02), (0.38, tip + 0.06))]
    gem = C(*P(dx, base - 0.12), 0.08 * hrx)
    rim = L([P(dx - 0.34, base - 0.02), P(dx + 0.34, base - 0.02)], 1.4)
    return [body] + balls, [([body] + balls, GOLD), ([rim], GOLD_DARK), ([gem], GEM)]


def rose(x, y, r):
    """장미 한 송이 (빨간 꽃 + 말린 꽃잎 결 + 초록 잎) → (실루엣 도형, 칠 무늬)."""
    leaf = E(x - r * 1.5, y + r * 0.2, x - r * 0.4, y + r * 0.9)
    flower = C(x, y, r)
    swirl = [L(dp.arc(x, y, r * 0.55, r * 0.5, 30, 300, 8), 1.0), L(dp.arc(x + r * 0.1, y - r * 0.05, r * 0.22, r * 0.2, 0, 270, 6), 0.9)]
    return [leaf, flower], [([leaf], LEAF), ([flower], ROSE), (swirl, ROSE_DARK)]


def red_hair(view_, hx, hy, hrx, hry, q):
    """어깨까지 크게 부푼 몽글몽글 곱슬머리 (머리 둘레를 크고 작은 동그라미로 부풀림, 안에는 말린 고리 결) + 정수리 작은 금관 + 장미 한 송이.
    앞모습은 옆으로 쓸어 넘긴 곱슬 앞머리 (이마 한쪽이 보임). → (머리 도형에 더할 도형, 삐죽 조각, 머리 안 무늬)."""
    P = lambda a, b: (hx + a * hrx, hy + b * hry)  # noqa: E731
    big = [T(P(-3, -3), P(3, -3), P(3, 3), P(-3, 3))]
    shine = [L(dp.arc(hx, hy - 0.05 * hry, hrx * 0.88, hry * 0.88, 216, 250, 8), 1.8)]

    def ring_(a0, a1, step, rx, ry, dy=0.0):
        """머리 둘레 a0..a1도에 몽글몽글 (크고 작은 동그라미 번갈아) 곱슬."""
        return [(hx + math.cos(math.radians(a)) * hrx * rx, hy + math.sin(math.radians(a)) * hry * ry + dy * hry, 0.28 if k % 2 else 0.22)
                for k, a in enumerate(range(a0, a1 + 1, step))]

    def puffs(pts):
        """곱슬 덩어리 동그라미."""
        return [C(x, y, rr * hrx) for x, y, rr in pts]
    if view_ == "back":
        pts = ring_(-180, 0, 15, 1.08, 1.06)
        pts += [(hx + sd * hrx * (1.1 + 0.05 * (j % 2)), hy + k * hry, 0.32 if j % 2 else 0.26) for sd in (-1, 1) for j, k in enumerate((0.15, 0.5, 0.85))]
        pts += [(hx + dx * hrx, hy + 1.12 * hry, 0.3 if j % 2 else 0.26) for j, dx in enumerate((-0.9, -0.5, -0.15, 0.2, 0.55, 0.9))]
        curls = [curl(*P(a, b), 0.12 * hrx, a0) for a, b, a0 in ((-0.55, -0.5, 200), (0.3, -0.6, 20), (-0.7, 0.5, 300), (0.7, 0.4, 120), (0.0, 0.9, 60))]
        cs, cm = crown(P, hrx)
        rs, rm = rose(*P(0.92, -0.55), 0.17 * hrx)
        return puffs(pts) + cs + rs, [], [(big, HAIR), (curls, HAIR_DARK), (shine, HAIR_HI)] + cm + rm
    if view_ == "front":
        pts = ring_(-192, 12, 12, 1.04, 1.04, -0.06)
        pts += [(hx + sd * hrx * (1.06 + 0.04 * (j % 2)), hy + k * hry, 0.28 if j % 2 else 0.23) for sd in (-1, 1) for j, k in enumerate((0.15, 0.48, 0.8))]
        pts += [(hx + sd * hrx * dx, hy + 1.02 * hry, 0.24) for sd in (-1, 1) for dx in (0.9, 1.14)]
        face = [E(hx - 0.84 * hrx, hy - 0.56 * hry, hx + 0.84 * hrx, hy + 1.02 * hry)]
        # 옆으로 쓸어 넘긴 곱슬 앞머리: 오른쪽은 눈썹 위까지, 왼쪽 이마는 조금 보임
        fringe = [T(P(-1.3, -1.7), P(1.3, -1.7), P(1.0, 0.05), P(0.86, -0.22), P(0.7, -0.36), P(0.52, -0.46), P(0.36, -0.42), P(0.2, -0.52),
                    P(0.02, -0.5), P(-0.16, -0.6), P(-0.34, -0.62), P(-0.52, -0.6), P(-0.7, -0.5), P(-0.86, -0.32), P(-1.0, 0.05))]
        curls = [curl(*P(sd * 1.08, b), 0.11 * hrx, a0) for sd in (-1, 1) for b, a0 in ((0.25, 90 + sd * 60), (0.8, 270 - sd * 60))]
        curls += [curl(*P(a, -0.8), 0.1 * hrx, 200 if a < 0 else -20) for a in (-0.6, 0.1, 0.6)]
        cs, cm = crown(P, hrx)
        rs, rm = rose(*P(1.02, -0.5), 0.18 * hrx)
    else:  # 옆모습 (오른쪽을 봄): 앞은 이마를 덮는 곱슬 앞머리, 뒤로 크게 부풀어 어깨까지
        pts = ring_(-212, -56, 12, 1.04, 1.04, -0.05)
        pts += [(hx - hrx * (0.98 + 0.05 * (j % 2)), hy + k * hry, 0.29 if j % 2 else 0.24) for j, k in enumerate((-0.05, 0.3, 0.62, 0.9))]
        pts += [(hx + dx * hrx, hy + 1.04 * hry, 0.25 if j % 2 else 0.27) for j, dx in enumerate((-0.9, -0.6, -0.34))]
        face = [E(hx - 0.02 * hrx, hy - 0.5 * hry, hx + 1.12 * hrx, hy + 1.05 * hry)]
        fringe = [T(P(-1.4, -1.7), P(1.4, -1.7), P(1.12, -0.38), P(0.96, -0.5), P(0.8, -0.44), P(0.64, -0.58), P(0.46, -0.5), P(0.3, -0.6),
                    P(0.16, -0.44), P(0.06, -0.2), P(-0.04, 0.2), P(0.0, 0.7), P(-0.3, 1.5), P(-1.4, 1.5))]
        curls = [curl(*P(a, b), 0.11 * hrx, a0) for a, b, a0 in ((-0.4, -0.7, 200), (-1.0, 0.42, 300), (-0.55, 1.0, 120), (-0.75, 0.0, 40))]
        cs, cm = crown(P, hrx, dx=0.05)
        rs, rm = rose(*P(-0.28, -0.62), 0.18 * hrx)
    marks = [(big, HAIR), (face, SKIN), (fringe, HAIR), (curls, HAIR_DARK), (shine, HAIR_HI)] + cm + rm
    return puffs(pts) + cs + rs, [], marks


def red_face(view_, hx, hy, hrx, hry, far_eye, near_eye):
    """주근깨 (볼에 점 넷씩 — 앞모습은 양 볼, 옆모습은 가까운 볼)."""
    if view_ == "front":
        dots = [C(hx + sd * (0.5 + dx) * hrx, hy + (0.3 + dy) * hry, 1.05) for sd in (-1, 1) for dx, dy in ((-0.1, 0.0), (0.05, -0.06), (0.08, 0.08), (-0.04, 0.12))]
    elif view_ == "side":
        dots = [C(hx + (0.42 + dx) * hrx, hy + (0.3 + dy) * hry, 0.95) for dx, dy in ((-0.08, 0.0), (0.06, -0.06), (0.08, 0.08), (-0.02, 0.12))]
    else:
        return []
    return [(dots, FRECKLE)]


def no_wand(hand, a, length):
    """지팡이 없음 (맨손 — 빈 자리)."""
    return None, hand


def lolly_bubble_fx(cx, cy, r=12.0):
    """🍭 막대사탕 생각 풍선 (배고플 때 — 호박과 같은 그림, 부를 때 가져옴: 모듈 순환 피함)."""
    import draw_halloween
    return draw_halloween.lolly_bubble_fx(cx, cy)


RED_LOOK = wz.Look(hair=red_hair, hair_col=HAIR, skin=SKIN, skin_shade=SKIN_SHADE, extra=red_face, food_fx=lolly_bubble_fx,
                   side_ear=False, cap_lift=0.75, eye_k=0.9, back_reach=9.0, robe=DRESS, robe_far=DRESS_FAR, robe_in=DRESS_IN, jumper=BODICE,
                   pants=TIGHTS, pants_far=TIGHTS_FAR, scarf=False, prop=no_wand, shoe=BOOT, shoe_far=BOOT_FAR, eyes=EYES, trim=GOLD,
                   dims=dict(robe=0.62))


# =====================================================================
# 🤗 꼭 안기 (옆모습, 2칸 반복) — 두 팔을 앞으로 둥글게 벌려 꼭, 발끝 들썩, 하트 퐁
# =====================================================================
def rp_hug(sp, i):
    """🤗 꼭 안기 (2칸 반복): 몸을 살짝 앞으로, 두 팔을 가슴 높이 앞으로 둥글게 내밀어 꼭 (손바닥 폄), 눈 ^^ 입 활짝,
    둘째 칸은 발끝을 들고 들썩 — 머리 앞 위로 하트 퐁."""
    s = wz.ws()
    hip = wz.H(dy=[0.0, -1.2][i])
    rot = 8.0
    sh = wz.shoulders("side", hip, rot)
    y = sh[1][1] + s["arm"] * 0.15
    arms = [wz.reach(sh[0], (sh[0][0] + s["arm"] * 1.0, y - 2), s["arm"], 1.0), wz.reach(sh[1], (sh[1][0] + s["arm"] * 1.05, y + 1), s["arm"], 1.0)]
    hc = wz.head_center("side", hip, rot, -6.0)
    fx = [dp.heart_fx(hc[0] + s["hrx"] + 6, hc[1] - s["hry"] * 0.7 - 2 * i, 4.4 + 0.6 * i)]
    if i:
        fx.append(dp.heart_fx(hc[0] + s["hrx"] + 13, hc[1] - s["hry"] * 1.1, 2.8))
    return wz.wizard(hip=hip, rot=rot, head_rot=-6, legs=[wz.floor_at(wz.SIDE_CX - 6), wz.floor_at(wz.SIDE_CX + 6, [0.0, 1.5][i])], arms=arms,
                     arm_bend=[(0, 1), (0, 1)], open_hand=(True, True), eyes="happy", mouth="big", robe=dict(a=6, flap=0.6 * i), fx=fx)


RED_POSES = wz.poses_for(RED_LOOK, {"hug": rp_hug})

RED = Species(
    id="redprincess", name="빨간머리공주", walk_speed=92, scale=1.0, base=DRESS, back=DRESS, belly=DRESS, nose=wz.OUT, mouth="w",
    front_tail_color=DRESS, tail_color=DRESS, **dp.NO_COMMON_PARTS,
    specials=["climb", "slide", "lookup", "hug"], stage_size=dict.fromkeys(STAGES, SIZE), stripe=GOLD,
    poses=RED_POSES, outline=wz.OUT,
    stage_tweak={st: dict(fit=1.0, pale=0.0) for st in STAGES},
)


def register():
    """draw_pets.SPECIES에 빨간머리공주를 등록함."""
    dp.SPECIES[RED.id] = RED


register()


def preview(by_stage, path, bg=(255, 255, 255)):
    """5단계 × 대표 동작 + 특기 동작 (밝은·어두운 바탕)."""
    names = [("idle", 0), ("walk", 0), ("run", 1), ("sit_front", 0), ("wave", 1), ("eat", 0), ("sleep", 0), ("hungry", 0), ("roll", 0),
             ("heart", 1), ("hug", 0), ("hug", 1), ("hop", 1), ("climb", 0), ("slide", 0)]
    rows = [(st, by_stage, st) for st in STAGES]
    dp.preview_poses([(bg, rows), ((40, 44, 52), rows)], names, path, zoom=("sit_front", "hug"), bg=bg)


def main():
    """시트·pet.json과 미리보기를 만듦."""
    root = Path(__file__).resolve().parent.parent
    pv = root / "tools" / "preview"
    pv.mkdir(exist_ok=True)
    by_stage = dp.at_frame(dp.write_species(RED, root / "ui" / "pets" / RED.id))
    preview(by_stage, pv / "stages_redprincess.png")
    dp.preview_back(by_stage, pv / "climb_redprincess.png")
    wz.preview_rows(by_stage, pv / "wizard_redprincess.png", ["hug", "climb", "slide", "hop"])
    print("ok: redprincess")


if __name__ == "__main__":
    main()
