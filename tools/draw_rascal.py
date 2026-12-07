"""말썽이 😜 — 초록·빨강 털모자 (방울 달림) 아래로 삐죽 나온 부스스한 짙은 갈색 머리, 주근깨, 코에 반창고, 한쪽만 씩 올라간 장난꾸러기 웃음,
주황 후드티, 파란 반바지, 빨간 운동화, 뒷주머니에 꽂힌 새총의 꼬마 장난꾸러기 (우리만의 그림). 몸·공통 동작은 draw_wizard
(로브 대신 짧은 후드티 — Look.dims robe, 반바지 Look.shorts, 운동화 Look.shoe·sole, 새총 Look.back_prop, 지팡이 없음)를 쓰고,
여기서는 생김새·말썽이만의 동작·등록만.

    python tools/draw_rascal.py → ui/pets/rascal/{sheet_<stage>.png ×5, pet.json} + tools/preview/{stages_rascal,climb_rascal,wizard_rascal}.png
    (python tools/draw_pets.py도 함께 만든다 — draw_pets 맨 끝에서 이 모듈을 불러 SPECIES에 등록)

특기 (코어 brain_rascal.rs):
  👊 sneak — 어깨를 움츠리고 까치발로 살금살금 (두 손은 가슴 앞에 오므림) · poke — 주먹을 뒤로 뺐다가 콕! (한 번)
  💣 toss — 후드 주머니에서 까만 폭탄을 꺼내 → 어깨 뒤로 젖혔다가 → 휙 던짐 (한 번, 셋째 칸에 손을 뗌 — 날아가는 폭탄은 앱 덮개 창)
  😆 laugh — 배를 잡고 뒤로 젖혀 깔깔 (2칸 반복)
  🦶 trip — 뒷짐 지고 몸을 뒤로 젖히며 가까운 발을 앞으로 쓱 내밂 (한 번, 2칸 — 발 걸기·창 옆면 차기)
  💥 sling — 앞모습: 뒷주머니 새총을 꺼내 들고 → 화면 쪽으로 고무줄을 당겨 한쪽 눈 찡긋 → 퓽! (한 번, 3칸 — 돌멩이·금은 앱 덮개 창)
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import draw_pets as dp  # noqa: E402
import draw_wizard as wz  # noqa: E402
from draw_pets import C, E, L, T, Part, Species  # noqa: E402
from sprite_spec import STAGES  # noqa: E402

HAIR = (92, 56, 34)  # 부스스한 짙은 갈색 머리
HAIR_DARK = (64, 38, 22)
BEANIE = (52, 150, 84)  # 초록 털모자
BEANIE_DARK = (34, 112, 60)  # 뜨개 결
CUFF = (214, 52, 52)  # 빨간 접은 단 · 가운데 줄 · 방울
CUFF_DARK = (168, 32, 36)
HOODIE, HOODIE_FAR = (246, 142, 44), (214, 112, 28)  # 주황 후드티 · 먼 쪽 소매
HOODIE_IN = (196, 96, 22)  # 펄럭일 때 보이는 안쪽
SHORTS, SHORTS_FAR = (66, 112, 196), (48, 88, 160)  # 파란 반바지
SNEAKER, SNEAKER_FAR = (220, 56, 56), (176, 40, 44)  # 빨간 운동화
SOLE = (248, 248, 250)  # 운동화 흰 밑창
SKIN, SKIN_SHADE = (255, 222, 196), (236, 188, 160)
FRECKLE = (206, 128, 92)  # 주근깨
BANDAID, BANDAID_DARK = (240, 200, 150), (206, 160, 112)  # 코 반창고 (가운데 거즈는 밝게)
GAUZE = (252, 236, 214)
WOOD, WOOD_DARK = (170, 112, 62), (120, 76, 40)  # 새총 Y자 나무
RUBBER = (214, 52, 52)  # 새총 고무줄
BOMB, BOMB_HI = (40, 40, 48), (120, 124, 140)  # 💣 까만 폭탄 · 반짝
CAP = (150, 150, 162)  # 폭탄 꼭지
FUSE = (196, 168, 120)  # 심지
SPARK, SPARK_HOT = (255, 214, 64), (255, 120, 40)  # 심지 불꽃
CRUST, CHEESE, PEPPERONI = (226, 160, 82), (255, 214, 92), (206, 60, 50)  # 🍕 생각 풍선


# =====================================================================
# 털모자·머리 (Look.hair)
# =====================================================================
def tri_out(cx, cy, a, ln, w):
    """(cx, cy)에서 a도 (0 = 오른쪽, 90 = 아래) 쪽으로 삐죽 나온 머리 한 가닥 (밑변 폭 w, 길이 ln)."""
    r = math.radians(a)
    nx, ny = -math.sin(r), math.cos(r)
    tip = (cx + math.cos(r) * ln, cy + math.sin(r) * ln)
    return T((cx + nx * w / 2, cy + ny * w / 2), tip, (cx - nx * w / 2, cy - ny * w / 2))


def pompom(cx, cy, r):
    """털모자 방울: 몽글몽글 동그라미 뭉치."""
    return [C(cx, cy, r)] + [C(cx + r * 0.7 * math.cos(math.radians(a)), cy + r * 0.7 * math.sin(math.radians(a)), r * 0.55) for a in range(0, 360, 60)]


def rascal_hair(view_, hx, hy, hrx, hry, q):
    """초록 털모자 (빨간 접은 단 + 가운데 빨간 줄 + 빨간 방울, 뜨개 결)를 눈썹 위까지 푹 눌러쓰고, 단 아래로 부스스한 짙은 갈색 머리가
    삐죽삐죽 (앞모습: 이마 앞머리·양옆 귀 위, 옆모습: 앞머리·목덜미, 뒷모습: 목덜미 둘레). → (머리 도형에 더할 도형, 삐죽 조각, 머리 안 무늬)."""
    P = lambda a, b: (hx + a * hrx, hy + b * hry)  # noqa: E731
    sky = hy - hry * 2.4 - q - 12
    if view_ == "front":
        cuff_lo, tilt = -0.28, 0.0
    elif view_ == "side":
        cuff_lo, tilt = -0.22, -0.08  # 옆모습: 뒤로 살짝 젖혀 씀 (단이 뒤쪽이 조금 낮음)
    else:
        cuff_lo, tilt = 0.12, 0.0  # 뒷모습: 뒤통수를 거의 다 덮음
    cuff_hi = cuff_lo - 0.3
    crown = hy - hry * 1.12 - q * 0.6
    dome = E(hx - 1.06 * hrx, crown, hx + 1.06 * hrx, hy + (cuff_lo + 0.25) * hry)
    pom_r = 0.24 * hrx
    pom_c = (hx + (0.1 * hrx if view_ == "side" else 0.0), crown - pom_r * 0.55)
    pom = pompom(*pom_c, pom_r)
    # 단 경계선은 앞이 높고 뒤가 낮게 (옆모습 tilt) — 가로로 늘인 띠
    band = lambda b0, b1: T(P(-1.4, b0 - tilt), P(1.4, b0 + tilt), P(1.4, b1 + tilt), P(-1.4, b1 - tilt))  # noqa: E731
    body = T((hx - hrx * 2, sky), (hx + hrx * 2, sky), P(1.4, cuff_hi + tilt), P(-1.4, cuff_hi - tilt))
    stripe = band(cuff_hi - 0.42, cuff_hi - 0.28)
    ribs = [L([P(a, cuff_hi + 0.04 + tilt * a), P(a, cuff_lo - 0.04 + tilt * a)], 0.9) for a in (-0.75, -0.45, -0.15, 0.15, 0.45, 0.75)]
    knit = [L(dp.arc(*P(a, -0.95), 0.08 * hrx, 0.06 * hry, 20, 160, 5), 0.9) for a in (-0.5, -0.17, 0.17, 0.5)]
    pom_marks = [(pom, CUFF), ([L(dp.arc(*pom_c, pom_r * 0.6, pom_r * 0.6, 200, 260, 5), 1.0)], (240, 120, 120))]
    # 삐죽 머리 (단 아래로)
    if view_ == "front":
        tufts = [tri_out(*P(a, cuff_lo - 0.02), 90 + d, 0.26 * hry, 0.22 * hrx) for a, d in ((-0.42, 18), (-0.12, -8), (0.18, 12), (0.46, -14))]
        tufts += [tri_out(*P(sd * 0.9, cuff_lo + 0.05), 90 + sd * -55, 0.34 * hrx, 0.28 * hry) for sd in (-1, 1)]
        tufts += [tri_out(*P(sd * 0.98, cuff_lo + 0.3), 90 + sd * -80, 0.22 * hrx, 0.22 * hry) for sd in (-1, 1)]
        ears = [E(hx + sd * hrx - 3.2, hy + 0.08 * hry - 4.4, hx + sd * hrx + 3.2, hy + 0.08 * hry + 4.4) for sd in (-1, 1)]
        extra = ears
    elif view_ == "side":
        tufts = [tri_out(*P(a, cuff_lo + 0.02 - tilt * a), 95 + d, 0.24 * hry, 0.2 * hrx) for a, d in ((0.35, 20), (0.62, 30))]
        tufts += [tri_out(*P(-0.82, cuff_lo + 0.3), 150, 0.3 * hrx, 0.26 * hry), tri_out(*P(-0.95, cuff_lo + 0.05), 175, 0.28 * hrx, 0.24 * hry),
                  tri_out(*P(-0.6, cuff_lo + 0.62), 125, 0.26 * hrx, 0.22 * hry)]
        extra = []
    else:
        tufts = [tri_out(*P(a, cuff_lo + 0.08), 90 + a * 40, 0.3 * hry, 0.24 * hrx) for a in (-0.7, -0.35, 0.0, 0.35, 0.7)]
        tufts += [tri_out(*P(sd * 0.95, cuff_lo - 0.05), 90 + sd * -60, 0.3 * hrx, 0.26 * hry) for sd in (-1, 1)]
        extra = []
    if view_ == "back":  # 뒤통수 단 아래는 머리카락
        nape = [T(P(-2.0, cuff_lo - 0.1), P(2.0, cuff_lo - 0.1), P(2.0, 2.0), P(-2.0, 2.0))]
    elif view_ == "side":  # 귀 뒤 뒤통수·목덜미
        nape = [T(P(-1.5, cuff_lo - 0.1), P(-0.3, cuff_lo - 0.1), P(-0.36, 0.5), P(-0.7, 0.85), P(-1.5, 0.9))]
    else:
        nape = []
    marks = [(tufts + nape, HAIR), ([body], BEANIE), (knit, BEANIE_DARK), ([stripe], CUFF), ([band(cuff_hi, cuff_lo)], CUFF), (ribs, CUFF_DARK)] + pom_marks
    return [dome] + pom + extra, tufts, marks


def rascal_face(view_, hx, hy, hrx, hry, far_eye, near_eye):
    """주근깨 (볼에 점 셋씩) · 코 자리에 비스듬한 반창고 (거즈 + 바늘구멍 점) — 앞모습은 가운데, 옆모습은 얼굴 앞쪽 끝."""
    ops = []
    if view_ == "front":
        dots = [C(hx + sd * (0.5 + dx) * hrx, hy + (0.3 + dy) * hry, 0.75) for sd in (-1, 1) for dx, dy in ((-0.08, 0.0), (0.06, -0.05), (0.04, 0.09))]
        cx, cy, a, w, h = hx, hy + 0.2 * hry, -14.0, 0.2 * hrx, 0.075 * hry
    elif view_ == "side":
        dots = [C(hx + (0.42 + dx) * hrx, hy + (0.3 + dy) * hry, 0.7) for dx, dy in ((-0.06, 0.0), (0.08, -0.05), (0.04, 0.09))]
        cx, cy, a, w, h = hx + 0.86 * hrx, hy + 0.18 * hry, -70.0, 0.12 * hrx, 0.07 * hry
    else:
        return []
    ops.append((dots, FRECKLE))
    r = math.radians(a)
    ux, uy, vx, vy = math.cos(r), math.sin(r), -math.sin(r), math.cos(r)
    rect = lambda k, m: T(*[(cx + ux * sx * w * k + vx * sy * h * m, cy + uy * sx * w * k + vy * sy * h * m) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))])  # noqa: E731
    ops += [([rect(1.0, 1.0), C(cx - ux * w, cy - uy * w, h), C(cx + ux * w, cy + uy * w, h)], BANDAID_DARK),
            ([rect(0.92, 0.78), C(cx - ux * w * 0.92, cy - uy * w * 0.92, h * 0.78), C(cx + ux * w * 0.92, cy + uy * w * 0.92, h * 0.78)], BANDAID),
            ([rect(0.32, 0.78)], GAUZE),
            ([C(cx + ux * w * k, cy + uy * w * k, 0.45) for k in (-0.62, -0.48, 0.48, 0.62)], BANDAID_DARK)]
    return ops


def slingshot(view_, hx0, waist, bottom, tw):
    """뒷주머니에 꽂힌 새총 (Y자 나무 + 빨간 고무줄): 옆모습은 엉덩이 뒤에서 위·뒤로 삐죽, 뒷모습은 엉덩이 오른쪽 주머니에서 위로."""
    if view_ == "side":
        base = (hx0 - tw * 0.7, bottom + 1.0)
        neck = (hx0 - tw * 1.05, waist - 3.0)
        tips = [(hx0 - tw * 1.55, waist - 9.0), (hx0 - tw * 0.95, waist - 11.0)]
    else:
        base = (hx0 + tw * 0.45, bottom + 2.0)
        neck = (hx0 + tw * 0.45, waist - 1.0)
        tips = [(hx0 + tw * 0.2, waist - 8.0), (hx0 + tw * 0.75, waist - 8.0)]
    w = 2.6
    sticks = [L([base, neck], w), L([neck, tips[0]], w * 0.85), L([neck, tips[1]], w * 0.85)]
    band = L([tips[0], ((tips[0][0] + tips[1][0]) / 2, (tips[0][1] + tips[1][1]) / 2 + 3.0), tips[1]], 1.1)
    return Part(sticks + [band], WOOD, [([band], RUBBER), ([L([base, neck], 0.9)], WOOD_DARK)], outline=True, grow=0)


def pizza_bubble_fx(cx, cy, r=12.0):
    """🍕 생각 풍선 (배고플 때): 피자 한 조각 (노란 치즈 + 빨간 페퍼로니 + 구운 끝)."""
    fx = []
    for x, y, rr in [(cx + r + 7, cy + r + 8, 2.0), (cx + r + 1, cy + r + 1, 3.2), (cx, cy, r)]:
        fx += [([C(x, y, rr + 1.5)], dp.LINE, 1.0), ([C(x, y, rr)], dp.WHITE, 0)]
    tip, l, rgt = (cx, cy + 7.5), (cx - 6.5, cy - 5.0), (cx + 6.5, cy - 5.0)
    fx += [([T(tip, l, rgt)], CHEESE, 1.0), ([L([l, rgt], 3.0)], CRUST, 0),
           ([C(cx - 1.8, cy - 1.0, 1.4), C(cx + 2.2, cy - 1.6, 1.3), C(cx + 0.2, cy + 3.0, 1.2)], PEPPERONI, 0)]
    return fx


def no_wand(hand, a, length):
    """지팡이 없음 (말썽이는 맨손 — 빈 자리)."""
    return None, hand


RASCAL_LOOK = wz.Look(hair=rascal_hair, hair_col=HAIR, skin=SKIN, skin_shade=SKIN_SHADE, extra=rascal_face, food_fx=pizza_bubble_fx, side_ear=True,
                      cap_lift=0.55, eye_k=0.86, back_reach=2.0, robe=HOODIE, robe_far=HOODIE_FAR, robe_in=HOODIE_IN, jumper=HOODIE, pants=SHORTS,
                      pants_far=SHORTS_FAR, scarf=False, prop=no_wand, shoe=SNEAKER, shoe_far=SNEAKER_FAR, sole=SOLE, shorts=True, back_prop=slingshot,
                      mouth_swap={"smile": "smirk", "grin": "smirk"}, dims=dict(robe=0.0))


# =====================================================================
# 💣 폭탄 (손에 든 것 — 그림 fx)
# =====================================================================
def bomb_fx(cx, cy, r, spark=True):
    """동그란 까만 만화 폭탄 (윤기 반짝 + 회색 꼭지 + 휜 심지 + 끝에 노랑·주황 불꽃) — fx 목록."""
    cap = (cx + r * 0.45, cy - r * 0.85)
    fuse = [cap, (cap[0] + r * 0.35, cap[1] - r * 0.45), (cap[0] + r * 0.2, cap[1] - r * 0.85)]
    fx = [([C(cx, cy, r)], BOMB, 1.2), ([L(dp.arc(cx, cy, r * 0.62, r * 0.62, 200, 250, 6), 1.4)], BOMB_HI, 0),
          ([E(cap[0] - r * 0.3, cap[1] - r * 0.22, cap[0] + r * 0.3, cap[1] + r * 0.25)], CAP, 1.0), ([L(fuse, 1.2)], FUSE, 0.8)]
    if spark:
        tip = fuse[-1]
        star = [L([(tip[0] - r * 0.5 * math.cos(math.radians(a)), tip[1] - r * 0.5 * math.sin(math.radians(a))),
                   (tip[0] + r * 0.5 * math.cos(math.radians(a)), tip[1] + r * 0.5 * math.sin(math.radians(a)))], 1.1) for a in (0, 60, 120)]
        fx += [(star, SPARK, 0), ([C(*tip, r * 0.22)], SPARK_HOT, 0)]
    return fx


# =====================================================================
# 말썽이 동작 (옆모습, 오른쪽을 봄)
# =====================================================================
SNEAK = [(-5, 5, 0, 2.0), (0, 0, 1.6, 0), (5, -5, 2.0, 0), (0, 0, 0, 1.6)]  # (먼 발 dx, 가까운 발 dx, 먼 발 듦, 가까운 발 듦) — 작은 까치발 걸음


def rc_sneak(sp, i):
    """👊 살금살금 (4칸 반복): 무릎을 살짝 굽히고 앞으로 숙여 까치발로 작은 걸음, 두 손은 가슴 앞에 오므리고 (손가락 셋 — 몰래몰래),
    눈은 앞을 흘깃, 씩 웃음."""
    s = wz.ws()
    fdx, ndx, fl, nl = SNEAK[i]
    k = 0.55 + 0.45 * s["leg"] / 22
    hip = wz.H(dy=s["leg"] * 0.14 + [0, -0.8, 0, -0.8][i])
    legs = [wz.floor_at(wz.SIDE_CX - 2 + fdx * k, fl + 1.0), wz.floor_at(wz.SIDE_CX + 2 + ndx * k, nl + 1.0)]
    rot = 14.0
    sh = wz.shoulders("side", hip, rot)
    arms = [wz.reach(sh[0], (sh[0][0] + s["arm"] * 0.75, sh[0][1] + s["arm"] * 0.15), s["arm"], 1.0),
            wz.reach(sh[1], (sh[1][0] + s["arm"] * 0.85, sh[1][1] + s["arm"] * 0.05 + [0, 0.6, 0, 0.6][i]), s["arm"], 1.0)]
    return wz.wizard(hip=hip, legs=legs, leg_bend=[(1, -0.5), (1, -0.5)], rot=rot, head_rot=-10, arms=arms, arm_bend=[(0, 1), (0, 1)],
                     open_hand=(True, True), eyes="dot", look_=(1.4, 0.2), mouth="smirk", robe=dict(a=6, flap=[0, 0.8, 0, -0.8][i]))


def rc_poke(sp, i):
    """👊 콕 (한 번, 2칸): 0 = 가까운 주먹을 뒤로 빼고 몸을 움츠림 (씩) · 1 = 앞으로 쭉 콕! 주먹 끝에 작은 별 반짝."""
    s = wz.ws()
    legs = [wz.floor_at(wz.SIDE_CX - 8), wz.floor_at(wz.SIDE_CX + 8)]
    if i == 0:
        hip = wz.H(dy=s["leg"] * 0.12)
        rot = -6.0
        sh = wz.shoulders("side", hip, rot)
        fist = wz.reach(sh[1], (sh[1][0] - s["arm"] * 0.6, sh[1][1] + s["arm"] * 0.45), s["arm"], 1.0)
        return wz.wizard(hip=hip, legs=legs, rot=rot, head_rot=-4, arms=[("a", 30, 0.9), fist], arm_bend=[(1, 0.3), (-1, 0.6)], eyes="dot",
                         look_=(1.2, 0), mouth="smirk", robe=dict(a=-4))
    hip = wz.H(wz.SIDE_CX + 3, s["leg"] * 0.08)
    rot = 14.0
    sh = wz.shoulders("side", hip, rot)
    fist = wz.reach(sh[1], (sh[1][0] + s["arm"] * 1.1, sh[1][1] + s["arm"] * 0.15), s["arm"], 1.0)
    fx = dp.sparkle_fx(fist[0] + 9, fist[1] - 4, 3.6)
    return wz.wizard(hip=hip, legs=[wz.floor_at(hip[0] - 10), wz.floor_at(hip[0] + 9)], rot=rot, head_rot=-8, arms=[("a", -20, 0.9), fist],
                     arm_bend=[(1, 0.3), (0, 1)], eyes="happy", mouth="big", robe=dict(a=18, flap=1.5), fx=fx)


def rc_toss(sp, i):
    """💣 폭탄 던지기 (한 번, 3칸): 0 = 가까운 손으로 후드 주머니에서 까만 폭탄을 쏙 꺼냄 (심지 반짝) · 1 = 폭탄을 든 손을 어깨 뒤로 젖힘 (몸 뒤로) ·
    2 = 앞으로 휙 던지고 손을 폄 (폭탄은 손을 떠나 앱 덮개 창이 포물선으로 그림), 속도선."""
    s = wz.ws()
    legs = [wz.floor_at(wz.SIDE_CX - 9), wz.floor_at(wz.SIDE_CX + 9)]
    r = max(4.0, s["hrx"] * 0.3)
    if i == 0:
        hip = wz.H(dy=s["leg"] * 0.05)
        rot = 6.0
        sh = wz.shoulders("side", hip, rot)
        hand = wz.reach(sh[1], (sh[1][0] + s["arm"] * 0.55, sh[1][1] + s["th"] * 0.55), s["arm"], 1.0)
        return wz.wizard(hip=hip, legs=legs, rot=rot, head_rot=10, arms=[("a", 18, 0.9), hand], arm_bend=[(1, 0.3), (0, 1)], eyes="happy",
                         look_=(0.6, 1.4), mouth="smirk", robe=dict(a=4), fx=bomb_fx(hand[0] + r * 0.4, hand[1] - r * 0.5, r))
    if i == 1:
        hip = wz.H(dy=s["leg"] * 0.1)
        rot = -14.0
        sh = wz.shoulders("side", hip, rot)
        hand = wz.reach(sh[1], (sh[1][0] - s["arm"] * 0.55, sh[1][1] - s["arm"] * 0.8), s["arm"], 1.0)
        return wz.wizard(hip=hip, legs=legs, rot=rot, head_rot=-6, arms=[("a", 40, 0.9), hand], arm_bend=[(1, 0.3), (-1, 0)], arms_behind=True,
                         eyes="dot", look_=(1.2, -0.4), mouth="smirk", robe=dict(a=-8), fx=bomb_fx(hand[0] - r * 0.2, hand[1] - r * 0.9, r))
    hip = wz.H(wz.SIDE_CX + 2, s["leg"] * 0.12)
    rot = 16.0
    sh = wz.shoulders("side", hip, rot)
    hand = wz.reach(sh[1], (sh[1][0] + s["arm"] * 0.95, sh[1][1] - s["arm"] * 0.25), s["arm"], 1.0)
    return wz.wizard(hip=hip, legs=[wz.floor_at(hip[0] - 11), wz.floor_at(hip[0] + 8)], rot=rot, head_rot=-10, arms=[("a", -30, 0.9), hand],
                     arm_bend=[(1, 0.3), (0, 1)], open_hand=(False, True), eyes="happy", mouth="big", robe=dict(a=24, flap=1.8),
                     fx=dp.sparkle_fx(hand[0] + 8, hand[1] - 8, 3.0))


def rc_laugh(sp, i):
    """😆 깔깔 (2칸 반복): 두 손으로 배를 잡고 뒤로 젖혀 웃음 (눈 > <, 입 크게), 들썩들썩 + 웃음 자국."""
    s = wz.ws()
    hip = wz.H(dy=[0.0, -1.2][i])
    rot = [-10.0, -14.0][i]
    sh = wz.shoulders("side", hip, rot)
    belly = (hip[0] + s["tw"] * 0.7, hip[1] - s["th"] * 0.35)
    arms = [wz.reach(sh[0], (belly[0] - 1, belly[1] - 1), s["arm"], 1.0), wz.reach(sh[1], (belly[0] + 2, belly[1] + 1), s["arm"], 1.0)]
    hc = wz.head_center("side", hip, rot, -8.0)
    fx = [([L([(hc[0] + s["hrx"] + 4 + 3 * j, hc[1] - s["hry"] * 0.5 - 6 * j + 2 * i), (hc[0] + s["hrx"] + 8 + 3 * j, hc[1] - s["hry"] * 0.65 - 6 * j + 2 * i)], 1.4)
            for j in range(2)], dp.LINE, 0)]
    return wz.wizard(hip=hip, legs=[wz.floor_at(wz.SIDE_CX - 7), wz.floor_at(wz.SIDE_CX + 7)], rot=rot, head_rot=-8, arms=arms,
                     arm_bend=[(0, 1), (0, 1)], eyes="tight", mouth="big", robe=dict(a=-6, flap=0.8 * i), fx=fx)


def rc_trip(sp, i):
    """🦶 발 걸기·창 차기 (한 번, 2칸): 먼 발로 버티고 몸을 뒤로 젖혀 뒷짐을 진 채 가까운 발을 앞으로 쓱 (0 = 반쯤, 1 = 쭉 — 발끝을 살짝 듦),
    눈은 발끝을 흘깃, 씩 웃음."""
    s = wz.ws()
    k = [0.6, 1.0][i]
    hip = wz.H(wz.SIDE_CX - 8, s["leg"] * (0.2 + 0.25 * k))
    rot = -10.0 - 6.0 * k
    foot = (hip[0] + s["leg"] * (0.7 + 0.35 * k) + 6.0 * k, wz.foot_y() - 1.0 - 1.5 * k)
    legs = [wz.floor_at(hip[0] - 3), wz.reach(hip, foot, s["leg"], 1.0)]
    sh = wz.shoulders("side", hip, rot)
    back = (hip[0] - s["tw"] * 0.9, hip[1] - s["th"] * 0.35)
    arms = [wz.reach(sh[0], back, s["arm"], 1.0), wz.reach(sh[1], (back[0] + 2, back[1] + 1), s["arm"], 1.0)]
    return wz.wizard(hip=hip, legs=legs, leg_bend=[(1, -0.6), (1, 0.2)], rot=rot, head_rot=8, arms=arms, arm_bend=[(-1, 0.4), (-1, 0.4)],
                     arms_behind=True, eyes="happy" if i else "dot", look_=(1.2, 1.2), mouth="smirk", robe=dict(a=-6))


def sling_fx(fork, pouch, r, *, shot=False):
    """💥 정면으로 겨눈 새총 (fx 목록): 손잡이 + Y자 갈래 (fork = 갈래가 갈라지는 자리) + 빨간 고무줄 (pouch = 당긴 가죽 주머니 자리 — 돌멩이 하나).
    shot이면 고무줄이 갈래 사이로 곧게 퉁 + 앞으로 나가는 동그라미 물결."""
    w = max(2.0, r * 0.3)
    base = (fork[0], fork[1] + r * 1.3)
    tips = [(fork[0] - r * 0.8, fork[1] - r * 1.1), (fork[0] + r * 0.8, fork[1] - r * 1.1)]
    wood = [L([base, fork], w), L([fork, tips[0]], w * 0.85), L([fork, tips[1]], w * 0.85)]
    fx = [(wood, WOOD, 1.0), ([L([base, fork], w * 0.35)], WOOD_DARK, 0)]
    if shot:
        fx.append(([L([tips[0], ((tips[0][0] + tips[1][0]) / 2, tips[0][1] + 1.0), tips[1]], 1.2)], RUBBER, 0))
        mid = (fork[0], fork[1] - r * 0.5)
        fx += [([L(dp.arc(*mid, r * k, r * k * 0.8, 0, 360, 24), 1.0)], dp.SPEED, 0) for k in (0.6, 1.1)]
        fx += dp.sparkle_fx(mid[0] + r * 1.4, mid[1] - r * 0.9, r * 0.5)
    else:
        fx.append(([L([tips[0], pouch], 1.2), L([tips[1], pouch], 1.2)], RUBBER, 0))
        fx.append(([C(*pouch, r * 0.38)], (150, 140, 130), 0.8))
    return fx


def rc_sling(sp, i):
    """💥 새총 (앞모습, 한 번, 3칸): 0 = 뒷주머니에서 꺼낸 새총을 가슴 앞에 들고 씩 · 1 = 화면 쪽으로 겨누고 고무줄을 볼까지 당겨 한쪽 눈 찡긋 ·
    2 = 퓽! 고무줄이 퉁 튀고 동그라미 물결 (돌멩이·금은 앱 덮개 창)."""
    s = wz.ws()
    hip = wz.F([0.0, -0.6, 0.6][i])
    sh = wz.shoulders("front", hip, 0.0)
    hc = wz.head_center("front", hip)
    chest = hc[1] + s["hry"] + s["th"] * 0.15
    r = max(4.0, s["hrx"] * 0.26)
    if i == 0:
        fork = (sh[1][0] + 4, chest + 2)
        arms = [("a", 16, 0.95), wz.reach(sh[1], (fork[0], fork[1] + r * 1.2), s["arm"], 1.0)]
        return wz.front(hip=hip, arms=arms, arm_bend=[(-1, 0.3), (1, 0.5)], eyes="happy", mouth="smirk", arms_front=True,
                        fx=sling_fx(fork, (fork[0], fork[1] - r * 0.6), r))
    fork = (64.0 + s["tw"] * 0.55, chest - 1)
    pouch = (64.0 - s["tw"] * 0.55, chest - r * 0.2)
    arms = [wz.reach(sh[0], (pouch[0] - (0 if i == 1 else 4), pouch[1] + 1), s["arm"], 1.0), wz.reach(sh[1], (fork[0], fork[1] + r * 1.2), s["arm"], 1.0)]
    return wz.front(hip=hip, arms=arms, arm_bend=[(1, 0.5), (-1, 0.5)], eyes="wink" if i == 1 else "happy", mouth="smirk" if i == 1 else "big",
                    open_hand=(i == 2, False), arms_front=True, fx=sling_fx(fork, pouch, r, shot=i == 2))


RASCAL_ANIMS = ["sneak", "poke", "toss", "laugh", "trip", "sling"]  # = Rust manifest::RASCAL_ANIMS
RASCAL_POSES = wz.poses_for(RASCAL_LOOK, {"sneak": rc_sneak, "poke": rc_poke, "toss": rc_toss, "laugh": rc_laugh, "trip": rc_trip, "sling": rc_sling})
SIZE = 0.85  # 해리·헤르미온느와 같은 꼬마 키

RASCAL = Species(
    id="rascal", name="말썽이", walk_speed=96, scale=1.0, base=HOODIE, back=HOODIE, belly=HOODIE, nose=wz.OUT, mouth="w",
    front_tail_color=HOODIE, tail_color=HOODIE, **dp.NO_COMMON_PARTS,
    specials=["climb", "slide", "lookup"] + wz.PRANK_ANIMS + RASCAL_ANIMS, stage_size=dict.fromkeys(STAGES, SIZE), stripe=CUFF,
    poses=RASCAL_POSES, outline=wz.OUT,
    stage_tweak={st: dict(fit=1.0, pale=0.0) for st in STAGES},
)


def register():
    """draw_pets.SPECIES에 말썽이를 등록함."""
    dp.SPECIES[RASCAL.id] = RASCAL


register()


def preview(by_stage, path, bg=(255, 255, 255)):
    """5단계 × 대표 동작 + 특기 동작 (밝은·어두운 바탕)."""
    names = [("idle", 0), ("walk", 0), ("run", 1), ("sit_front", 0), ("wave", 1), ("eat", 0), ("sleep", 0), ("hungry", 0), ("roll", 0),
             ("sneak", 0), ("poke", 1), ("toss", 1), ("toss", 2), ("laugh", 0), ("trip", 1), ("sling", 1), ("climb", 0), ("slide", 0)]
    rows = [(st, by_stage, st) for st in STAGES]
    dp.preview_poses([(bg, rows), ((40, 44, 52), rows)], names, path, zoom=("sit_front", "toss", "sling"), bg=bg)


def main():
    """시트·pet.json과 미리보기를 만듦."""
    root = Path(__file__).resolve().parent.parent
    pv = root / "tools" / "preview"
    pv.mkdir(exist_ok=True)
    by_stage = dp.at_frame(dp.write_species(RASCAL, root / "ui" / "pets" / RASCAL.id))
    preview(by_stage, pv / "stages_rascal.png")
    dp.preview_back(by_stage, pv / "climb_rascal.png")
    wz.preview_rows(by_stage, pv / "wizard_rascal.png", RASCAL_ANIMS + ["climb", "slide", "throw"])
    print("ok: rascal")


if __name__ == "__main__":
    main()
