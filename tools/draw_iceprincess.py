"""얼음공주 ❄️ — 은빛 라일락 단발 + 정수리 양쪽 높은 쌍둥이 머리 방울, 눈꽃 수정 티아라, 하늘색 퐁신한 짧은 드레스 (흰 눈꽃 단),
흰 털 목깃, 보라빛 파랑 벙어리장갑, 파란 장화, 끝에 눈꽃이 달린 얼음 지팡이의 꼬마 공주 (우리만의 그림). 몸·공통 동작은 draw_wizard
(로브 = 짧은 드레스 — Look.dims robe, 목도리 대신 털 목깃 Look.collar, 장갑 Look.mitten, 단 무늬 Look.trim, 지팡이 Look.prop)를 쓰고,
여기서는 생김새·얼음공주만의 동작·등록만.

    python tools/draw_iceprincess.py → ui/pets/iceprincess/{sheet_<stage>.png ×5, pet.json} + tools/preview/{stages_iceprincess,climb_iceprincess,wizard_iceprincess}.png
    (python tools/draw_pets.py도 함께 만든다 — draw_pets 맨 끝에서 이 모듈을 불러 SPECIES에 등록)

특기 (코어 brain_iceprincess.rs): ❄️ cast — 얼음 지팡이를 어깨 뒤로 들었다가 휙 → 앞으로 쭉, 끝에 눈꽃 반짝 (지팡이 끝 = mark_grip —
      눈꽃 회오리·🧊 얼음 상자는 앱 덮개 창).
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import draw_pets as dp  # noqa: E402
import draw_wizard as wz  # noqa: E402
from draw_pets import C, E, L, T, Part, Species  # noqa: E402
from sprite_spec import STAGES  # noqa: E402

HAIR = (206, 196, 236)  # 은빛 라일락 단발
HAIR_DARK = (164, 148, 212)  # 머리 결 · 방울 감은 자국
HAIR_HI = (246, 244, 255)  # 머리 윤기
CRYSTAL = (96, 200, 250)  # 눈꽃 수정 (티아라 · 지팡이 끝)
CRYSTAL_HI = (232, 250, 255)
WAND = (176, 224, 246)  # 얼음 지팡이 자루
DRESS, DRESS_FAR = (164, 210, 246), (132, 184, 230)  # 하늘색 드레스 · 먼 쪽 소매
DRESS_IN = (226, 242, 255)  # 펄럭일 때 보이는 안쪽
BODICE = (232, 244, 255)  # 앞판 (희게)
FUR = (252, 252, 255)  # 흰 털 목깃 · 눈꽃 단
MITTEN = (150, 140, 230)  # 벙어리장갑
TIGHTS, TIGHTS_FAR = (240, 244, 252), (214, 222, 240)  # 흰 타이츠
BOOT, BOOT_FAR = (110, 150, 214), (88, 124, 186)  # 파란 장화
SKIN, SKIN_SHADE = (255, 230, 220), (240, 200, 192)
EYES = ((60, 96, 168), (122, 172, 232))  # 얼음빛 파란 눈 (눈동자, 아래쪽 밝은 홍채)
SIZE = 0.85  # 다른 꼬마들과 같은 키


# =====================================================================
# 단발 + 쌍둥이 머리 방울 + 눈꽃 티아라 (Look.hair)
# =====================================================================
def flake(cx, cy, r, w=1.2):
    """눈꽃 하나: 가운데를 지나는 세 줄 (60도씩) + 끝마다 작은 갈래."""
    out = []
    for a in (90, 30, -30):
        dx, dy = math.cos(math.radians(a)) * r, -math.sin(math.radians(a)) * r
        out.append(L([(cx - dx, cy - dy), (cx + dx, cy + dy)], w))
        for sd in (-1, 1):
            tx, ty = cx + sd * dx * 0.62, cy + sd * dy * 0.62
            for da in (-40, 40):
                b = math.radians(a + da + (180 if sd < 0 else 0))
                out.append(L([(tx, ty), (tx + math.cos(b) * r * 0.3, ty - math.sin(b) * r * 0.3)], w * 0.8))
    return out


def tiara(P, hrx, front=True):
    """눈꽃 수정 티아라 (머리띠 + 가운데 큰 뾰족 + 양옆 작은 뾰족) → (실루엣 도형, 칠 무늬)."""
    if front:
        band = [L([P(-0.5, -0.72), P(-0.25, -0.8), P(0.0, -0.83), P(0.25, -0.8), P(0.5, -0.72)], 2.4)]
        spikes = [T(P(-0.12, -0.8), P(0.0, -1.24), P(0.12, -0.8)), T(P(-0.4, -0.76), P(-0.32, -1.02), P(-0.22, -0.8)),
                  T(P(0.22, -0.8), P(0.32, -1.02), P(0.4, -0.76))]
        gem = (P(0.0, -0.9), 0.09 * hrx)
    else:  # 옆모습: 이마 위쪽에 비스듬히
        band = [L([P(0.05, -0.92), P(0.4, -0.86), P(0.72, -0.7)], 2.4)]
        spikes = [T(P(0.3, -0.88), P(0.46, -1.28), P(0.56, -0.82)), T(P(0.06, -0.94), P(0.12, -1.14), P(0.22, -0.92)),
                  T(P(0.62, -0.76), P(0.78, -0.98), P(0.76, -0.7))]
        gem = (P(0.44, -0.94), 0.08 * hrx)
    shapes = band + spikes + [C(*gem[0], gem[1])]
    marks = [(shapes, CRYSTAL), ([C(gem[0][0] - gem[1] * 0.35, gem[0][1] - gem[1] * 0.35, gem[1] * 0.4)], CRYSTAL_HI)]
    return shapes, marks


def ice_hair(view_, hx, hy, hrx, hry, q):
    """은빛 라일락 단발 (턱 높이에서 둥글게 안으로, 앞모습은 반듯한 앞머리) + 정수리 양쪽에 높게 묶은 동그란 쌍둥이 머리 방울 (감은 자국) +
    눈꽃 수정 티아라. 뒷모습은 방울 둘과 단발 뒤통수만. → (머리 도형에 더할 도형, 삐죽 조각, 머리 안 무늬)."""
    P = lambda a, b: (hx + a * hrx, hy + b * hry)  # noqa: E731
    big = [T(P(-3, -3), P(3, -3), P(3, 3), P(-3, 3))]
    shine = [L(dp.arc(hx, hy - 0.05 * hry, hrx * 0.86, hry * 0.86, 214, 252, 8), 1.8)]
    br = 0.36 * hrx
    if view_ == "side":
        bob = E(hx - 1.14 * hrx, hy - 1.1 * hry, hx + 1.02 * hrx, hy + 0.92 * hry)
        buns = [P(-0.52, -1.02), P(-0.1, -1.18)]
    else:
        bob = E(hx - 1.14 * hrx, hy - 1.1 * hry, hx + 1.14 * hrx, hy + 0.94 * hry)
        buns = [P(-0.66, -1.12), P(0.66, -1.12)]
    bun_shapes = [C(x, y, br) for x, y in buns]
    swirls = [L(dp.arc(x, y, br * 0.55, br * 0.5, a0, a0 + 200, 8), 1.1) for (x, y), a0 in zip(buns, (200, 320))]
    ties = [L(dp.arc(x, y + br * 0.1, br * 0.95, br * 0.95, 60, 120, 6), 1.6) for x, y in buns]  # 방울 아래 감은 자국
    if view_ == "back":
        strands = [L([P(dx, -0.7), P(dx * 1.05, 0.85)], 1.1) for dx in (-0.6, -0.2, 0.2, 0.6)]
        marks = [(big, HAIR), (strands + swirls, HAIR_DARK), (ties, CRYSTAL), (shine, HAIR_HI)]
        return [bob] + bun_shapes, [], marks
    if view_ == "front":
        face = [E(hx - 0.86 * hrx, hy - 0.52 * hry, hx + 0.86 * hrx, hy + 1.02 * hry)]
        fringe = [T(P(-1.4, -1.7), P(1.4, -1.7), P(0.92, -0.3), P(0.62, -0.38), P(0.32, -0.3), P(0.0, -0.38), P(-0.32, -0.3), P(-0.62, -0.38),
                    P(-0.92, -0.3))]
        strands = [L([P(sd * 0.98, -0.1), P(sd * 1.0, 0.8)], 1.1) for sd in (-1, 1)]
        strands += [L([P(sd * 0.45, -0.95), P(sd * 0.5, -0.4)], 1.0) for sd in (-1, 1)]
        ts, tm = tiara(P, hrx, True)
    else:  # 옆모습 (오른쪽을 봄): 얼굴 앞쪽은 이마 앞머리, 귀를 덮고 뒤통수까지 단발
        face = [E(hx - 0.05 * hrx, hy - 0.48 * hry, hx + 1.12 * hrx, hy + 1.05 * hry)]
        fringe = [T(P(-1.4, -1.7), P(1.4, -1.7), P(1.12, -0.3), P(0.86, -0.38), P(0.58, -0.3), P(0.3, -0.36), P(0.08, -0.26), P(-0.06, 0.2),
                    P(0.0, 0.86), P(-1.4, 1.5))]
        strands = [L([P(-dx, -0.5), P(-dx - 0.04, 0.82)], 1.1) for dx in (0.3, 0.62, 0.9)]
        ts, tm = tiara(P, hrx, False)
    marks = [(big, HAIR), (face, look_skin()), (fringe, HAIR), (strands + swirls, HAIR_DARK), (ties, CRYSTAL), (shine, HAIR_HI)] + tm
    return [bob] + bun_shapes + ts, [], marks


def look_skin():
    """얼굴 살색 (Look.skin)."""
    return SKIN


# =====================================================================
# 털 목깃 · 얼음 지팡이 · 빙수 생각 풍선
# =====================================================================
def fur_collar(view_, cx, top, tw):
    """흰 털 목깃: 목 둘레에 몽글몽글 동그라미 한 줄 (목도리 자리 — Look.collar)."""
    s = wz.ws()
    r = s["sw"] * 0.62
    x0, x1, n = (cx - tw * 0.85, cx + tw * 0.9, 5) if view_ == "side" else (cx - tw * 1.0, cx + tw * 1.0, 6)
    pts = [(x0 + (x1 - x0) * k / (n - 1), top + r * (0.75 if k % 2 else 0.45)) for k in range(n)]
    blobs = [C(x, y, r) for x, y in pts]
    return Part(blobs, FUR, [([L(dp.arc(x, y, r * 0.55, r * 0.5, 200, 260, 5), 0.9) for x, y in pts], (214, 226, 244))], outline=True, grow=0)


def ice_wand(hand, a, length):
    """얼음 지팡이 (Look.prop): 하늘빛 자루 + 끝에 작은 눈꽃 수정. → (Part, 끝 자리)."""
    tip = wz.polar(hand, a, length)
    mid = wz.polar(hand, a, length * 0.55)
    star = flake(*tip, 3.4, 1.3)
    return Part([L([hand, tip], 2.2)] + star, WAND, [([L([mid, tip], 2.2)], CRYSTAL_HI), (star, CRYSTAL)], grow=0, sharp=True), tip


def ice_bubble_fx(cx, cy, r=12.0):
    """🍧 빙수 생각 풍선 (배고플 때 — 디멘터와 같은 그림, 부를 때 가져옴: 모듈 순환 피함)."""
    import draw_dementor
    return draw_dementor.ice_bubble_fx(cx, cy, r)


ICE_LOOK = wz.Look(hair=ice_hair, hair_col=HAIR, skin=SKIN, skin_shade=SKIN_SHADE, food_fx=ice_bubble_fx, side_ear=False,
                   cap_lift=0.6, eye_k=0.9, back_reach=3.0, robe=DRESS, robe_far=DRESS_FAR, robe_in=DRESS_IN, jumper=BODICE, pants=TIGHTS,
                   pants_far=TIGHTS_FAR, scarf=False, prop=ice_wand, shoe=BOOT, shoe_far=BOOT_FAR, eyes=EYES, collar=fur_collar, mitten=MITTEN,
                   trim=FUR, dims=dict(robe=0.62))


# =====================================================================
# ❄️ 얼음 지팡이 휘두르기 (옆모습, 한 번) — 마법사 cast와 같은 몸짓, 끝에 노란 별 대신 눈꽃
# =====================================================================
def snow_fx(cx, cy, r):
    """반짝 눈꽃 (짙은 테두리 + 수정 색 + 흰 속)."""
    return [(flake(cx, cy, r, 3.0), CRYSTAL, 0.8), (flake(cx, cy, r * 0.8, 1.1), CRYSTAL_HI, 0)]


def ip_cast(sp, i):
    """❄️ 지팡이 휙 (한 번, 3칸 — 마지막 칸 유지): 0 = 지팡이 든 손을 몸 뒤로 젖힘 · 1 = 가슴 앞으로 휙 (끝에 작은 눈송이) ·
    2 = 팔을 앞으로 쭉, 지팡이 끝에 큰 눈꽃 반짝 + 눈송이. 지팡이 끝 = mark_grip (눈꽃 회오리가 나가는 자리)."""
    s = wz.ws()
    legs = [wz.floor_at(wz.SIDE_CX - 8), wz.floor_at(wz.SIDE_CX + 8)]
    hip = wz.H(wz.SIDE_CX - 2, [0.5, 0.0, 0.8][i])
    rot = [-8, 4, 8][i]
    sh = wz.shoulders("side", hip, rot)
    if i == 0:
        hand = wz.reach(sh[1], (sh[1][0] - s["arm"] * 0.75, sh[1][1] + s["arm"] * 0.45), s["arm"], 0.95)
        return wz.wizard(hip=hip, rot=rot, legs=legs, arms=[("a", 25, 0.9), hand], near_arm_back=True, arm_bend=[(1, 0.4), (1, 0.2)],
                         eyes="dot", mouth="smile", robe=dict(a=6), wand=dict(hand=1, a=-140, k=1.0, grip=True))
    if i == 1:
        hand = wz.reach(sh[1], (sh[1][0] + s["arm"] * 0.95, sh[1][1] + 1), s["arm"], 1.0)
        tip = wz.polar(hand, 128, s["wand"])
        dots = [([C(tip[0] - 6, tip[1] - 3, 1.3), C(tip[0] - 10, tip[1] - 1, 1.0)], CRYSTAL_HI, 0.8)]
        return wz.wizard(hip=hip, rot=rot, legs=legs, arms=[("a", 10, 0.9), hand], arm_bend=[(1, 0.4), (0, 1)], eyes="dot", mouth="open",
                         robe=dict(a=14, flap=1), wand=dict(hand=1, a=128, k=1.0, grip=True), fx=dots)
    hand = wz.reach(sh[1], (sh[1][0] + s["arm"], sh[1][1] + 3 + max(0.0, 18 - s["leg"]) * 0.8), s["arm"], 1.0)
    tip = wz.polar(hand, 102, s["wand"])
    fx = snow_fx(tip[0] + 3, tip[1] - 2, 7.5) + snow_fx(tip[0] + 10, tip[1] - 11, 2.6) + snow_fx(tip[0] + 9, tip[1] + 8, 2.2)
    return wz.wizard(hip=hip, rot=rot, legs=legs, arms=[("a", 5, 0.9), hand], arm_bend=[(1, 0.4), (0, 1)], eyes="happy", mouth="open",
                     robe=dict(a=18, flap=1.5), wand=dict(hand=1, a=102, k=1.0, grip=True), fx=fx)


ICE_POSES = wz.poses_for(ICE_LOOK, {"cast": ip_cast})

ICE = Species(
    id="iceprincess", name="얼음공주", walk_speed=86, scale=1.0, base=DRESS, back=DRESS, belly=DRESS, nose=wz.OUT, mouth="w",
    front_tail_color=DRESS, tail_color=DRESS, **dp.NO_COMMON_PARTS,
    specials=["climb", "slide", "lookup"] + wz.SPELL_ANIMS, stage_size=dict.fromkeys(STAGES, SIZE), stripe=CRYSTAL,
    poses=ICE_POSES, outline=wz.OUT,
    stage_tweak={st: dict(fit=1.0, pale=0.0) for st in STAGES},
)


def register():
    """draw_pets.SPECIES에 얼음공주를 등록함."""
    dp.SPECIES[ICE.id] = ICE


register()


def preview(by_stage, path, bg=(255, 255, 255)):
    """5단계 × 대표 동작 + 특기 동작 (밝은·어두운 바탕)."""
    names = [("idle", 0), ("walk", 0), ("run", 1), ("sit_front", 0), ("wave", 1), ("eat", 0), ("sleep", 0), ("hungry", 0), ("roll", 0),
             ("heart", 1), ("cast", 0), ("cast", 2), ("hop", 1), ("climb", 0), ("slide", 0)]
    rows = [(st, by_stage, st) for st in STAGES]
    dp.preview_poses([(bg, rows), ((40, 44, 52), rows)], names, path, zoom=("sit_front", "cast"), bg=bg)


def main():
    """시트·pet.json과 미리보기를 만듦."""
    root = Path(__file__).resolve().parent.parent
    pv = root / "tools" / "preview"
    pv.mkdir(exist_ok=True)
    by_stage = dp.at_frame(dp.write_species(ICE, root / "ui" / "pets" / ICE.id))
    preview(by_stage, pv / "stages_iceprincess.png")
    dp.preview_back(by_stage, pv / "climb_iceprincess.png")
    wz.preview_rows(by_stage, pv / "wizard_iceprincess.png", wz.SPELL_ANIMS + ["climb", "slide", "hop"])
    print("ok: iceprincess")


if __name__ == "__main__":
    main()
