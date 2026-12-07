"""카와이 펫 집 — draw_pets.py 엔진(슈퍼샘플 마스크·melt·외곽선·paint)으로 그린 128px 집, 단계마다 하나씩
+ 호박의 귀신의 집 + 루돌프·산타의 크리스마스 벽돌집 + 해리·헤르미온느·해그리드의 호그와트 성 + 볼드모트의 쓰러져 가는 나무집
+ 무쇠인간의 충전 스테이션 + 디멘터의 돌 동굴 + 박쥐인간의 검은 모던 하우스 + 펭귄의 이글루 + 흐물이의 네온 집
+ 거미인간의 거미줄 해먹 (펫이 json "lie" 자리에 누움) + 눈사람의 얼음성 (pet.json "house").

    python tools/draw_house.py  → ui/house/{house,haunted,xmas,castle,shack,charger,cave,modern,igloo,neon,hammock,icecastle}_<stage>{.png,_front.png,.json} + ui/house/xmas_smoke.png
                                  + ui/house/{house.png, house_front.png, house.json} (teenager 집 별칭)
                                  + tools/preview/house.png (teenager 집), tools/preview/houses.png (모든 단계 × 집)
                                  + tools/preview/haunted.png (모든 단계 × 귀신의 집 + 호박)
                                  + tools/preview/xmas_house.png (모든 단계 × 크리스마스 벽돌집 + 루돌프·산타)
                                  + tools/preview/castle_house.png (모든 단계 × 호그와트 성 + 해리·헤르미온느·해그리드)
                                  + tools/preview/shack_house.png (모든 단계 × 나무집 + 볼드모트·디멘터)
                                  + tools/preview/{charger,cave,modern}_house.png (모든 단계 × 충전 스테이션 + 무쇠인간 / 동굴 + 디멘터 / 모던 하우스 + 박쥐인간)
                                  + tools/preview/igloo_house.png (모든 단계 × 이글루 + 펭귄), tools/preview/neon_house.png (네온 집 + 흐물이)
                                  + tools/preview/hammock_house.png (모든 단계 × 거미줄 해먹 + 누운 거미인간)
                                  + tools/preview/icecastle_house.png (모든 단계 × 얼음성 + 눈사람)
    python tools/draw_house.py xmas → 크리스마스 벽돌집만 · castle (또는 shack) → 호그와트 성·나무집만
                                  · charger (또는 cave, modern) → 충전 스테이션·동굴·모던 하우스만 · igloo → 이글루만 · neon → 네온 집만 · hammock → 거미줄 해먹만 · icecastle → 얼음성만

앱의 겹치기 순서: <art>.png → 문 사각형(<art>.json "door")으로 잘라낸 펫 → <art>_front.png
<art>_front.png는 펫 앞에 와야 하는 부분(문틀·아치 위 벽 모서리·문턱)만 담고, 문 안쪽은 투명하다.

크기: 그림은 모두 128×128에 그리고, 앱은 단계마다 128 × HOUSE_SCALE[stage]로 줄여 보인다.
문간 펫은 화면에서 DOOR_PET × 몸 배율(STAGE_SCALE) 크기 — 문 사각형은 단계마다 그 펫이 teenager 집과 같은 비율로
문을 채우도록 정했다 (문 너비 ≈ 52 × STAGE_SCALE / HOUSE_SCALE).
"""

import json
import math
import sys
from pathlib import Path

from PIL import Image, ImageChops

sys.path.insert(0, str(Path(__file__).resolve().parent))
from draw_pets import (EYE, LINE, OUTLINE, PINK, S, WHITE, C, E, L, T, aa, blank, drop_faint, grow, melt, mix, paint,  # noqa: E402
                       shapes, view)
from sprite_spec import FRAME, STAGE_SCALE, STAGES  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "ui" / "house"
PREVIEW = ROOT / "tools" / "preview" / "house.png"
PREVIEW_ALL = ROOT / "tools" / "preview" / "houses.png"
PREVIEW_HAUNTED = ROOT / "tools" / "preview" / "haunted.png"
PREVIEW_XMAS = ROOT / "tools" / "preview" / "xmas_house.png"
PREVIEW_CASTLE = ROOT / "tools" / "preview" / "castle_house.png"
PREVIEW_SHACK = ROOT / "tools" / "preview" / "shack_house.png"
PREVIEW_CHARGER = ROOT / "tools" / "preview" / "charger_house.png"
PREVIEW_CAVE = ROOT / "tools" / "preview" / "cave_house.png"
PREVIEW_IGLOO = ROOT / "tools" / "preview" / "igloo_house.png"
PREVIEW_NEON = ROOT / "tools" / "preview" / "neon_house.png"
PREVIEW_MODERN = ROOT / "tools" / "preview" / "modern_house.png"
PREVIEW_HAMMOCK = ROOT / "tools" / "preview" / "hammock_house.png"
PREVIEW_ICECASTLE = ROOT / "tools" / "preview" / "icecastle_house.png"

# 단계별 하우스 창 배율 (src-tauri/src/house.rs house_scale, ui/house.js HOUSE_SCALE와 같다)
HOUSE_SCALE = {"baby": 0.55, "kinder": 0.68, "child": 0.82, "teenager": 1.0, "adult": 1.12}
# 문간 펫 스프라이트 한 변 (화면 px, 몸 배율 1) — ui/house.js DOOR_PET와 같다 (teenager 문 52 → (52 - 2) / 0.7)
DOOR_PET = (52 - 2) / 0.7
# 문간 펫 발 숨김: 문 바닥 아래로 SILL_HIDE + 스프라이트 × FEET_PAD (ui/house.js와 같다)
SILL_HIDE = 6
FEET_PAD = 0.1
KINDS = ("house", "haunted", "xmas", "castle", "shack", "charger", "cave", "modern", "igloo", "neon", "hammock", "icecastle")

# ---- 색 ----
WALL = (255, 238, 212)
PLANK = mix(WALL, LINE, 0.18)
ROOF = (204, 108, 92)
ROOF_DARK = mix(ROOF, LINE, 0.35)
ROOF_LIGHT = mix(ROOF, WHITE, 0.25)
CHIMNEY = (222, 150, 124)
WOOD = (214, 160, 112)
WOOD_DARK = mix(WOOD, LINE, 0.35)
WOOD_LIGHT = mix(WOOD, WHITE, 0.3)
INSIDE = (92, 64, 62)
INSIDE_FLOOR = (118, 84, 76)
GLASS = (206, 230, 244)
CURTAIN = PINK
SMOKE = (246, 246, 250)
GRASS = (150, 204, 124)
GRASS_DARK = mix(GRASS, LINE, 0.3)
# 아기 버섯집
CAP = (248, 170, 186)
CAP_DARK = mix(CAP, LINE, 0.3)
STEM = (255, 244, 226)
MINT = (172, 222, 204)
# 꼬마 오두막
ROOF_BLUE = (132, 170, 214)
# 어른 집
ROOF_GREEN = (124, 170, 128)
FLAG = (246, 196, 92)
FLOWERS = [(246, 128, 150), (250, 206, 96), (166, 150, 230)]
# 귀신의 집 — 무섭지 않은 파스텔 보라·회청 + 따뜻한 주황 불빛
H_WALL = (184, 168, 222)
H_TURRET = (156, 172, 214)
H_ROOF = (118, 98, 166)
H_WOOD = (176, 128, 104)
H_WOOD_LIGHT = mix(H_WOOD, WHITE, 0.3)
H_INSIDE = (66, 52, 84)
H_INSIDE_FLOOR = (92, 72, 102)
H_BRICK = (164, 134, 160)
GLOW = (255, 186, 84)
GLOW_CORE = (255, 234, 150)
NIGHT_GLASS = (104, 112, 160)
WEB = (244, 242, 252)
PUMPKIN = (250, 150, 56)
PUMPKIN_DARK = mix(PUMPKIN, LINE, 0.3)
LEAF = (126, 172, 96)
BAT = (96, 80, 118)
H_GRASS = (146, 190, 136)

FLOOR = 122  # 모든 문의 바닥 (= 집 바닥)


def _door(cx, w, h):
    return dict(x=round(cx - w / 2), y=FLOOR - h, w=w, h=h)


# 문 사각형 (128 프레임 좌표). 위는 반원 아치, 아래는 집 바닥.
# 너비·높이 = teenager(52×62) × STAGE_SCALE / HOUSE_SCALE (펫이 문을 같은 비율로 채운다)
DOOR_SIZE = {"baby": (42, 51), "kinder": (46, 55), "child": (50, 59), "teenager": (52, 62), "adult": (54, 64)}
DOORS = {
    "house": {"baby": _door(64, *DOOR_SIZE["baby"]), "kinder": _door(49, *DOOR_SIZE["kinder"]),
              "child": _door(55, *DOOR_SIZE["child"]), "teenager": dict(x=30, y=60, w=52, h=62),
              "adult": _door(46, *DOOR_SIZE["adult"])},
}
# 호박(몸 배율 0.9)·유령(0.85, v0.7.0에 빠짐)도 고양이보다 좁아서, 같은 방법으로 잰 두 몸 폭의 평균 — 단계별
# 호박 0.60 / 0.68 / 0.75 / 0.84 / 0.82, 유령 0.58 / 0.63 / 0.66 / 0.71 / 0.71 (v0.3.10에 넓혔다가 크기와 함께 되돌렸다)
HAUNTED_FILL = {"baby": 0.59, "kinder": 0.65, "child": 0.71, "teenager": 0.78, "adult": 0.76}
HAUNTED_DOOR_SIZE = {s: (round(w * HAUNTED_FILL[s]), round(w * HAUNTED_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
HAUNTED_DOOR_X = {"baby": 56, "kinder": 46, "child": 46, "teenager": 44, "adult": 44}
DOORS["haunted"] = {s: _door(HAUNTED_DOOR_X[s], *HAUNTED_DOOR_SIZE[s]) for s in STAGES}
# 크리스마스 벽돌집 (문은 루돌프 0.9 · 산타 1.1일 때 잰 값 — 지금 루돌프 0.84는 그대로 들어가고, 1.65로 키운 산타는 꼭 맞게 찬다): 루돌프는 귀가 넓어 고양이보다 넓고
# 산타는 좁다 — 같은 방법으로 잰 두 몸 폭의 평균, 단계별 루돌프 1.11 / 1.13 / 1.14 / 1.13 / 1.00, 산타 0.67 / 0.69 / 0.71 / 0.75 / 0.88
XMAS_FILL = {"baby": 0.89, "kinder": 0.91, "child": 0.92, "teenager": 0.93, "adult": 0.94}
XMAS_DOOR_SIZE = {s: (round(w * XMAS_FILL[s]), round(w * XMAS_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
XMAS_DOOR_X = {"baby": 60, "kinder": 52, "child": 50, "teenager": 48, "adult": 46}
DOORS["xmas"] = {s: _door(XMAS_DOOR_X[s], *XMAS_DOOR_SIZE[s]) for s in STAGES}
DOOR = DOORS["house"]["teenager"]


def arch(x0, y0, x1, y1):
    """아치 모양 (위 반원 + 아래 사각)."""
    r = (x1 - x0) / 2
    return [E(x0, y0, x1, y0 + 2 * r), T((x0, y0 + r), (x1, y0 + r), (x1, y1), (x0, y1))]


def rrect(x0, y0, x1, y1, r):
    """둥근 사각형."""
    return [E(x0, y0, x0 + 2 * r, y0 + 2 * r), E(x1 - 2 * r, y0, x1, y0 + 2 * r), E(x0, y1 - 2 * r, x0 + 2 * r, y1),
            E(x1 - 2 * r, y1 - 2 * r, x1, y1), T((x0 + r, y0), (x1 - r, y0), (x1 - r, y1), (x0 + r, y1)),
            T((x0, y0 + r), (x1, y0 + r), (x1, y1 - r), (x0, y1 - r))]


def blob(img, fns, color, r=2.4, line=1.0, line_color=LINE, marks=()):
    """도형들을 녹여(r) 외곽선을 두르고 칠한다. marks는 이 조각 안으로 잘린다. 슈퍼샘플 마스크를 돌려준다."""
    m = shapes(fns)
    if r:
        m = melt(m, r)
    if line:
        paint(img, aa(grow(m, OUTLINE * line)), line_color)
    paint(img, aa(m), color)
    for mfns, mcolor in marks:
        paint(img, aa(shapes(mfns)), mcolor, clip=m)
    return m


def finish(img):
    """draw_pets.compose와 같은 마무리: 128로 줄이고 거의 투명한 찌꺼기를 지운다."""
    out = img.resize((FRAME, FRAME), Image.LANCZOS)
    drop_faint(out)
    return out


def paw(cx, cy, s=1.0):
    """발바닥 도장: 큰 패드 + 발가락 셋."""
    return [E(cx - 3.2 * s, cy - 0.6 * s, cx + 3.2 * s, cy + 3.6 * s),
            C(cx - 3.6 * s, cy - 2.6 * s, 1.4 * s), C(cx, cy - 4.0 * s, 1.5 * s), C(cx + 3.6 * s, cy - 2.6 * s, 1.4 * s)]


def tuft(cx, base, h=8, lean=0):
    """풀 한 포기: 끝이 둥근 잎 세 가닥."""
    return [L([(cx, base), (cx - 3.5 + lean, base - h * 0.7)], 2.6), L([(cx, base), (cx + lean, base - h)], 2.8),
            L([(cx, base), (cx + 3.5 + lean, base - h * 0.75)], 2.6), E(cx - 4.5, base - 3, cx + 4.5, base + 1.5)]


def flower(img, cx, cy, r, color, stem=0):
    """작은 꽃: (줄기) + 꽃잎 다섯 + 노란 가운데."""
    if stem:
        blob(img, [L([(cx, cy), (cx + 0.5, cy + stem)], 1.6)], GRASS, r=0, line=0.6)
        blob(img, [E(cx + 0.5, cy + stem * 0.55, cx + 6, cy + stem * 0.55 + 3.5)], GRASS, r=0, line=0.6)
    petals = [C(cx + r * 0.62 * math.cos(math.radians(-90 + 72 * i)), cy + r * 0.62 * math.sin(math.radians(-90 + 72 * i)),
                r * 0.48) for i in range(5)]
    blob(img, petals, color, r=0.3, line=0.7)
    paint(img, aa(shapes([C(cx, cy, r * 0.34)])), (255, 222, 120))


def grass_row(img, tufts):
    blob(img, [f for t in tufts for f in t], GRASS, r=0.6, line=0.85)


def doorway(img, d, frame=WOOD, frame_light=WOOD_LIGHT, inside=INSIDE, floor=INSIDE_FLOOR, frame_pad=4.5):
    """문틀 (아치 테두리) → 열린 문 안쪽 (어두운 집 안 + 은은한 바닥). 문 안쪽 마스크를 돌려준다."""
    x0, y0, x1, y1 = d["x"], d["y"], d["x"] + d["w"], FLOOR
    blob(img, arch(x0 - frame_pad, y0 - frame_pad, x1 + frame_pad, y1 + 1), frame, r=0,
         marks=[([L([(x0 - 2.2, y0 + d["w"] / 2), (x0 - 2.2, y1)], 1.0),
                  L([(x1 + 2.2, y0 + d["w"] / 2), (x1 + 2.2, y1)], 1.0)], frame_light)])
    return blob(img, arch(x0, y0, x1, y1), inside, r=0, line=0.7,
                marks=[([E(x0 - 6, y1 - 8, x1 + 6, y1 + 8)], floor),
                       ([E(x0 + 6, y0 + 3, x1 - 6, y0 + 22)], mix(inside, (0, 0, 0), 0.15))])


def door_sill(img, d, color=WOOD_LIGHT):
    """문턱 (펫 앞에 온다) — 외곽선까지 넓힌 마스크를 돌려준다."""
    x0, x1, y1 = d["x"], d["x"] + d["w"], FLOOR
    sill = blob(img, rrect(x0 - 7, y1 - 2.5, x1 + 7, y1 + 3.5, 2.8), color, r=0, line=0.9,
                marks=[([L([(x0 - 4, y1 - 1), (x1 + 4, y1 - 1)], 1.0)], WHITE)])
    return grow(sill, OUTLINE * 0.9)


def door_leaf(img, d, color=WOOD):
    """열린 문짝 (왼쪽 경첩, 바깥으로 젖혀져 비스듬히 보인다)."""
    x0, y0 = d["x"], d["y"]
    top = y0 + d["w"] * 0.12
    blob(img, [T((x0 - 15, top), (x0 - 4, top + 5), (x0 - 4, FLOOR - 1), (x0 - 15, FLOOR + 1))], color, r=0.8,
         marks=[([L([(x0 - 9.5, top + 6), (x0 - 9.5, FLOOR - 3)], 1.0)], mix(color, LINE, 0.35))])
    blob(img, [C(x0 - 6.5, (top + FLOOR) / 2 + 2, 1.5)], (236, 196, 112), r=0, line=0.5)


def round_window(img, cx, cy, r, curtain=CURTAIN, sill=True):
    """동그란 창문: 나무 테 → 유리 + 커튼 + 십자 창살 (+ 창턱)."""
    k = r / 12
    g = 8.6 * k
    blob(img, [C(cx, cy, r)], WOOD, r=0, line=0.9)
    blob(img, [C(cx, cy, g)], GLASS, r=0, line=0.6,
         marks=[([L([(cx, cy - g), (cx, cy + g)], 1.4), L([(cx - g, cy), (cx + g, cy)], 1.4)], WOOD),
                ([T((cx - 9 * k, cy - 10 * k), (cx - 2 * k, cy - 10 * k), (cx - 6 * k, cy), (cx - 10 * k, cy + 11 * k)),
                  E(cx - 11 * k, cy - 10 * k, cx - 4 * k, cy + 10 * k)], curtain),
                ([T((cx + 2 * k, cy - 10 * k), (cx + 9 * k, cy - 10 * k), (cx + 10 * k, cy + 11 * k), (cx + 6 * k, cy)),
                  E(cx + 4 * k, cy - 10 * k, cx + 11 * k, cy + 10 * k)], curtain),
                ([L([(cx + 2 * k, cy - 6 * k), (cx + 5 * k, cy - 7 * k)], 1.0)], WHITE)])
    if sill:
        blob(img, rrect(cx - 13 * k, cy + 12 * k, cx + 13 * k, cy + 16.5 * k, 2), WOOD, r=0, line=0.75)


def gable_roof(img, x0, x1, eave, top, color, trim=None):
    """둥근 박공 지붕 + 비늘 기와 (teenager 지붕과 같은 꼴, 크기만 다르다). 지붕 마스크를 돌려준다."""
    cx = (x0 + x1) / 2
    half = (x1 - x0) / 2
    roof = [T((x0, eave - 6), (cx - half * 0.33, top), (cx + half * 0.33, top), (x1, eave - 6), (x1, eave), (x0, eave)),
            E(cx - half * 0.5, top - 7, cx + half * 0.5, top + 24)]
    tiles = []
    for row, y in enumerate(range(eave - 5, top + 2, -11)):
        off = 6 if row % 2 else 0
        tiles += [E(x - 6 + off, y - 5, x + 6 + off, y + 5) for x in range(int(x0) + 6, int(x1), 12)]
    m = blob(img, roof, color, r=4.0,
             marks=[([L([(x0 + 4, eave - 0.5), (x1 - 4, eave - 0.5)], 3.0)], trim or mix(color, LINE, 0.35)),
                    (tiles, mix(color, LINE, 0.22)),
                    ([L([(cx - half * 0.38, top + 3), (cx - half * 0.12, top - 3)], 2.2)], mix(color, WHITE, 0.25))])
    with view(scale=1.0, lift=1.2):
        paint(img, aa(shapes(tiles)), color, clip=melt(shapes(roof), 4.0))
    return m


def plank_wall(img, x0, y0, x1, color=WALL, step=12):
    planks = [L([(x0 - 2, y), (x1 + 2, y)], 1.0) for y in range(int(y0) + 14, 124, step)]
    blob(img, rrect(x0, y0, x1, 124, 7), color, r=1.5, marks=[(planks, mix(color, LINE, 0.18))])


def chimney(img, x0, x1, top, bottom, puffs=1):
    blob(img, [T((x0, top + 5), (x1, top + 5), (x1, bottom), (x0, bottom))], CHIMNEY, r=1.0,
         marks=[([L([(x0, top + 12), (x1, top + 12)], 1.0), L([((x0 + x1) / 2, top + 5), ((x0 + x1) / 2, top + 12)], 1.0)],
                 mix(CHIMNEY, LINE, 0.3))])
    blob(img, rrect(x0 - 2.5, top, x1 + 2.5, top + 6.5, 2.5), mix(CHIMNEY, LINE, 0.15), r=0.8)
    cx = (x0 + x1) / 2
    clouds = [C(cx, top - 4.5, 3.2), C(cx + 6.5, top - 6.4, 2.4), C(cx - 5, top - 3.8, 2.0)]
    if puffs > 1:
        clouds += [C(cx + 3, top - 12, 3.4), C(cx + 9.5, top - 14, 2.6), C(cx - 2, top - 11, 2.2)]
    blob(img, clouds, SMOKE, r=0.8, line=0.75, line_color=mix(LINE, SMOKE, 0.45))


# =====================================================================
# 집 — 단계별
# =====================================================================
def draw_house_teenager():
    """지금의 집 (teenager). 그림은 바꾸지 않는다."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["house"]["teenager"]
    x0, y0, x1, y1 = d["x"], d["y"], d["x"] + d["w"], FLOOR
    with view(scale=1.0, lift=0):
        # 굴뚝 (지붕 뒤) + 연기 한 모금
        blob(img, [T((95, 17), (106, 17), (106, 40), (95, 40))], CHIMNEY, r=1.0,
             marks=[([L([(95, 24), (106, 24)], 1.0), L([(100.5, 17), (100.5, 24)], 1.0)], mix(CHIMNEY, LINE, 0.3))])
        blob(img, rrect(92.5, 12, 108.5, 18.5, 2.5), mix(CHIMNEY, LINE, 0.15), r=0.8)
        blob(img, [C(101, 7.5, 3.2), C(107.5, 5.6, 2.4), C(96, 8.2, 2.0)], SMOKE, r=0.8, line=0.75,
             line_color=mix(LINE, SMOKE, 0.45))

        # 벽 (가로 판자 무늬)
        planks = [L([(10, y), (118, y)], 1.0) for y in (66, 78, 90, 102, 114)]
        blob(img, rrect(12, 40, 116, 124, 7), WALL, r=1.5, marks=[(planks, PLANK)])

        # 지붕 — 둥근 박공 + 비늘 기와
        roof = [T((4, 50), (44, 12), (84, 12), (124, 50), (124, 56), (4, 56)), E(34, 5, 94, 36)]
        tiles = []
        for row, (y, xs) in enumerate([(51, range(10, 124, 12)), (40, range(22, 112, 12)), (29, range(34, 100, 12)),
                                       (18, range(46, 88, 12))]):
            tiles += [E(x - 6 + (6 if row % 2 else 0), y - 5, x + 6 + (6 if row % 2 else 0), y + 5) for x in xs]
        blob(img, roof, ROOF, r=4.0,
             marks=[([L([(8, 55.5), (120, 55.5)], 3.0)], ROOF_DARK), (tiles, mix(ROOF, LINE, 0.22)),
                    ([L([(40, 15), (56, 9)], 2.2)], ROOF_LIGHT)])
        # 기와 윗선만 남기도록 다시 바탕색으로 살짝 덮는다
        with view(scale=1.0, lift=1.2):
            paint(img, aa(shapes(tiles)), ROOF, clip=melt(shapes(roof), 4.0))

        # 열린 문짝 (왼쪽 경첩, 바깥으로 젖혀져 비스듬히 보인다)
        blob(img, [T((15, 66), (26, 71), (26, 121), (15, 123))], WOOD, r=0.8,
             marks=[([L([(20.5, 72), (20.5, 119)], 1.0)], WOOD_DARK)])
        blob(img, [C(23.5, 97, 1.5)], (236, 196, 112), r=0, line=0.5)

        # 문틀 (아치 테두리) → 열린 문 안쪽 (어두운 집 안 + 은은한 바닥)
        blob(img, arch(x0 - 4.5, y0 - 4.5, x1 + 4.5, y1 + 1), WOOD, r=0,
             marks=[([L([(x0 - 2.2, y0 + d["w"] / 2), (x0 - 2.2, y1)], 1.0),
                      L([(x1 + 2.2, y0 + d["w"] / 2), (x1 + 2.2, y1)], 1.0)], WOOD_LIGHT)])
        opening = blob(img, arch(x0, y0, x1, y1), INSIDE, r=0, line=0.7,
                       marks=[([E(x0 - 6, y1 - 8, x1 + 6, y1 + 8)], INSIDE_FLOOR),
                              ([E(x0 + 6, y0 + 3, x1 - 6, y0 + 22)], mix(INSIDE, (0, 0, 0), 0.15))])

        # 문 위 발바닥 간판 (지붕 처마에 매달림)
        blob(img, [L([(50, 50), (52, 45)], 1.0), L([(62, 50), (60, 45)], 1.0)], WOOD_DARK, r=0, line=0)
        blob(img, rrect(45, 48.5, 67, 58.5, 3.5), WOOD_LIGHT, r=0.6, line=0.85)
        paint(img, aa(shapes(paw(56, 54.2, 0.95))), (236, 136, 142))

        # 동그란 창문: 나무 테 → 유리 + 커튼 + 십자 창살
        blob(img, [C(101, 82, 12)], WOOD, r=0, line=0.9)
        blob(img, [C(101, 82, 8.6)], GLASS, r=0, line=0.6,
             marks=[([L([(101, 73), (101, 91)], 1.4), L([(92, 82), (110, 82)], 1.4)], WOOD),
                    ([T((92, 72), (99, 72), (95, 82), (91, 93)), E(90, 72, 97, 92)], CURTAIN),
                    ([T((103, 72), (110, 72), (111, 93), (107, 82)), E(105, 72, 112, 92)], CURTAIN),
                    ([L([(93.5, 75), (96, 88)], 0.8), L([(108.5, 75), (106, 88)], 0.8)], mix(CURTAIN, LINE, 0.25)),
                    ([L([(103, 76), (106, 75)], 1.0)], WHITE)])
        blob(img, rrect(88, 94, 114, 98.5, 2), WOOD, r=0, line=0.75)  # 창턱

        # 문턱 (펫 앞에 온다)
        sill = blob(img, rrect(x0 - 7, y1 - 2.5, x1 + 7, y1 + 3.5, 2.8), WOOD_LIGHT, r=0, line=0.9,
                    marks=[([L([(x0 - 4, y1 - 1), (x1 + 4, y1 - 1)], 1.0)], WHITE)])

        # 풀 포기 (바닥 가장자리)
        grass = [tuft(9, 125, 9, -1), tuft(17, 126, 7), tuft(110, 126, 8), tuft(119, 125, 9, 1), tuft(95, 126, 6.5)]
        blob(img, [f for t in grass for f in t], GRASS, r=0.6, line=0.85,
             marks=[([L([(9, 124), (8, 119)], 0.8), L([(119, 124), (120, 119)], 0.8)], GRASS_DARK)])
        sill_full = grow(sill, OUTLINE * 0.9)
    return img, opening, sill_full


def draw_house_baby():
    """아기 버섯집: 동글동글한 버섯 갓 지붕 + 커다란 둥근 문, 파스텔."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["house"]["baby"]
    with view(scale=1.0, lift=0):
        # 통통한 기둥 벽 (아래가 살짝 넓다)
        dots = [C(30, 92, 2.2), C(100, 100, 2.6), C(96, 82, 1.6), C(32, 110, 1.8)]
        blob(img, rrect(19, 52, 109, 124, 16), STEM, r=2.0,
             marks=[(dots, mix(STEM, CAP, 0.45))])
        # 버섯 갓: 큰 반타원, 아래 가장자리는 살짝 안으로 말린 띠
        cap = shapes([E(5, 6, 123, 104)])
        cap = ImageChops.multiply(cap, shapes([T((0, 0), (128, 0), (128, 64), (0, 64))]))
        cap = melt(ImageChops.lighter(cap, shapes(rrect(8, 54, 120, 68, 7))), 2.0)
        paint(img, aa(grow(cap, OUTLINE)), LINE)
        paint(img, aa(cap), CAP)
        spots = [E(22, 30, 38, 42), E(52, 15, 74, 29), E(86, 26, 102, 38), E(38, 47, 48, 55), E(98, 46, 108, 54),
                 E(66, 38, 78, 47), E(11, 50, 19, 57)]
        paint(img, aa(shapes(spots)), WHITE, clip=cap)
        paint(img, aa(shapes([L([(10, 63.5), (118, 63.5)], 3.2)])), CAP_DARK, clip=cap)
        paint(img, aa(shapes([L([(30, 22), (44, 13)], 2.4)])), mix(CAP, WHITE, 0.45), clip=cap)

        opening = doorway(img, d, frame=MINT, frame_light=mix(MINT, WHITE, 0.4))
        # 문 위 작은 하트 (갓 띠에 매달림)
        blob(img, [L([(64, 66), (64, 62)], 0.9)], WOOD_DARK, r=0, line=0)
        heart = [C(61.6, 64.6, 2.6), C(66.4, 64.6, 2.6), T((59.2, 65.5), (68.8, 65.5), (64, 70.5))]
        blob(img, heart, (246, 128, 150), r=0.4, line=0.7)

        sill = door_sill(img, d, color=mix(MINT, WHITE, 0.5))
        grass_row(img, [tuft(12, 125, 7, -1), tuft(19, 126, 5.5), tuft(112, 126, 6.5), tuft(118, 125, 7.5, 1)])
        flower(img, 103, 113, 5.0, FLOWERS[0], stem=8)
    return img, opening, sill


def draw_house_kinder():
    """꼬마 오두막: 작은 판자 오두막, 파란 지붕, 동그란 창문 하나."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["house"]["kinder"]
    with view(scale=1.0, lift=0):
        plank_wall(img, 16, 50, 112)
        gable_roof(img, 6, 122, 63, 20, ROOF_BLUE)
        door_leaf(img, d)
        opening = doorway(img, d)
        round_window(img, 95, 86, 11)
        sill = door_sill(img, d)
        grass_row(img, [tuft(10, 125, 8, -1), tuft(116, 125, 8, 1), tuft(107, 126, 6)])
    return img, opening, sill


def draw_house_child():
    """어린이 집: 지금 집과 비슷하지만 조금 단순하게 (굴뚝·간판 없음) + 지붕 위 작은 깃발."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["house"]["child"]
    with view(scale=1.0, lift=0):
        # 깃발 (지붕 뒤에서 솟은 깃대)
        blob(img, [L([(64, 26), (64, 5)], 1.6)], WOOD_DARK, r=0, line=0.6)
        blob(img, [T((65, 5.5), (82, 10), (65, 15.5))], FLAG, r=0.6, line=0.8,
             marks=[([C(70, 10.5, 1.8)], WHITE)])
        plank_wall(img, 12, 44, 116)
        gable_roof(img, 4, 124, 59, 17, ROOF)
        door_leaf(img, d)
        opening = doorway(img, d)
        round_window(img, 102, 84, 11.5)
        sill = door_sill(img, d)
        grass_row(img, [tuft(9, 125, 8, -1), tuft(118, 125, 8, 1), tuft(110, 126, 6.5)])
    return img, opening, sill


def draw_house_adult():
    """어른 집: 더 넓은 집, 꽃 상자 창문, 굴뚝 연기 두 모금."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["house"]["adult"]
    with view(scale=1.0, lift=0):
        chimney(img, 98, 110, 22, 44, puffs=2)
        plank_wall(img, 7, 40, 121)
        gable_roof(img, 4, 124, 54, 16, ROOF_GREEN)
        door_leaf(img, d)
        opening = doorway(img, d)
        # 발바닥 간판
        cx = d["x"] + d["w"] / 2
        blob(img, [L([(cx - 6, 48), (cx - 4, 44)], 1.0), L([(cx + 6, 48), (cx + 4, 44)], 1.0)], WOOD_DARK, r=0, line=0)
        blob(img, rrect(cx - 11, 46.5, cx + 11, 56.5, 3.5), WOOD_LIGHT, r=0.6, line=0.85)
        paint(img, aa(shapes(paw(cx, 52.2, 0.95))), (236, 136, 142))
        # 네모 창문 + 꽃 상자
        wx0, wy0, wx1, wy1 = 84, 64, 114, 90
        blob(img, rrect(wx0 - 3.5, wy0 - 3.5, wx1 + 3.5, wy1 + 3, 3), WOOD, r=0, line=0.9)
        blob(img, rrect(wx0, wy0, wx1, wy1, 2), GLASS, r=0, line=0.6,
             marks=[([L([((wx0 + wx1) / 2, wy0), ((wx0 + wx1) / 2, wy1)], 1.4), L([(wx0, 77), (wx1, 77)], 1.4)], WOOD),
                    ([T((wx0, wy0), (wx0 + 9, wy0), (wx0 + 4, 80), (wx0, wy1))], CURTAIN),
                    ([T((wx1 - 9, wy0), (wx1, wy0), (wx1, wy1), (wx1 - 4, 80))], CURTAIN),
                    ([L([(wx0 + 12, 69), (wx0 + 16, 68)], 1.0)], WHITE)])
        for i, fx in enumerate(range(wx0 + 1, wx1 + 2, 6)):
            flower(img, fx, 91 - (i % 2) * 2, 3.6, FLOWERS[i % 3])
        blob(img, rrect(wx0 - 5, 92, wx1 + 5, 101, 2.5), (196, 128, 96), r=0, line=0.85,
             marks=[([L([(wx0 - 2, 96.5), (wx1 + 2, 96.5)], 1.0)], mix((196, 128, 96), LINE, 0.3))])
        sill = door_sill(img, d)
        grass_row(img, [tuft(9, 125, 8, -1), tuft(119, 125, 8, 1), tuft(84, 126, 6.5), tuft(96, 126, 7)])
        flower(img, 108, 114, 4.4, FLOWERS[2], stem=7)
    return img, opening, sill


# =====================================================================
# 귀신의 집 — 호박의 집 (pet.json "house": "haunted"). 무섭지 않게: 삐뚤빼뚤 파스텔 보라 벽, 살짝 휜 지붕,
# 주황 불빛 다락 창, 금 간 창 속 작은 유령, 잭오랜턴, 거미줄 몇 가닥, 아치 나무 문
# =====================================================================
def faded(mask, k):
    """마스크를 k배로 옅게 (은은한 불빛 번짐)."""
    return mask.point(lambda v: int(v * k))


def crooked_wall(img, x0, x1, top, lean=2.5, color=H_WALL):
    """살짝 기운 판자 벽 (오른쪽이 조금 높고 바깥으로 기운다) + 기운 판자 줄 + 덧댄 헝겊 조각. 벽 마스크를 돌려준다."""
    planks = [L([(x0 - 2, y + 1.2), (x1 + 4, y - 1.2)], 1.0) for y in range(int(top) + 12, 124, 11)]
    px, py = x0 + (x1 - x0) * 0.2, top + (124 - top) * 0.55
    patch = rrect(px - 4, py - 3.5, px + 4, py + 3.5, 1.5)
    stitches = [L([(px - 4.5, py - 1.5), (px - 2.5, py - 1.5)], 0.8), L([(px + 2.5, py + 1.5), (px + 4.5, py + 1.5)], 0.8)]
    m = blob(img, [T((x0, 124), (x0 + lean * 0.4, top + 1.5), (x1 + lean, top - 1.5), (x1, 124))], color, r=1.8,
             marks=[(planks, mix(color, LINE, 0.16)), (patch, mix(color, WHITE, 0.3)), (stitches, mix(color, LINE, 0.4))])
    return m


def bent_roof(img, x0, x1, eave, top, lean, color=H_ROOF):
    """살짝 휜 뾰족 지붕 (마녀 모자처럼 끝이 기울어 동그랗게 말린다) + 비늘 기와. 지붕 마스크를 돌려준다."""
    cx = (x0 + x1) / 2
    w = x1 - x0
    tip = (cx + lean, top)
    roof = [T((x0 - 3, eave + 5), (x0 - 3, eave - 1), (cx - w * 0.16, top + w * 0.16), tip,
              (cx + w * 0.2, top + w * 0.2), (x1 + 3, eave - 3), (x1 + 3, eave + 3)),
            L([tip, (tip[0] + 4, top - 0.5), (tip[0] + 7, top + 2.5), (tip[0] + 7.5, top + 6)], 3.6)]
    tiles = []
    for row, y in enumerate(range(int(eave) - 4, int(top) + 12, -10)):
        off = 6 if row % 2 else 0
        tiles += [E(x - 6 + off, y - 5, x + 6 + off, y + 5) for x in range(int(x0) + 4, int(x1), 12)]
    rm = melt(shapes(roof), 2.6)
    m = blob(img, roof, color, r=2.6,
             marks=[([L([(x0, eave + 1.5), (x1, eave - 1.5)], 3.0)], mix(color, LINE, 0.35)),
                    (tiles, mix(color, LINE, 0.22)),
                    ([L([(cx - w * 0.12, top + w * 0.2), (cx - w * 0.02, top + w * 0.08)], 2.0)], mix(color, WHITE, 0.3))])
    with view(scale=1.0, lift=1.2):
        paint(img, aa(shapes(tiles)), color, clip=rm)
    blob(img, [C(tip[0] + 7.5, top + 7.5, 2.2)], GLOW_CORE, r=0, line=0.7)  # 말린 끝에 달린 작은 방울
    return m


def crooked_chimney(img, x0, x1, top, bottom):
    """기울어진 벽돌 굴뚝 + 보랏빛 연기 한 모금."""
    blob(img, [T((x0, bottom), (x1, bottom), (x1 + 2, top + 5), (x0 + 2, top + 5))], H_BRICK, r=1.0,
         marks=[([L([(x0, top + 12), (x1 + 2, top + 12)], 1.0), L([((x0 + x1) / 2 + 1.5, top + 5), ((x0 + x1) / 2 + 1.5, top + 12)], 1.0)],
                 mix(H_BRICK, LINE, 0.3))])
    blob(img, rrect(x0 - 1, top, x1 + 5, top + 6, 2.4), mix(H_BRICK, LINE, 0.15), r=0.8)
    cx = (x0 + x1) / 2 + 2
    blob(img, [C(cx, top - 4.5, 3.0), C(cx + 6, top - 7, 2.3), C(cx - 4.5, top - 3.5, 1.9)], (236, 230, 250), r=0.8,
         line=0.75, line_color=mix(LINE, WHITE, 0.4))


def glow_window(img, cx, cy, r, clip):
    """주황 불빛 동그란 다락 창: 은은한 번짐 → 나무 테 → 따뜻한 유리 + 십자 창살."""
    paint(img, faded(aa(shapes([C(cx, cy, r + 5)])), 0.35), GLOW, clip=clip)
    blob(img, [C(cx, cy, r)], H_WOOD, r=0, line=0.9)
    g = r * 0.72
    blob(img, [C(cx, cy, g)], GLOW, r=0, line=0.6,
         marks=[([C(cx - g * 0.2, cy - g * 0.15, g * 0.62)], GLOW_CORE),
                ([L([(cx, cy - g), (cx, cy + g)], 1.3), L([(cx - g, cy), (cx + g, cy)], 1.3)], H_WOOD)])


def mini_ghost(cx, cy, s):
    """작은 유령 실루엣 (둥근 머리 + 물결 자락)."""
    return [E(cx - 5 * s, cy - 6 * s, cx + 5 * s, cy + 4 * s), T((cx - 5 * s, cy - 1 * s), (cx + 5 * s, cy - 1 * s),
            (cx + 5 * s, cy + 5 * s), (cx - 5 * s, cy + 5 * s)),
            C(cx - 3.3 * s, cy + 5 * s, 1.75 * s), C(cx, cy + 5.4 * s, 1.75 * s), C(cx + 3.3 * s, cy + 5 * s, 1.75 * s)]


def cracked_window(img, x0, y0, x1, y1, ghost=True, board=False):
    """금 간 네모 창 (밤 유리) — 안에 손 흔드는 듯한 작은 유령 (+ 비스듬히 박은 판자 하나)."""
    blob(img, rrect(x0 - 3.5, y0 - 3.5, x1 + 3.5, y1 + 3, 3), H_WOOD, r=0, line=0.9)
    glass = blob(img, rrect(x0, y0, x1, y1, 2), NIGHT_GLASS, r=0, line=0.6,
                 marks=[([E(x0 + 2, y0 + 2, x1 - 2, y1 + 6)], mix(NIGHT_GLASS, GLOW, 0.18))])
    if ghost:
        gx, gy, s = x0 + (x1 - x0) * 0.38, y0 + (y1 - y0) * 0.5, (x1 - x0) / 26
        paint(img, aa(shapes(mini_ghost(gx, gy, s))), (246, 246, 255), clip=glass)
        paint(img, aa(shapes([C(gx - 1.8 * s, gy - 1.6 * s, 0.9 * s), C(gx + 1.8 * s, gy - 1.6 * s, 0.9 * s)])), EYE, clip=glass)
        paint(img, aa(shapes([E(gx - 3.6 * s, gy + 0.2 * s, gx - 2 * s, gy + 1.2 * s),
                              E(gx + 2 * s, gy + 0.2 * s, gx + 3.6 * s, gy + 1.2 * s)])), PINK, clip=glass)
    mx, my = (x0 + x1) / 2, (y0 + y1) / 2
    paint(img, aa(shapes([L([(mx, y0), (mx, y1)], 1.4), L([(x0, my), (x1, my)], 1.4)])), H_WOOD, clip=glass)
    # 금: 오른쪽 위 구석에서 지그재그
    crack = [(x1, y0 + 2), (x1 - 4, y0 + 5), (x1 - 3, y0 + 8), (x1 - 7, y0 + 11)]
    paint(img, aa(shapes([L(crack, 0.9), L([(x1 - 4, y0 + 5), (x1 - 8, y0 + 4)], 0.8)])), WEB, clip=glass)
    if board:
        blob(img, [L([(x0 - 4, y1 - 2), (x0 + (x1 - x0) * 0.55, y1 + 4)], 3.6)], H_WOOD_LIGHT, r=0, line=0.8,
             marks=[([C(x0 - 1.5, y1 - 0.6, 0.7), C(x0 + (x1 - x0) * 0.5, y1 + 2.8, 0.7)], LINE)])


def jack_o_lantern(img, cx, base, r):
    """웃는 잭오랜턴: 골이 진 통통한 호박 + 초록 꼭지·덩굴 + 노랗게 빛나는 세모 눈·지그재그 웃음."""
    h = r * 1.55
    top = base - h
    blob(img, [L([(cx, top + 2), (cx + 1.2, top - 2.5)], 2.4)], (120, 120, 72), r=0, line=0.6)
    blob(img, [E(cx + 1, top - 3, cx + 7, top + 1)], LEAF, r=0, line=0.6)
    body = [E(cx - r, top, cx + r * 0.25, base), E(cx - r * 0.25, top, cx + r, base), E(cx - r * 0.6, top - 0.5, cx + r * 0.6, base + 0.3)]
    blob(img, body, PUMPKIN, r=0.8, line=0.9,
         marks=[([L([(cx - r * 0.35, top + 2), (cx - r * 0.45, base - 2)], 0.9),
                  L([(cx + r * 0.35, top + 2), (cx + r * 0.45, base - 2)], 0.9)], PUMPKIN_DARK),
                ([L([(cx - r * 0.7, top + h * 0.3), (cx - r * 0.55, top + h * 0.18)], 1.2)], mix(PUMPKIN, WHITE, 0.4))])
    ey = top + h * 0.42
    s = r / 9
    eyes = [T((cx - 5.2 * s, ey + 2 * s), (cx - 1.6 * s, ey + 2 * s), (cx - 3.4 * s, ey - 1.8 * s)),
            T((cx + 1.6 * s, ey + 2 * s), (cx + 5.2 * s, ey + 2 * s), (cx + 3.4 * s, ey - 1.8 * s))]
    my = top + h * 0.68
    mouth = [T((cx - 5.5 * s, my - 1.5 * s), (cx + 5.5 * s, my - 1.5 * s), (cx + 3.5 * s, my + 2.4 * s), (cx - 3.5 * s, my + 2.4 * s))]
    paint(img, aa(grow(shapes(eyes + mouth), 0.6)), mix(PUMPKIN_DARK, LINE, 0.4))
    paint(img, aa(shapes(eyes + mouth)), (255, 222, 110))
    paint(img, aa(shapes([T((cx - 1.2 * s, my - 1.6 * s), (cx + 1.2 * s, my - 1.6 * s), (cx, my + 0.4 * s))])), PUMPKIN)  # 이빨


def bat(img, cx, cy, s=1.0, color=BAT, line_color=LINE):
    """파닥이는 아기 박쥐 (동그란 몸 + 물결 날개 + 하얀 눈). color·line_color: 몸빛·외곽선 (모던 하우스 풍향계는 검정)."""
    wings = []
    for d in (-1, 1):
        wings.append(T((cx, cy - 1 * s), (cx + d * 5 * s, cy - 5 * s), (cx + d * 12 * s, cy - 7 * s),
                       (cx + d * 11 * s, cy - 1 * s), (cx + d * 8.5 * s, cy + 0.5 * s), (cx + d * 7 * s, cy - 1 * s),
                       (cx + d * 5 * s, cy + 2.5 * s), (cx, cy + 1.5 * s)))
    body = [C(cx, cy, 3.4 * s), T((cx - 3 * s, cy - 1.5 * s), (cx - 2.4 * s, cy - 5.6 * s), (cx - 0.6 * s, cy - 2.6 * s)),
            T((cx + 3 * s, cy - 1.5 * s), (cx + 2.4 * s, cy - 5.6 * s), (cx + 0.6 * s, cy - 2.6 * s))]
    blob(img, wings + body, color, r=0, line=0.7, line_color=line_color)
    paint(img, aa(shapes([C(cx - 1.3 * s, cy - 0.4 * s, 0.85 * s), C(cx + 1.3 * s, cy - 0.4 * s, 0.85 * s)])), WHITE)


def cobweb(img, x, y, size, d, clip):
    """구석 거미줄 (d=1: 왼쪽 위 구석에서 오른쪽 아래로, d=-1: 오른쪽 위 구석에서 왼쪽 아래로)."""
    angles = [0, 30, 60, 90]
    spokes = [[(x + d * size * k * math.cos(math.radians(a)), y + size * k * math.sin(math.radians(a))) for a in angles]
              for k in (0.38, 0.68, 1.0)]
    lines = [L([(x, y), p], 0.8) for p in spokes[-1]] + [L(ring, 0.7) for ring in spokes]
    paint(img, aa(shapes(lines)), WEB, clip=clip)


def haunted_grass(img, tufts):
    blob(img, [f for t in tufts for f in t], H_GRASS, r=0.6, line=0.85)


def haunted_door(img, d):
    """아치 나무 문 (열린 문짝 + 나무 문틀) → 어두운 보랏빛 안쪽. 문 안쪽 마스크를 돌려준다."""
    door_leaf(img, d, color=H_WOOD)
    return doorway(img, d, frame=H_WOOD, frame_light=H_WOOD_LIGHT, inside=H_INSIDE, floor=H_INSIDE_FLOOR)


def draw_haunted_baby():
    """아기 귀신 오두막: 작은 기운 오두막 + 휜 지붕 + 불빛 다락 창 + 꼬마 잭오랜턴 + 박쥐 한 마리."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["haunted"]["baby"]
    with view(scale=1.0, lift=0):
        wall = crooked_wall(img, 26, 100, 70)
        roof = bent_roof(img, 20, 106, 74, 26, 8)
        glow_window(img, 62, 56, 7, roof)
        cobweb(img, 28, 78, 11, 1, wall)
        opening = haunted_door(img, d)
        sill = door_sill(img, d, color=H_WOOD_LIGHT)
        jack_o_lantern(img, 86, 121, 7)
        bat(img, 106, 26, 1.0)
        haunted_grass(img, [tuft(14, 125, 7, -1), tuft(21, 126, 5.5), tuft(112, 125, 7, 1)])
    return img, opening, sill


def draw_haunted_kinder():
    """꼬마 귀신의 집: 기운 굴뚝 + 다락 창 + 금 간 창 (박쥐가 날아다닌다)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["haunted"]["kinder"]
    with view(scale=1.0, lift=0):
        crooked_chimney(img, 88, 98, 28, 52)
        wall = crooked_wall(img, 18, 108, 62)
        roof = bent_roof(img, 10, 116, 66, 18, 9)
        glow_window(img, 62, 48, 8, roof)
        cracked_window(img, 80, 78, 102, 98, ghost=False)
        cobweb(img, 20, 70, 13, 1, wall)
        opening = haunted_door(img, d)
        sill = door_sill(img, d, color=H_WOOD_LIGHT)
        jack_o_lantern(img, 91, 121, 7.5)
        bat(img, 22, 26, 1.15)
        haunted_grass(img, [tuft(9, 125, 8, -1), tuft(116, 125, 8, 1), tuft(108, 126, 6)])
    return img, opening, sill


def draw_haunted_child():
    """어린이 귀신의 집: 금 간 창 속 작은 유령 + 거미줄 두 구석."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["haunted"]["child"]
    with view(scale=1.0, lift=0):
        crooked_chimney(img, 94, 104, 22, 48)
        wall = crooked_wall(img, 14, 112, 56)
        roof = bent_roof(img, 7, 119, 60, 14, 10)
        glow_window(img, 62, 42, 9, roof)
        cracked_window(img, 80, 70, 106, 94)
        cobweb(img, 16, 64, 14, 1, wall)
        cobweb(img, 114, 62, 11, -1, wall)
        opening = haunted_door(img, d)
        sill = door_sill(img, d, color=H_WOOD_LIGHT)
        jack_o_lantern(img, 93, 121, 8)
        bat(img, 20, 22, 1.2)
        haunted_grass(img, [tuft(11, 125, 8, -1), tuft(117, 125, 8, 1), tuft(109, 126, 6.5)])
    return img, opening, sill


def draw_haunted_teenager():
    """귀신의 집: 휜 지붕 + 굴뚝 + 불빛 다락 창 + 판자 박은 금 간 창 속 유령 + 잭오랜턴 + 박쥐 둘."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["haunted"]["teenager"]
    with view(scale=1.0, lift=0):
        crooked_chimney(img, 94, 105, 18, 44)
        wall = crooked_wall(img, 12, 114, 50)
        roof = bent_roof(img, 7, 120, 56, 9, 11)
        glow_window(img, 62, 37, 10, roof)
        cracked_window(img, 80, 64, 108, 92, board=True)
        cobweb(img, 14, 58, 16, 1, wall)
        cobweb(img, 116, 56, 12, -1, wall)
        opening = haunted_door(img, d)
        sill = door_sill(img, d, color=H_WOOD_LIGHT)
        jack_o_lantern(img, 94, 121, 9)
        bat(img, 20, 18, 1.3)
        bat(img, 108, 13, 0.9)
        haunted_grass(img, [tuft(11, 125, 8, -1), tuft(117, 125, 8, 1), tuft(109, 126, 6.5)])
    return img, opening, sill


def draw_haunted_adult():
    """어른 귀신의 집: 더 넓은 집 + 회청색 뾰족탑(금 간 창 속 유령) + 잭오랜턴 둘 + 박쥐 둘."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["haunted"]["adult"]
    with view(scale=1.0, lift=0):
        crooked_chimney(img, 16, 26, 26, 50)
        wall = crooked_wall(img, 8, 94, 54, lean=1.5)
        roof = bent_roof(img, 8, 96, 60, 16, 8)
        glow_window(img, 52, 41, 9, roof)
        cobweb(img, 10, 62, 15, 1, wall)
        # 뾰족탑 (오른쪽, 집 지붕 앞)
        tower = crooked_wall(img, 88, 120, 38, lean=1.0, color=H_TURRET)
        tower_roof = bent_roof(img, 84, 119, 42, 6, 6)
        glow_window(img, 104, 28, 5.5, tower_roof)
        cracked_window(img, 94, 56, 114, 78)
        glow_window(img, 104, 96, 5.5, tower)
        opening = haunted_door(img, d)
        sill = door_sill(img, d, color=H_WOOD_LIGHT)
        jack_o_lantern(img, 79, 121, 8.5)
        jack_o_lantern(img, 112, 122, 6)
        bat(img, 72, 12, 1.15)
        bat(img, 15, 14, 1.0)
        haunted_grass(img, [tuft(11, 125, 8, -1), tuft(118, 125, 7, 1), tuft(96, 126, 6)])
    return img, opening, sill


HAUNTED_DRAW = {"baby": draw_haunted_baby, "kinder": draw_haunted_kinder, "child": draw_haunted_child,
                "teenager": draw_haunted_teenager, "adult": draw_haunted_adult}


# =====================================================================
# 크리스마스 벽돌집 — 루돌프·산타의 집 (pet.json "house": "xmas"). 빨간 벽돌 오두막 + 지붕에 소복이 쌓인 눈(처마 끝으로
# 동글동글 흘러내림) + 눈 모자 쓴 벽돌 굴뚝 + 따뜻하게 불 켜진 창 + 열린 초록 문짝의 리스 + (큰 단계) 꼬마 눈사람·꼬마전구.
# 굴뚝 연기는 그림에 넣지 않고 앱이 따로 피운다: ui/house/xmas_smoke.png 한 모금을 ui/house.js가 굴뚝 위(<art>.json "smoke")에서
# 계속 피워 올린다 (CSS 반복 애니메이션).
# =====================================================================
X_BRICK = (214, 96, 86)
X_BRICK_LIGHT = mix(X_BRICK, WHITE, 0.22)
X_MORTAR = (246, 196, 180)
X_ROOF = (150, 86, 78)
X_SNOW = (255, 255, 255)
X_SNOW_SHADE = (220, 232, 248)
X_SNOW_LINE = (150, 170, 200)
X_WOOD = (176, 120, 90)
X_WOOD_LIGHT = mix(X_WOOD, WHITE, 0.3)
X_DOOR = (96, 160, 110)
X_INSIDE = (104, 62, 56)
X_INSIDE_FLOOR = (140, 86, 70)
X_WARM = (255, 206, 110)
X_WARM_CORE = (255, 240, 186)
X_WREATH = (92, 164, 104)
X_BERRY = (232, 64, 72)
X_SMOKE = (92, 92, 104)
X_SMOKE_LIGHT = (140, 140, 152)
X_BULBS = [(240, 82, 86), (252, 204, 84), (110, 190, 130), (120, 170, 236)]
X_CARROT = (246, 150, 70)
X_SCARF = (232, 72, 72)


def snow_blob(img, fns, r=1.2, line=0.8, shade=None):
    """흰 눈 덩어리 (연한 파란 외곽선 + 아래쪽 그늘)."""
    return blob(img, fns, X_SNOW, r=r, line=line, line_color=X_SNOW_LINE, marks=[shade] if shade else ())


def brick_wall(img, x0, x1, top):
    """빨간 벽돌 벽 (가로 줄눈 + 엇갈린 세로 줄눈). 벽 마스크를 돌려준다."""
    rows = [L([(x0 - 2, y), (x1 + 2, y)], 0.9) for y in range(int(top) + 8, 124, 8)]
    verts = []
    for k, y in enumerate(range(int(top) + 8, 124, 8)):
        off = 6 if k % 2 else 0
        verts += [L([(x, y - 8), (x, y)], 0.9) for x in range(int(x0) + 4 + off, int(x1) - 2, 12)]
    hl = [L([(x + 2, y - 5.5), (x + 6, y - 5.5)], 1.1) for k, y in enumerate(range(int(top) + 16, 124, 16))
          for x in range(int(x0) + 8 + (k % 2) * 12, int(x1) - 8, 24)]
    return blob(img, rrect(x0, top, x1, 124, 5), X_BRICK, r=1.5, marks=[(rows + verts, X_MORTAR), (hl, X_BRICK_LIGHT)])


def snowy_roof(img, x0, x1, eave, top):
    """비늘 기와 박공 지붕 위에 소복한 눈 (기와 한 줄만 보이고, 처마 끝으로 동글동글 흘러내림). 지붕 마스크를 돌려준다."""
    cx, half = (x0 + x1) / 2, (x1 - x0) / 2
    m = gable_roof(img, x0, x1, eave, top, X_ROOF)
    se = eave - 9
    snow = [T((x0 + 2, se - 6), (cx - half * 0.33, top - 3), (cx + half * 0.33, top - 3), (x1 - 2, se - 6), (x1 - 2, se), (x0 + 2, se)),
            E(cx - half * 0.52, top - 9, cx + half * 0.52, top + 20)]
    drips = []
    for k, x in enumerate(range(int(x0) + 7, int(x1) - 4, 9)):
        drips.append(C(x, se + 0.5, 4.0 if k % 2 else 3.4))
        if k % 3 == 1:
            drips.append(L([(x, se), (x, se + 7 + (k % 2) * 2)], 4.4))
    shade = ([E(x0 - 4, se - 3, x1 + 4, se + 14)], X_SNOW_SHADE)
    snow_blob(img, snow + drips, r=2.2, line=0.85, shade=shade)
    paint(img, aa(shapes([L([(cx - half * 0.36, top + 2), (cx - half * 0.12, top - 4)], 2.0)])), WHITE)
    return m


def brick_chimney(img, x0, x1, top, bottom):
    """눈 모자 쓴 벽돌 굴뚝 (지붕 눈 위에 서고 뿌리는 눈 더미에 묻힌다). 연기가 피어오르는 점 (굴뚝 입구 가운데)을 돌려준다."""
    rows = [L([(x0 - 1, y), (x1 + 1, y)], 0.9) for y in range(int(top) + 10, int(bottom), 6)]
    verts = [L([((x0 + x1) / 2 + (3 if k % 2 else -2), y - 6), ((x0 + x1) / 2 + (3 if k % 2 else -2), y)], 0.9)
             for k, y in enumerate(range(int(top) + 10, int(bottom), 6))]
    blob(img, [T((x0, top + 4), (x1, top + 4), (x1, bottom), (x0, bottom))], X_BRICK, r=1.0, marks=[(rows + verts, X_MORTAR)])
    blob(img, rrect(x0 - 2.5, top, x1 + 2.5, top + 6, 2.4), mix(X_BRICK, LINE, 0.15), r=0.8)
    snow_blob(img, [E(x0 - 3.5, top - 3.5, x1 + 3.5, top + 3), C(x0 - 1, top + 2.5, 2.4), C(x1 + 1.5, top + 3.4, 2.0)], r=0.8,
              line=0.75, shade=([E(x0 - 4, top, x1 + 4, top + 6)], X_SNOW_SHADE))
    snow_blob(img, [E(x0 - 6, bottom - 5, x1 + 6, bottom + 2)], r=0.8, line=0.75)
    return ((x0 + x1) / 2, top - 3)


def warm_window(img, x0, y0, x1, y1):
    """따뜻하게 불 켜진 네모 창: 나무 테 → 노란 불빛 유리 + 십자 창살 + 창틀 위·창턱의 눈."""
    blob(img, rrect(x0 - 3.5, y0 - 3.5, x1 + 3.5, y1 + 3, 3), X_WOOD, r=0, line=0.9)
    glass = blob(img, rrect(x0, y0, x1, y1, 2), X_WARM, r=0, line=0.6,
                 marks=[([E(x0 + 1, y0 + 1, x1 - 4, y1 - 3)], X_WARM_CORE)])
    mx, my = (x0 + x1) / 2, (y0 + y1) / 2
    paint(img, aa(shapes([L([(mx, y0), (mx, y1)], 1.5), L([(x0, my), (x1, my)], 1.5)])), X_WOOD, clip=glass)
    paint(img, aa(shapes([T((x0, y0), (x0 + 6, y0), (x0 + 3, y1 * 0.4 + y0 * 0.6), (x0, y1)),
                          T((x1, y0), (x1 - 6, y0), (x1 - 3, y1 * 0.4 + y0 * 0.6), (x1, y1))])), (246, 140, 150), clip=glass)
    snow_blob(img, [E(x0 - 5, y1 + 1, x1 + 5, y1 + 6.5), C(x0 - 2, y1 + 5, 2.2), C(x1 - 4, y1 + 6, 2.0)], r=0.6, line=0.7,
              shade=([E(x0 - 6, y1 + 4, x1 + 6, y1 + 9)], X_SNOW_SHADE))
    snow_blob(img, [E(x0 - 4.5, y0 - 6.5, x1 + 4.5, y0 - 1.5)], r=0.6, line=0.7)


def wreath(img, cx, cy, r):
    """초록 리스 + 빨간 열매 + 빨간 리본."""
    leaves = [C(cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a)), r * 0.42) for a in range(0, 360, 40)]
    ring = blob(img, leaves, X_WREATH, r=0.3, line=0.7)
    paint(img, aa(shapes([C(cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a)), r * 0.16)
                          for a in (200, 280, 330, 60)])), X_BERRY, clip=ring)
    bx, by = cx, cy + r * 0.9
    blob(img, [T((bx, by), (bx - r * 0.8, by - r * 0.45), (bx - r * 0.8, by + r * 0.45)), T((bx, by), (bx + r * 0.8, by - r * 0.45),
               (bx + r * 0.8, by + r * 0.45)), C(bx, by, r * 0.24)], X_BERRY, r=0, line=0.6)


def snowman(img, cx, base, s):
    """꼬마 눈사람: 몸 + 머리 (석탄 눈, 당근 코, 볼터치) + 빨간 목도리 + 나뭇가지 팔."""
    rb, rh = 9 * s, 6.4 * s
    by, hy = base - rb, base - 2 * rb - rh + 2.5 * s
    blob(img, [L([(cx - rb * 0.8, by - rb * 0.3), (cx - rb * 1.4, by - rb * 0.9)], 1.4),
               L([(cx + rb * 0.8, by - rb * 0.3), (cx + rb * 1.3, by - rb * 1.0)], 1.4)], X_WOOD, r=0, line=0.5)
    snow_blob(img, [C(cx, by, rb), C(cx, hy, rh)], r=0.6, line=0.85,
              shade=([E(cx - rb * 1.2, by + rb * 0.2, cx + rb * 1.2, by + rb * 1.5)], X_SNOW_SHADE))
    paint(img, aa(shapes([C(cx - 2.2 * s, hy - 1 * s, 0.95 * s), C(cx + 2.2 * s, hy - 1 * s, 0.95 * s),
                          C(cx, by - 2.5 * s, 0.9 * s), C(cx, by + 1.5 * s, 0.9 * s)])), EYE)
    paint(img, aa(shapes([T((cx, hy + 0.4 * s), (cx + 5 * s, hy + 1.4 * s), (cx, hy + 2.2 * s))])), X_CARROT)
    paint(img, aa(shapes([E(cx - 4.6 * s, hy + 1.6 * s, cx - 2.4 * s, hy + 2.8 * s), E(cx + 2.6 * s, hy + 1.6 * s, cx + 4.8 * s, hy + 2.8 * s)])), PINK)
    blob(img, [L([(cx - rh * 0.95, hy + rh * 0.78), (cx + rh * 0.95, hy + rh * 0.78)], 2.8 * s),
               L([(cx + rh * 0.4, hy + rh * 0.8), (cx + rh * 0.7, hy + rh * 1.8)], 2.4 * s)], X_SCARF, r=0, line=0.6)


def snow_ground(img, x0, x1, gaps=()):
    """바닥에 쌓인 눈 더미 (문 앞은 비운다)."""
    mounds = []
    x = x0
    k = 0
    while x <= x1:
        if not any(a <= x <= b for a, b in gaps) and 12 <= x <= 116:  # 1px 투명 여백 안
            h = 5.5 + (k % 3) * 1.6
            mounds.append(E(x - 9, 124 - h, x + 9, 127))
        x += 10
        k += 1
    if mounds:
        snow_blob(img, mounds, r=1.0, line=0.8, shade=([E(x0 - 12, 123.5, x1 + 12, 132)], X_SNOW_SHADE))


def fairy_lights(img, x0, x1, y, sag=3.0):
    """처마 아래 꼬마전구 줄 (늘어진 전선 + 알록달록 전구)."""
    n = max(2, int((x1 - x0) // 12))
    bulbs, wire = [], []
    for i in range(n):
        a, b = (x0 + (x1 - x0) * i / n, y), (x0 + (x1 - x0) * (i + 1) / n, y)
        mid = ((a[0] + b[0]) / 2, y + sag)
        wire.append(L([a, mid, b], 0.9))
        bulbs.append((mid[0], mid[1] + 2.4, X_BULBS[i % len(X_BULBS)]))
    paint(img, aa(shapes(wire)), mix(LINE, X_WREATH, 0.4))
    for bx, by, col in bulbs:
        blob(img, [E(bx - 1.9, by - 2.4, bx + 1.9, by + 2.6)], col, r=0, line=0.55)
        paint(img, aa(shapes([C(bx - 0.6, by - 0.9, 0.7)])), WHITE)


def xmas_door(img, d):
    """열린 초록 문짝 (리스 달림) + 나무 문틀 → 따뜻한 집 안. 문 안쪽 마스크를 돌려준다."""
    door_leaf(img, d, color=X_DOOR)
    top = d["y"] + d["w"] * 0.12
    wreath(img, d["x"] - 9.5, top + (FLOOR - top) * 0.32, 4.0)
    return doorway(img, d, frame=X_WOOD, frame_light=X_WOOD_LIGHT, inside=X_INSIDE, floor=X_INSIDE_FLOOR)


# 단계별 벽돌집 — wall: (x0, x1, 위) · roof: (x0, x1, 처마, 꼭대기) · chimney: (x0, x1, 위, 아래) · windows · snowman: (x, 크기) · lights
XMAS_PLAN = {
    "baby": dict(wall=(28, 100, 72), roof=(20, 108, 78, 40), chimney=(82, 90, 38, 60), windows=[(86, 88, 96, 98)],
                 snowman=None, lights=False),
    "kinder": dict(wall=(20, 108, 64), roof=(12, 116, 70, 30), chimney=(88, 97, 26, 53), windows=[(85, 80, 101, 96)],
                   snowman=None, lights=False),
    "child": dict(wall=(14, 114, 58), roof=(6, 122, 64, 24), chimney=(92, 102, 19, 47), windows=[(83, 72, 105, 92)],
                  snowman=(111, 0.62), lights=True),
    "teenager": dict(wall=(10, 118, 52), roof=(3, 125, 58, 19), chimney=(94, 105, 13, 43), windows=[(83, 66, 107, 88)],
                     snowman=(110, 0.72), lights=True),
    "adult": dict(wall=(6, 122, 48), roof=(4, 124, 54, 15), chimney=(96, 108, 9, 39), windows=[(80, 62, 97, 80), (104, 62, 119, 80)],
                  snowman=(108, 0.8), lights=True),
}


def draw_xmas(stage):
    """크리스마스 벽돌집 한 단계 → (캔버스, 문 안쪽, 문턱). 연기 점은 XMAS_SMOKE[stage]에 둔다."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["xmas"][stage]
    p = XMAS_PLAN[stage]
    with view(scale=1.0, lift=0):
        brick_wall(img, *p["wall"])
        snowy_roof(img, *p["roof"])
        XMAS_SMOKE[stage] = brick_chimney(img, *p["chimney"])
        if p["lights"]:
            fairy_lights(img, p["wall"][0] + 4, p["wall"][1] - 4, p["roof"][2] + 2.5)
        for w in p["windows"]:
            warm_window(img, *w)
        opening = xmas_door(img, d)
        sill = door_sill(img, d, color=X_WOOD_LIGHT)
        if p["snowman"]:
            snowman(img, p["snowman"][0], 124, p["snowman"][1] * 1.4)
        gap = (d["x"] - 18, d["x"] + d["w"] + 9)
        sm = (p["snowman"][0] - 12, 128) if p["snowman"] else (999, 999)
        snow_ground(img, p["wall"][0] - 4, p["wall"][1] + 4, gaps=(gap, sm))
    return img, opening, sill


# =====================================================================
# 🏰 호그와트 성 — 해리·헤르미온느·해그리드의 집 (pet.json "house": "castle"). 연보랏빛 돌 성채 (톱니 성가퀴) + 뾰족 지붕 첨탑 여럿
# (단계가 클수록 많고 높다) + 노랗게 불 켜진 작은 아치 창 + 첨탑 끝 그리핀도르 깃발 (진홍·금) + 큰 아치 나무 문.
# =====================================================================
K_STONE = (214, 208, 230)
K_STONE_DARK = mix(K_STONE, LINE, 0.2)
K_STONE_BACK = mix(K_STONE, (150, 150, 190), 0.3)
K_ROOF = (96, 108, 176)
K_ROOF_BACK = mix(K_ROOF, (60, 60, 110), 0.25)
K_WOOD = (170, 118, 86)
K_WOOD_LIGHT = mix(K_WOOD, WHITE, 0.3)
K_INSIDE = (84, 62, 70)
K_INSIDE_FLOOR = (112, 84, 82)
K_RED = (196, 52, 64)
K_GOLD = (244, 196, 72)

# 단계별 성 — keep: (x0, x1, 위) · towers: (가운데, 폭, 몸 위, 지붕 끝, 앞?) — 뒤 첨탑은 성채 뒤, 앞 첨탑은 성채 모서리 앞
CASTLE_PLAN = {
    "baby": dict(keep=(38, 90, 76), towers=[(64, 20, 56, 30, False), (36, 16, 70, 46, True), (92, 16, 70, 46, True)]),
    "kinder": dict(keep=(32, 96, 70), towers=[(64, 22, 48, 20, False), (30, 18, 62, 36, True), (98, 18, 62, 36, True)]),
    "child": dict(keep=(28, 100, 66), towers=[(48, 18, 46, 20, False), (82, 18, 42, 14, False), (24, 20, 58, 30, True),
                                              (104, 20, 58, 30, True)]),
    "teenager": dict(keep=(24, 104, 62), towers=[(64, 24, 34, 6, False), (40, 16, 46, 22, False), (88, 16, 46, 22, False),
                                                 (21, 20, 54, 26, True), (107, 20, 54, 26, True)]),
    "adult": dict(keep=(20, 108, 58), towers=[(64, 26, 30, 4, False), (38, 18, 40, 14, False), (90, 18, 40, 14, False),
                                              (18, 20, 48, 20, True), (110, 20, 48, 20, True)]),
}
CASTLE_FILL = {"baby": 0.78, "kinder": 0.78, "child": 0.78, "teenager": 0.8, "adult": 0.83}
CASTLE_DOOR_SIZE = {s: (round(w * CASTLE_FILL[s]), round(w * CASTLE_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
DOORS["castle"] = {s: _door(64, *CASTLE_DOOR_SIZE[s]) for s in STAGES}


def stone_marks(x0, x1, top, bottom=124, step=8):
    """돌 블록 줄눈: 가로 줄 + 엇갈린 세로 토막."""
    rows = [L([(x0 - 2, y), (x1 + 2, y)], 0.8) for y in range(int(top) + step, int(bottom), step)]
    verts = []
    for k, y in enumerate(range(int(top) + step, int(bottom), step)):
        off = 5 if k % 2 else 0
        verts += [L([(x, y - step), (x, y)], 0.8) for x in range(int(x0) + 4 + off, int(x1) - 2, 10)]
    return rows + verts


def castle_keep(img, x0, x1, top):
    """성채: 돌 벽 + 위 톱니 성가퀴. 벽 마스크를 돌려준다."""
    merlons = [T((x, top - 5), (x + 5, top - 5), (x + 5, top + 1), (x, top + 1)) for x in range(int(x0) + 1, int(x1) - 4, 9)]
    return blob(img, [T((x0, top), (x1, top), (x1, 124), (x0, 124))] + merlons, K_STONE, r=0.9,
                marks=[(stone_marks(x0, x1, top), K_STONE_DARK),
                       ([L([(x0 + 3, top + 3), (x0 + 14, top + 3)], 1.2)], mix(K_STONE, WHITE, 0.4))])


def lit_arch_window(img, cx, cy, w, h, frame=K_STONE_DARK):
    """불 켜진 작은 아치 창 (노란 불빛 + 세로 창살)."""
    x0, x1, y0, y1 = cx - w / 2, cx + w / 2, cy - h / 2, cy + h / 2
    blob(img, arch(x0 - 1.6, y0 - 1.6, x1 + 1.6, y1 + 1.2), frame, r=0, line=0.7)
    glass = blob(img, arch(x0, y0, x1, y1), GLOW, r=0, line=0.5, marks=[([E(x0, y0, x1 - w * 0.3, y1 - h * 0.25)], GLOW_CORE)])
    if w >= 5:
        paint(img, aa(shapes([L([(cx, y0 + w * 0.4), (cx, y1)], 0.9)])), mix(GLOW, LINE, 0.45), clip=glass)


def pennant(img, x, y, s=1.0):
    """첨탑 끝 깃대 + 진홍 바탕에 금 줄무늬 삼각 깃발."""
    blob(img, [L([(x, y), (x, y - 7 * s)], 1.0)], mix(LINE, WHITE, 0.3), r=0, line=0.4)
    top = y - 7 * s
    flag = blob(img, [T((x, top), (x + 8 * s, top + 2.2 * s), (x, top + 4.4 * s))], K_RED, r=0, line=0.6)
    paint(img, aa(shapes([L([(x + 0.5, top + 2.2 * s), (x + 6 * s, top + 2.2 * s)], 1.1 * s)])), K_GOLD, clip=flag)


def castle_tower(img, cx, w, top, tip, front=True):
    """첨탑: 둥근 돌 몸통 + 뾰족 고깔 지붕 (비늘 줄) + 불 켜진 창 + 끝에 깃발. 뒤 첨탑은 조금 흐린 빛."""
    stone = K_STONE if front else K_STONE_BACK
    roof = K_ROOF if front else K_ROOF_BACK
    x0, x1 = cx - w / 2, cx + w / 2
    blob(img, [T((x0, top), (x1, top), (x1, 124), (x0, 124))], stone, r=0.8,
         marks=[(stone_marks(x0, x1, top + 2), mix(stone, LINE, 0.2))])
    eave = top + 3
    cone = [T((x0 - 3.5, eave), (cx - 1.2, tip + 1.5), (cx, tip), (cx + 1.2, tip + 1.5), (x1 + 3.5, eave)),
            E(x0 - 4, eave - 3, x1 + 4, eave + 3)]
    rows = [L([(cx - (y - tip) / (eave - tip) * (w / 2 + 3), y), (cx + (y - tip) / (eave - tip) * (w / 2 + 3), y)], 0.8)
            for y in range(int(tip) + 7, int(eave) - 1, 6)]
    blob(img, cone, roof, r=0.6, marks=[(rows, mix(roof, LINE, 0.25)),
                                        ([L([(cx - w * 0.18, eave - 4), (cx - 1.5, tip + 6)], 1.4)], mix(roof, WHITE, 0.3))])
    wh = min(10.0, max(5.0, w * 0.42))
    lit_arch_window(img, cx, top + 6 + wh / 2 + (124 - top) * 0.12, wh * 0.62, wh, frame=mix(stone, LINE, 0.3))
    if tip >= 10:
        pennant(img, cx, tip + 0.5, 0.8 if w < 20 else 1.0)


def castle_door(img, d):
    """아치 나무 문 (열린 문짝) + 돌 문틀 → 따뜻한 성 안. 문 안쪽 마스크를 돌려준다."""
    door_leaf(img, d, color=K_WOOD)
    return doorway(img, d, frame=K_STONE_DARK, frame_light=K_STONE, inside=K_INSIDE, floor=K_INSIDE_FLOOR)


def draw_castle(stage):
    """호그와트 성 한 단계 → (캔버스, 문 안쪽, 문턱)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["castle"][stage]
    p = CASTLE_PLAN[stage]
    with view(scale=1.0, lift=0):
        for cx, w, top, tip, front in p["towers"]:
            if not front:
                castle_tower(img, cx, w, top, tip, front=False)
        castle_keep(img, *p["keep"])
        for cx, w, top, tip, front in p["towers"]:
            if front:
                castle_tower(img, cx, w, top, tip)
        opening = castle_door(img, d)
        # 문 위 금빛 방패 (그리핀도르)
        x0, x1, top = p["keep"]
        if d["y"] - top >= 12:
            sy = top + 3
            blob(img, [T((60.5, sy), (67.5, sy), (67.5, sy + 4), (64, sy + 8), (60.5, sy + 4))], K_RED, r=0, line=0.6,
                 marks=[([L([(64, sy + 1), (64, sy + 6)], 1.0)], K_GOLD)])
        sill = door_sill(img, d, color=K_STONE)
        grass_row(img, [tuft(11, 125, 6, -1), tuft(117, 125, 6, 1), tuft(d["x"] - 12, 126, 5), tuft(d["x"] + d["w"] + 12, 126, 5)])
    return img, opening, sill


# =====================================================================
# 🏚️ 쓰러져 가는 나무집 — 볼드모트의 집 (pet.json "house": "shack", 디멘터는 동굴로 이사). 회갈색 판자가 기울어진 오두막 (빠진 판자 틈·삐딱하게
# 덧댄 판자·못) + 가운데가 푹 내려앉은 지붕 (덧댄 조각) + 유리가 깨진 창 (뾰족한 구멍·금·판자 하나) + 기운 연통 + 마른 풀·거미줄.
# 무섭지 않게 동글동글, 창 안은 은은한 초록 불빛.
# =====================================================================
Q_WOOD = (160, 132, 110)
Q_WOOD_DARK = mix(Q_WOOD, LINE, 0.4)
Q_WOOD_LIGHT = mix(Q_WOOD, WHITE, 0.28)
Q_ROOF = (118, 104, 112)
Q_PATCH = (168, 150, 120)
Q_INSIDE = (54, 48, 58)
Q_INSIDE_FLOOR = (78, 68, 76)
Q_GLASS = (96, 128, 120)
Q_GLOW = (150, 222, 150)
Q_PIPE = (122, 122, 134)
Q_GRASS = (170, 168, 112)

# 단계별 나무집 — wall: (x0, x1, 위) · lean: 오른쪽이 기우는 정도 · roof: (꼭대기, 처짐) · window: (x0, y0, x1, y1) · pipe: x
SHACK_PLAN = {
    "baby": dict(wall=(30, 98, 78), lean=3, roof=(46, 5), window=(70, 88, 86, 102), pipe=None),
    "kinder": dict(wall=(24, 104, 70), lean=4, roof=(36, 6), window=(72, 82, 92, 100), pipe=88),
    "child": dict(wall=(18, 110, 64), lean=4, roof=(30, 7), window=(76, 76, 98, 96), pipe=92),
    "teenager": dict(wall=(14, 112, 58), lean=4, roof=(24, 8), window=(78, 70, 100, 92), pipe=94),
    "adult": dict(wall=(12, 112, 54), lean=4, roof=(18, 9), window=(78, 64, 102, 88), pipe=96),
}
SHACK_FILL = {"baby": 0.53, "kinder": 0.54, "child": 0.56, "teenager": 0.58, "adult": 0.65}
SHACK_DOOR_SIZE = {s: (round(w * SHACK_FILL[s]), round(w * SHACK_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
SHACK_DOOR_X = {"baby": 50, "kinder": 46, "child": 44, "teenager": 42, "adult": 42}
DOORS["shack"] = {s: _door(SHACK_DOOR_X[s], *SHACK_DOOR_SIZE[s]) for s in STAGES}


def shack_wall(img, x0, x1, top, lean):
    """기운 판자 벽: 세로 판자 (조금씩 기움) + 빠진 판자 틈 하나 + 삐딱하게 덧댄 판자·못. 벽 마스크를 돌려준다."""
    shape = [T((x0, 124), (x0 + lean * 0.3, top + 2), (x1 + lean, top - 2), (x1, 124))]
    planks = [L([(x, 124), (x + lean * (124 - top) / 124 * 0.9, top)], 1.2) for x in range(int(x0) + 8, int(x1) - 2, 8)]
    gap_x = x0 + (x1 - x0) * 0.82
    gap = [T((gap_x, 112), (gap_x + 3, 112), (gap_x + 3.6, top + 14), (gap_x + 0.6, top + 14))]
    m = blob(img, shape, Q_WOOD, r=1.4, marks=[(planks, Q_WOOD_DARK), (gap, Q_INSIDE),
                                               ([L([(x0 + 4, top + 6), (x0 + 4, 120)], 1.3)], Q_WOOD_LIGHT)])
    # 삐딱하게 덧댄 판자 + 못
    bx, by = x0 + (x1 - x0) * 0.12, top + (124 - top) * 0.62
    blob(img, [L([(bx - 6, by + 4), (bx + 9, by - 3)], 4.2)], Q_WOOD_LIGHT, r=0, line=0.8,
         marks=[([C(bx - 4, by + 3, 0.7), C(bx + 7, by - 2, 0.7)], LINE)])
    return m


def sagging_roof(img, x0, x1, top, wall_top, lean, sag):
    """가운데가 푹 내려앉은 지붕 (양끝이 처마 밖으로 삐죽) + 덧댄 조각 + 너덜한 처마. 지붕 마스크를 돌려준다."""
    cx = (x0 + x1) / 2 + lean
    w = x1 - x0
    le, re = (x0 - 6, wall_top + 7), (x1 + lean + 7, wall_top + 2)
    ridge = [(cx - w * 0.2, top + sag * 0.3), (cx, top + sag), (cx + w * 0.18, top - 1)]
    roof = [T(le, (x0 - 4, wall_top + 1), ridge[0], ridge[1], ridge[2], (x1 + lean + 5, wall_top - 4), re,
              (x1 + lean, wall_top + 5), (x0, wall_top + 9))]
    rows = [L([(x0 - 2, y + 3), (x1 + lean + 2, y - 2)], 1.2) for y in range(int(top) + 12, int(wall_top) + 4, 9)]
    patch = rrect(cx - w * 0.28, top + (wall_top - top) * 0.45, cx - w * 0.12, top + (wall_top - top) * 0.45 + 9, 1.5)
    m = blob(img, roof, Q_ROOF, r=1.6, marks=[(rows, mix(Q_ROOF, LINE, 0.4)), (patch, Q_PATCH),
                                              ([L([(cx - w * 0.3, top + (wall_top - top) * 0.45 + 2), (cx - w * 0.22, top + (wall_top - top) * 0.45 + 2)], 0.8)],
                                               mix(Q_PATCH, LINE, 0.4))])
    # 너덜한 처마 끝 (판자 하나가 처져 매달림)
    blob(img, [L([(x1 + lean - 2, wall_top + 2), (x1 + lean + 4, wall_top + 10)], 3.0)], Q_WOOD_DARK, r=0, line=0.7)
    return m


def broken_window(img, x0, y0, x1, y1):
    """깨진 네모 창: 나무 테 → 은은한 초록빛 유리, 뾰족하게 깨져 뚫린 구멍 + 금 + 비스듬히 박은 판자."""
    blob(img, rrect(x0 - 3, y0 - 3, x1 + 3, y1 + 3, 2), Q_WOOD_DARK, r=0, line=0.9)
    glass = blob(img, rrect(x0, y0, x1, y1, 1.5), Q_GLASS, r=0, line=0.6,
                 marks=[([E(x0 + 2, y0 + 3, x1 - 2, y1 + 6)], mix(Q_GLASS, Q_GLOW, 0.35))])
    mx, my = (x0 + x1) / 2, (y0 + y1) / 2
    hole = [T((x0 + 1, y0 + 1), (mx + 1, y0 + 1), (mx - 2, y0 + 5), (mx + 2, my - 1), (x0 + 6, my + 1), (x0 + 3, my - 3), (x0 + 1, my + 2))]
    paint(img, aa(shapes(hole)), Q_INSIDE, clip=glass)
    paint(img, aa(shapes([L([(mx, y0), (mx, y1)], 1.3), L([(x0, my), (x1, my)], 1.3)])), Q_WOOD_DARK, clip=glass)
    paint(img, aa(shapes([L([(x1, y1 - 2), (x1 - 4, y1 - 5), (x1 - 3, y1 - 8), (x1 - 7, y1 - 10)], 0.8),
                          L([(mx + 3, my + 2), (mx + 7, my + 5)], 0.7)])), WEB, clip=glass)
    blob(img, [L([(x0 - 3, y1 - 1), (x1 + 2, y0 + (y1 - y0) * 0.55)], 3.4)], Q_WOOD_LIGHT, r=0, line=0.8,
         marks=[([C(x0 - 1, y1 - 1.6, 0.7), C(x1, y0 + (y1 - y0) * 0.58, 0.7)], LINE)])


def stove_pipe(img, x, top, bottom):
    """기운 연통 (꺾인 모자) + 옅은 연기 한 모금."""
    blob(img, [L([(x, bottom), (x + 1.5, top + 4)], 4.6)], Q_PIPE, r=0, line=0.8,
         marks=[([L([(x - 2.5, top + 12), (x + 3.5, top + 12)], 0.9)], mix(Q_PIPE, LINE, 0.35))])
    blob(img, [T((x - 3, top + 5), (x + 6, top + 1), (x + 7, top + 4), (x - 2, top + 8))], mix(Q_PIPE, LINE, 0.15), r=0.4, line=0.8)
    blob(img, [C(x + 5, top - 3, 2.6), C(x + 10, top - 5.5, 2.0), C(x + 1.5, top - 2, 1.8)], (220, 220, 226), r=0.6, line=0.7,
         line_color=mix(LINE, WHITE, 0.4))


def shack_door(img, d):
    """한쪽 경첩만 남아 기운 문짝 + 판자 문틀 → 어두운 안쪽. 문 안쪽 마스크를 돌려준다."""
    x0, y0 = d["x"], d["y"]
    top = y0 + d["w"] * 0.12
    blob(img, [T((x0 - 16, top + 4), (x0 - 4, top), (x0 - 4, FLOOR - 4), (x0 - 14, FLOOR + 1))], Q_WOOD, r=0.6,
         marks=[([L([(x0 - 10, top + 5), (x0 - 9.5, FLOOR - 3)], 1.0)], Q_WOOD_DARK),
                ([L([(x0 - 15, top + 12), (x0 - 5, top + 9)], 1.4), L([(x0 - 14, FLOOR - 10), (x0 - 5, FLOOR - 12)], 1.4)], Q_WOOD_LIGHT)])
    return doorway(img, d, frame=Q_WOOD_DARK, frame_light=Q_WOOD, inside=Q_INSIDE, floor=Q_INSIDE_FLOOR)


def dry_grass(img, tufts):
    blob(img, [f for t in tufts for f in t], Q_GRASS, r=0.6, line=0.85)


def draw_shack(stage):
    """쓰러져 가는 나무집 한 단계 → (캔버스, 문 안쪽, 문턱)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["shack"][stage]
    p = SHACK_PLAN[stage]
    x0, x1, top = p["wall"]
    with view(scale=1.0, lift=0):
        if p["pipe"]:
            stove_pipe(img, p["pipe"], p["roof"][0] + 2, top)
        wall = shack_wall(img, x0, x1, top, p["lean"])
        sagging_roof(img, x0, x1, p["roof"][0], top, p["lean"], p["roof"][1])
        broken_window(img, *p["window"])
        cobweb(img, x0 + 2, top + 6, 10 + (x1 - x0) * 0.05, 1, wall)
        opening = shack_door(img, d)
        sill = door_sill(img, d, color=Q_WOOD_LIGHT)
        dry_grass(img, [tuft(11, 125, 6, -1), tuft(117, 125, 7, 1), tuft(d["x"] + d["w"] + 10, 126, 5, 1)])
    return img, opening, sill


# =====================================================================
# ⚡ 충전 스테이션 — 무쇠인간의 집 (pet.json "house": "charger"). 은회색 둥근 금속 포드 (리벳 띠·환기구) + 하늘빛으로 빛나는 아치 문
# + 문 위 동그란 판에 노란 번개 문장 + 오른쪽 배터리 눈금 (초록 칸) + 꼭대기 안테나 불빛 + 왼쪽으로 늘어진 전선·플러그 + 작은 불꽃.
# =====================================================================
M_METAL = (200, 206, 220)
M_METAL_DARK = mix(M_METAL, LINE, 0.28)
M_METAL_LIGHT = mix(M_METAL, WHITE, 0.55)
M_GLOW = (140, 226, 255)
M_GLOW_CORE = (222, 248, 255)
M_INSIDE = (46, 56, 84)
M_INSIDE_FLOOR = (70, 84, 116)
M_PLATE = (74, 86, 120)
M_BOLT = (255, 214, 64)
M_BATT = (110, 214, 110)
M_CABLE = (84, 88, 108)

# 단계별 포드 — body: (x0, x1, 돔 꼭대기, 돔 높이)
CHARGER_PLAN = {
    "baby": dict(body=(28, 100, 54, 16)),
    "kinder": dict(body=(24, 104, 48, 18)),
    "child": dict(body=(20, 108, 44, 21)),
    "teenager": dict(body=(18, 110, 40, 24)),
    "adult": dict(body=(14, 114, 34, 26)),
}
# 무쇠인간 (몸 배율 0.85) 몸 폭을 같은 방법으로 잰 값 — 단계별 0.63 / 0.63 / 0.67 / 0.71 / 0.78
CHARGER_FILL = {"baby": 0.63, "kinder": 0.63, "child": 0.67, "teenager": 0.71, "adult": 0.78}
CHARGER_DOOR_SIZE = {s: (round(w * CHARGER_FILL[s]), round(w * CHARGER_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
DOORS["charger"] = {s: _door(60, *CHARGER_DOOR_SIZE[s]) for s in STAGES}


def bolt(cx, cy, s=1.0):
    """번개 ⚡ 모양 (지그재그 다각형)."""
    return [T((cx + 2.6 * s, cy - 8 * s), (cx - 5 * s, cy + 1.2 * s), (cx - 0.4 * s, cy + 1.2 * s), (cx - 2.6 * s, cy + 8 * s),
              (cx + 5 * s, cy - 1.2 * s), (cx + 0.4 * s, cy - 1.2 * s))]


def spark(img, cx, cy, s=1.0):
    """반짝 불꽃 (네 갈래 별)."""
    blob(img, [T((cx, cy - 4 * s), (cx + 1.1 * s, cy - 1.1 * s), (cx + 4 * s, cy), (cx + 1.1 * s, cy + 1.1 * s), (cx, cy + 4 * s),
                 (cx - 1.1 * s, cy + 1.1 * s), (cx - 4 * s, cy), (cx - 1.1 * s, cy - 1.1 * s))], M_BOLT, r=0, line=0.6)


def charger_pod(img, x0, x1, top, dome):
    """둥근 금속 포드: 납작한 돔 + 몸통 + 리벳 박힌 띠 + 아래 받침. 몸통 마스크를 돌려준다."""
    k = (x1 - x0) / 92
    band = top + dome + 2
    rivets = [C(x, band + 2.2 * k, 0.9 * k) for x in range(int(x0) + 6, int(x1) - 3, 9)]
    m = blob(img, [E(x0, top, x1, top + 2 * dome), T((x0, top + dome), (x1, top + dome), (x1, 120), (x0, 120))], M_METAL, r=1.0,
             marks=[([T((x0 - 2, band - 1), (x1 + 2, band - 1), (x1 + 2, band + 5.5 * k), (x0 - 2, band + 5.5 * k))], M_METAL_DARK),
                    (rivets, M_METAL_LIGHT),
                    ([L([(x0 + 10 * k, top + dome * 0.75), (x0 + 24 * k, top + dome * 0.3)], 3.2 * k)], M_METAL_LIGHT),
                    ([L([(x0 + 4, band + 10 * k), (x0 + 4, 116)], 1.6)], M_METAL_LIGHT)])
    blob(img, rrect(x0 - 3, 116, x1 + 3, 124, 3), M_METAL_DARK, r=0, line=0.9)
    return m


def battery_gauge(img, x0, y0, x1, y1):
    """배터리 눈금: 둥근 테 + 위 꼭지 + 초록 칸 (맨 위 칸만 흐려 충전 중)."""
    w = x1 - x0
    blob(img, rrect(x0 + w * 0.3, y0 - 3, x1 - w * 0.3, y0 + 2, 1), M_METAL_DARK, r=0, line=0.7)
    blob(img, rrect(x0, y0, x1, y1, 2.2), M_PLATE, r=0, line=0.9)
    n = 4
    step = (y1 - y0 - 3) / n
    for i in range(n):
        by = y1 - 1.5 - (i + 1) * step
        color = M_BATT if i < n - 1 else mix(M_BATT, M_PLATE, 0.6)
        paint(img, aa(shapes(rrect(x0 + 2, by + 0.9, x1 - 2, by + step - 0.5, 1))), color)


def cable_and_plug(img, x, y, end_x):
    """포드 옆구리에서 늘어진 전선 (한 번 꼬임) → 바닥의 플러그 (두 발)."""
    pts = [(x, y), (x - 5, y + 1), (x - 9, y + 6), (x - 6, y + 10), (x - 3, y + 7), (x - 7, y + 4), (end_x + 4, y + 12), (end_x + 2, 119)]
    blob(img, [L(pts, 2.6)], M_CABLE, r=0, line=0.8)
    blob(img, rrect(end_x - 3.5, 116, end_x + 7.5, 123.5, 2), M_METAL, r=0, line=0.8,
         marks=[([L([(end_x - 3, 119.5), (end_x + 8, 119.5)], 1.0)], M_METAL_DARK)])
    for px in (end_x - 1.5, end_x + 5.5):
        blob(img, [L([(px, 116), (px, 112.5)], 1.6)], (236, 200, 120), r=0, line=0.5)


def charger_door(img, d):
    """금속 테 → 하늘빛으로 빛나는 아치 문틀 → 푸르스름한 안쪽. 문 안쪽 마스크를 돌려준다."""
    x0, y0, x1 = d["x"], d["y"], d["x"] + d["w"]
    blob(img, arch(x0 - 7.5, y0 - 7.5, x1 + 7.5, FLOOR + 1), M_METAL_DARK, r=0)
    return doorway(img, d, frame=M_GLOW, frame_light=M_GLOW_CORE, inside=M_INSIDE, floor=M_INSIDE_FLOOR, frame_pad=4)


def bolt_badge(img, cx, cy, r):
    """동그란 남색 판 + 하늘빛 테 + 노란 번개 문장."""
    blob(img, [C(cx, cy, r)], M_GLOW, r=0, line=1.0, marks=[([C(cx, cy, r - max(1.6, r * 0.18))], M_PLATE)])
    blob(img, bolt(cx, cy, r / 10.5), M_BOLT, r=0, line=0.6)


def draw_charger(stage):
    """충전 스테이션 한 단계 → (캔버스, 문 안쪽, 문턱)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["charger"][stage]
    x0, x1, top, dome = CHARGER_PLAN[stage]["body"]
    k = (x1 - x0) / 92
    dcx, dx0, dx1 = d["x"] + d["w"] / 2, d["x"], d["x"] + d["w"]
    with view(scale=1.0, lift=0):
        # 꼭대기 안테나 + 빛나는 공
        ax = (x0 + x1) / 2 + 12 * k
        blob(img, [L([(ax, top + 4), (ax + 2 * k, top - 8 * k)], 1.8)], M_METAL_DARK, r=0, line=0.7)
        blob(img, [C(ax + 2 * k, top - 10 * k, 3.6 * k)], M_GLOW, r=0, line=0.8, marks=[([C(ax + 1 * k, top - 11 * k, 1.4 * k)], WHITE)])
        charger_pod(img, x0, x1, top, dome)
        cable_and_plug(img, x0 + 1, 98, max(8.0, x0 - 16 * k))
        # 왼쪽 벽 환기구 (가로 홈 셋)
        vx0, vx1 = x0 + 5 * k, dx0 - 12
        if vx1 - vx0 > 5:
            for i in range(3):
                vy = d["y"] + 4 + i * 5 * k
                blob(img, rrect(vx0, vy, vx1, vy + 2.4 * k, 1), M_METAL_DARK, r=0, line=0.5)
        opening = charger_door(img, d)
        # 문 위 번개 문장
        er = min(10.5 * k, (d["y"] - 8 - top - 2) / 2)
        bolt_badge(img, dcx, d["y"] - 8 - er - 1.5, er)
        # 오른쪽 배터리 눈금
        gx0 = dx1 + 11
        gw = min(11 * k + 1, x1 - 5 - gx0)
        battery_gauge(img, gx0, d["y"] + 2, gx0 + gw, 110)
        sill = door_sill(img, d, color=M_METAL_LIGHT)
        spark(img, ax - 9 * k, top - 6 * k, 0.9 * k)
        spark(img, ax + 12 * k, top + 2 * k, 0.7 * k)
        spark(img, max(10.0, x0 - 10 * k), 104, 0.75 * k)
    return img, opening, sill


# =====================================================================
# 🪨 돌 동굴 — 디멘터의 집 (pet.json "house": "cave"). 왼쪽으로 치우친 뾰족 봉우리가 솟은 각진 바위산 (면마다 명암·금)
# + 비뚤게 걸친 판석 문틀 + 캄캄한 동굴 입구 + 바위 턱의 이끼 + 입구 위 종유석과 물방울 + 머리 위 작은 비구름 — 음침하고 삐죽삐죽.
# =====================================================================
V_STONE = (174, 172, 180)
V_STONE_DARK = (146, 144, 154)
V_STONE_LIGHT = mix(V_STONE, WHITE, 0.4)
V_INSIDE = (26, 24, 34)
V_INSIDE_FLOOR = (42, 40, 52)
V_DEEP = (56, 60, 80)
V_DEEP_CORE = (80, 88, 116)
V_MOSS = (122, 170, 110)
V_DRIP = (160, 200, 232)
V_CLOUD = (150, 150, 162)

# 디멘터 (몸 배율 0.95) 몸 폭을 같은 방법으로 잰 값 — 단계별 0.56 / 0.57 / 0.62 / 0.66 / 0.71
CAVE_FILL = {"baby": 0.56, "kinder": 0.57, "child": 0.62, "teenager": 0.66, "adult": 0.71}
CAVE_DOOR_SIZE = {s: (round(w * CAVE_FILL[s]), round(w * CAVE_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
DOORS["cave"] = {s: _door(64, *CAVE_DOOR_SIZE[s]) for s in STAGES}
# 바위산 (teenager 기준, 바닥 가운데 (64, 124)에서 잰 (dx, dy)) — 단계마다 문 너비 비율로 줄이고 늘린다. 꼭대기는 왼쪽으로 치우침
CRAG = [(-60, 0), (-58, -18), (-50, -30), (-47, -46), (-37, -54), (-31, -74), (-24, -93), (-15, -78), (-8, -85), (1, -70),
        (13, -76), (21, -59), (33, -55), (41, -39), (51, -31), (55, -15), (62, 0)]
# 그늘 면 (봉우리 오른쪽 사면·오른쪽 큰 비탈) · 밝은 면 (왼쪽 턱) · 금 · 이끼 (바위 턱)
CRAG_SHADE = [[(-24, -93), (-15, -78), (-19, -60), (-27, -68)], [(-8, -85), (1, -70), (-4, -55), (-11, -66)],
              [(13, -76), (21, -59), (33, -55), (41, -39), (51, -31), (55, -15), (62, 0), (40, 0), (30, -28), (17, -46)]]
CRAG_LIGHT = [[(-47, -46), (-37, -54), (-34, -40), (-45, -35)], [(-31, -72), (-25, -89), (-24, -72)], [(-58, -18), (-50, -30), (-48, -16)]]
CRAG_CRACKS = [[(-42, -24), (-35, -15), (-39, -5)], [(28, -46), (35, -35), (32, -27)], [(-17, -58), (-10, -48)], [(46, -22), (52, -12)]]
CRAG_MOSS = [[(-51, -30), (-47, -35), (-38, -31), (-45, -27)], [(33, -55), (40, -53), (42, -46), (36, -48)],
             [(-58, -5), (-52, -10), (-45, -5), (-52, -1)], [(-37, -54), (-32, -57), (-28, -52), (-34, -50)]]
CAVE_CLOUD = {"baby": False, "kinder": False, "child": True, "teenager": True, "adult": True}


def stalactite(img, x, y, length, w=3.2, drip=False):
    """입구 위에 매달린 종유석 (뾰족한 돌 고드름) + (물방울)."""
    blob(img, [T((x - w, y), (x + w, y), (x + 0.4, y + length), (x - 0.4, y + length))], V_STONE_DARK, r=0.3, line=0.6)
    if drip:
        blob(img, [C(x, y + length + 3.2, 1.3), T((x - 0.9, y + length + 2.8), (x, y + length + 0.6), (x + 0.9, y + length + 2.8))],
             V_DRIP, r=0, line=0.5)


def rain_cloud(img, cx, cy, s=1.0):
    """머리 위 작은 비구름 (회색 몽글) + 빗방울 둘."""
    blob(img, [C(cx, cy, 5 * s), C(cx - 6 * s, cy + 2 * s, 3.8 * s), C(cx + 6 * s, cy + 1.6 * s, 4.2 * s),
               E(cx - 9 * s, cy + 1 * s, cx + 10 * s, cy + 5.5 * s)], V_CLOUD, r=0.6, line=0.8,
         marks=[([C(cx - 1.5 * s, cy - 2 * s, 2 * s)], mix(V_CLOUD, WHITE, 0.3))])
    for dx, dy in ((-4, 9), (4, 11)):
        blob(img, [C(cx + dx * s, cy + dy * s, 1.2 * s),
                   T((cx + (dx - 0.85) * s, cy + (dy - 0.3) * s), (cx + dx * s, cy + (dy - 2.6) * s), (cx + (dx + 0.85) * s, cy + (dy - 0.3) * s))],
             V_DRIP, r=0, line=0.5)


def draw_cave(stage):
    """각진 돌 동굴 한 단계 → (캔버스, 문 안쪽, 문턱)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["cave"][stage]
    k = d["w"] / 34
    kx = min(k, 0.88)  # 가로로는 덜 퍼지게 (큰 단계도 프레임 안에)
    cx, r = d["x"] + d["w"] / 2, d["w"] / 2
    acy = d["y"] + r  # 아치 반원의 가운데

    def at(pts):
        return [(64 + dx * kx, 124 + dy * k) for dx, dy in pts]

    with view(scale=1.0, lift=0):
        if CAVE_CLOUD[stage]:
            rain_cloud(img, 64 + 42 * kx, 124 - 94 * k, 0.9 * k)
        marks = [([T(*at(f))], V_STONE_DARK) for f in CRAG_SHADE]
        marks += [([T(*at(f))], V_STONE_LIGHT) for f in CRAG_LIGHT]
        marks += [([L(at(c), 1.1 * k)], mix(V_STONE_DARK, LINE, 0.45)) for c in CRAG_CRACKS]
        marks += [([T(*at(m))], V_MOSS) for m in CRAG_MOSS]
        blob(img, [T(*at(CRAG))], V_STONE, r=0, line=1.0, marks=marks)
        # 비뚤게 걸친 판석 문틀 (왼쪽이 낮고 오른쪽이 높은 상인방 + 들쭉날쭉한 기둥 돌)
        p = 5.5 * k
        slab = [(cx - r - p, FLOOR), (cx - r - p - 1.5 * k, acy + 2 * k), (cx - r - p + 1 * k, d["y"] - 1 * k),
                (cx - r * 0.4, d["y"] - p - 1.5 * k), (cx + r * 0.5, d["y"] - p - 3.5 * k), (cx + r + p + 2 * k, d["y"] - 2 * k),
                (cx + r + p - 0.5 * k, acy + 4 * k), (cx + r + p + 1.5 * k, FLOOR)]
        blob(img, [T(*slab)], V_STONE_DARK, r=0, line=0.9,
             marks=[([L([(cx - r * 0.4, d["y"] - p - 1.5 * k), (cx - r * 0.25, d["y"] - 1)], 0.9 * k)], mix(V_STONE_DARK, LINE, 0.45))])
        opening = doorway(img, d, frame=V_STONE_DARK, frame_light=V_STONE, inside=V_INSIDE, floor=V_INSIDE_FLOOR, frame_pad=2.5)
        # 동굴 안쪽 깊은 곳의 차가운 빛 (어두운 디멘터 두건이 묻히지 않게 뒤를 은은히 밝힘)
        paint(img, aa(shapes([E(cx - r * 0.95, d["y"] + 1.5, cx + r * 0.95, d["y"] + r * 2.1)])), V_DEEP, clip=opening)
        paint(img, aa(shapes([E(cx - r * 0.6, d["y"] + r * 0.35, cx + r * 0.6, d["y"] + r * 1.5)])), V_DEEP_CORE, clip=opening)
        # 입구 위 종유석 + 물방울 (길이 들쭉날쭉)
        for fx, ln, drip in ((-0.55, 5, False), (-0.2, 10, True), (0.3, 4, False), (0.6, 8, True)):
            sx = cx + fx * r
            sy = acy - math.sqrt(max(0.0, r * r - (sx - cx) ** 2)) - 1
            stalactite(img, sx, sy, ln * k, 2.6 * k, drip)
        sill = door_sill(img, d, color=V_STONE_LIGHT)
        dry_grass(img, [tuft(64 - 58 * kx, 125, 6 * k, -1), tuft(64 + 60 * kx, 125, 6 * k, 1)])
        if stage in ("teenager", "adult"):
            bat(img, 64 - 50 * kx, 124 - 88 * k, 0.8 * k)
    return img, opening, sill


# =====================================================================
# 🖤 검은 모던 하우스 — 박쥐인간의 집 (pet.json "house": "modern"). 무광 검정 위층 상자가 숯빛 아래층 위로 오른쪽으로 쑥 튀어나온
# 캔틸레버 큐브 + 바닥부터 천장까지 통유리 (따뜻한 호박빛) + 가는 은빛 테 + 군더더기 없는 문 + 지붕 위 작은 박쥐 풍향계.
# 검은 집이라 외곽선도 갈색 대신 거의 검정.
# =====================================================================
N_BLACK = (36, 36, 42)
N_CHAR = (58, 58, 66)
N_SLAT = mix(N_CHAR, (0, 0, 0), 0.3)
N_LINE = (14, 14, 18)
N_TRIM = (206, 210, 218)
N_GLOW = (255, 204, 120)
N_GLOW_CORE = (255, 226, 168)
N_INSIDE = (30, 28, 34)
N_INSIDE_FLOOR = (64, 54, 48)
N_BAT = (70, 70, 82)

# 단계별 집 — lower: 아래층 (x0, x1, 위) · upper: 위층 (x0, x1, 위, 아래) · door: 문 가운데 x
MODERN_PLAN = {
    "baby": dict(lower=(28, 90, 88), upper=(36, 102, 56, 88), door=46),
    "kinder": dict(lower=(24, 92, 84), upper=(32, 106, 50, 84), door=44),
    "child": dict(lower=(20, 94, 80), upper=(30, 110, 44, 80), door=42),
    "teenager": dict(lower=(16, 96, 76), upper=(26, 114, 38, 76), door=40),
    "adult": dict(lower=(12, 98, 72), upper=(22, 118, 36, 72), door=40),
}
# 박쥐인간 몸 폭을 같은 방법으로 잰 값 — 단계별 0.50 / 0.51 / 0.50 / 0.55 / 0.67
MODERN_FILL = {"baby": 0.5, "kinder": 0.51, "child": 0.5, "teenager": 0.55, "adult": 0.67}
MODERN_DOOR_SIZE = {s: (round(w * MODERN_FILL[s]), round(w * MODERN_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
DOORS["modern"] = {s: _door(MODERN_PLAN[s]["door"], *MODERN_DOOR_SIZE[s]) for s in STAGES}


def glass_wall(img, x0, y0, x1, y1):
    """통유리 창: 호박빛 유리 + 가운데 밝은 빛 + 은빛 세로 창살 + 비스듬한 반사."""
    n = max(1, round((x1 - x0) / 18))
    mullions = [L([(x0 + (x1 - x0) * i / (n + 1), y0), (x0 + (x1 - x0) * i / (n + 1), y1)], 1.1) for i in range(1, n + 1)]
    blob(img, rrect(x0, y0, x1, y1, 1), N_GLOW, r=0, line=0.8, line_color=N_LINE,
         marks=[([E(x0 + (x1 - x0) * 0.15, y0 + (y1 - y0) * 0.2, x1 - (x1 - x0) * 0.15, y1 + (y1 - y0) * 0.4)], N_GLOW_CORE),
                (mullions, N_TRIM),
                ([L([(x0 + 3, y1 - 3), (x0 + 9, y0 + 3)], 1.4), L([(x0 + 8, y1 - 3), (x0 + 12, y0 + 7)], 0.9)], mix(N_GLOW_CORE, WHITE, 0.5))])


def bat_vane(img, x, roof, s=1.0):
    """지붕 위 박쥐 풍향계: 은빛 깃대 + 화살 + 동글동글한 검은 아기 박쥐 (하얀 눈)."""
    top = roof - 15 * s
    blob(img, [L([(x, roof), (x, top)], 1.2)], N_TRIM, r=0, line=0.6, line_color=N_LINE)
    blob(img, [L([(x - 7 * s, top + 3 * s), (x + 6 * s, top + 3 * s)], 1.0), T((x + 6 * s, top + 1.5 * s), (x + 9 * s, top + 3 * s), (x + 6 * s, top + 4.5 * s))],
         N_TRIM, r=0, line=0.5, line_color=N_LINE)
    bat(img, x, top - 4 * s, 0.9 * s, color=N_BAT, line_color=N_LINE)


def modern_door(img, d):
    """군더더기 없는 문: 은빛 네모 테 → 숯빛 벽 → 둥근 위 열린 문 (어둡고 바닥만 따뜻하게) + 옆 세로 불빛 띠. 문 안쪽 마스크를 돌려준다."""
    x0, y0, x1 = d["x"], d["y"], d["x"] + d["w"]
    blob(img, rrect(x0 - 4, y0 - 4, x1 + 4, FLOOR + 1, 1.5), N_TRIM, r=0, line=0.8, line_color=N_LINE)
    paint(img, aa(shapes([T((x0 - 2, y0 - 2), (x1 + 2, y0 - 2), (x1 + 2, FLOOR), (x0 - 2, FLOOR))])), N_BLACK)
    blob(img, rrect(x1 + 6, y0 + 4, x1 + 8.5, FLOOR - 6, 1), N_GLOW_CORE, r=0, line=0.6, line_color=N_LINE)
    return blob(img, arch(x0, y0, x1, FLOOR), N_INSIDE, r=0, line=0.7, line_color=N_LINE,
                marks=[([E(x0 - 6, FLOOR - 8, x1 + 6, FLOOR + 8)], N_INSIDE_FLOOR)])


def draw_modern(stage):
    """검은 모던 하우스 한 단계 → (캔버스, 문 안쪽, 문턱)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["modern"][stage]
    p = MODERN_PLAN[stage]
    lx0, lx1, ltop = p["lower"]
    ux0, ux1, utop, ubot = p["upper"]
    k = (ux1 - ux0) / 88
    with view(scale=1.0, lift=0):
        bat_vane(img, ux1 - 14 * k, utop - 2, 0.85 * k + 0.15)
        # 아래층: 숯빛 세로 널판 + 통유리
        slats = [L([(x, ltop), (x, 124)], 0.8) for x in range(int(lx0) + 5, int(lx1), 5)]
        blob(img, rrect(lx0, ltop - 2, lx1, 124, 1.5), N_CHAR, r=0, line=1.0, line_color=N_LINE, marks=[(slats, N_SLAT)])
        gx0 = d["x"] + d["w"] + 13
        if lx1 - 5 - gx0 >= 8:
            glass_wall(img, gx0, ltop + 6, lx1 - 5, 116)
        # 위층: 무광 검정 상자 (오른쪽으로 튀어나옴) + 가로로 긴 통유리 + 은빛 지붕 테·층 테
        blob(img, rrect(ux0, utop, ux1, ubot, 1.5), N_BLACK, r=0, line=1.0, line_color=N_LINE)
        glass_wall(img, ux0 + 7 * k, utop + 7, ux1 - 6 * k, ubot - 7)
        blob(img, rrect(ux0 - 3, utop - 3, ux1 + 3, utop + 2, 1), N_TRIM, r=0, line=0.8, line_color=N_LINE)
        blob(img, rrect(ux0 - 1, ubot - 1.5, ux1 + 1, ubot + 1.5, 0.8), N_TRIM, r=0, line=0.7, line_color=N_LINE)
        opening = modern_door(img, d)
        sill = door_sill(img, d, color=N_TRIM)
        # 바닥 판 (집 밑 짙은 받침)
        blob(img, rrect(lx0 - 4, 121, d["x"] - 8, 125, 1), N_CHAR, r=0, line=0.7, line_color=N_LINE)
        blob(img, rrect(d["x"] + d["w"] + 8, 121, max(lx1, ux1) + 2, 125, 1), N_CHAR, r=0, line=0.7, line_color=N_LINE)
    return img, opening, sill


# =====================================================================
# 🕸️ 거미줄 해먹 — 거미인간의 집 (pet.json "house": "hammock"). 나무 기둥 둘 사이에 은빛 거미줄을 엮어 걸친 해먹.
# 문 대신 해먹이라 펫은 json "lie" {x, y, angle} 자리에 비스듬히 누워 보인다 (ui/house.js가 sit_front를 돌려 눕힘).
# 해먹 뒤쪽 그물은 펫 뒤(그림), 앞쪽 그물 (테두리 아래 실 + 반투명 은빛) 은 앞 레이어로 펫 몸 아래쪽을 덮는다.
# 문 사각형은 누운 펫이 통째로 드는 넓은 칸 (바닥 122, 가운데 x는 집 가운데 — 백엔드는 가운데 x만 씀).
# =====================================================================
W_SILK = (242, 244, 252)
W_SILK_SHADE = (212, 218, 234)
W_SILK_LINE = (118, 126, 156)
W_POST = (150, 108, 82)
W_POST_LIGHT = mix(W_POST, WHITE, 0.3)
W_POST_DARK = mix(W_POST, LINE, 0.35)
W_SHADOW = (150, 170, 140)

# 해먹 크기 배율 (teenager 1.0) — 문간 스프라이트 크기 (STAGE_SCALE / HOUSE_SCALE) 를 따라감
HAMMOCK_K = {s: round(STAGE_SCALE[s] / HOUSE_SCALE[s] / (STAGE_SCALE["teenager"] / HOUSE_SCALE["teenager"]), 3) for s in STAGES}
# 문 사각형 (누운 펫이 통째로 드는 칸): 가운데 64, 바닥 FLOOR
DOORS["hammock"] = {s: _door(64, round(88 * HAMMOCK_K[s]), round(84 * HAMMOCK_K[s])) for s in STAGES}
# 단계 → 누울 자리 {x, y (그림 좌표 가운데), angle (CSS rotate 도 — 음수: 머리가 왼쪽 위)} — draw_hammock이 채운다
HAMMOCK_LIE = {}
# 잠잘 땐 (sleep — 웅크린 옆모습 + zzz) 돌리지 않고 스프라이트 한 변의 이만큼 위로 올려 해먹 안에 웅크림 (ui/house.js NAP_LIFT와 같음)
HAMMOCK_NAP_LIFT = 0.12
# 단계 → 앞 레이어 (슈퍼샘플 캔버스) — draw_hammock이 채우고 build가 쓴다
HAMMOCK_FRONT = {}


def sag(p0, p1, depth, n=24):
    """두 점 사이로 depth만큼 아래로 처진 줄 (포물선) 점 목록."""
    return [(p0[0] + (p1[0] - p0[0]) * t, p0[1] + (p1[1] - p0[1]) * t + depth * 4 * t * (1 - t))
            for t in (i / n for i in range(n + 1))]


def silk(img, lines, w=1.1):
    """은빛 거미줄 실 (얇은 회청 외곽선 + 하얀 실)."""
    blob(img, [L(p, w) for p in lines], W_SILK, r=0, line=0.45, line_color=W_SILK_LINE)


def veil(img, pts, alpha):
    """반투명 은빛 그물 바탕 (pts 다각형, alpha 0–1)."""
    mask = aa(shapes([T(*pts)])).point(lambda v: int(v * alpha))
    img.paste(Image.new("RGBA", (S, S), W_SILK_SHADE + (255,)), (0, 0), mask)


def web_post(img, x, top, k):
    """해먹을 거는 나무 기둥: 둥근 머리 + 나뭇결 + 꼭대기에 감긴 거미줄."""
    w = 3.4 * k
    blob(img, [T((x - w, top + 2), (x + w, top + 2), (x + w * 1.15, 124), (x - w * 1.15, 124)), C(x, top + 2, w * 1.05)], W_POST,
         r=0, line=1.0, marks=[([L([(x - w * 0.4, top + 4), (x - w * 0.45, 121)], 1.0 * k)], W_POST_LIGHT),
                               ([L([(x + w * 0.45, top + 12), (x + w * 0.5, top + 20)], 0.8 * k),
                                 L([(x + w * 0.3, top + 30), (x + w * 0.4, top + 40)], 0.8 * k)], W_POST_DARK)])
    silk(img, [[(x - w * 1.1, top + 5 + 2.2 * i), (x + w * 1.1, top + 7.5 + 2.2 * i)] for i in range(3)], 0.8)


def orb_web(img, x, y, r, a0, a1):
    """기둥 구석의 작은 둥근 거미줄 (부채꼴 a0–a1도): 바퀴살 + 동심 줄."""
    angs = [a0 + (a1 - a0) * i / 4 for i in range(5)]
    spokes = [[(x, y), (x + r * math.cos(math.radians(a)), y + r * math.sin(math.radians(a)))] for a in angs]
    rings = [[(x + r * f * math.cos(math.radians(a)), y + r * f * math.sin(math.radians(a))) for a in angs] for f in (0.4, 0.7, 1.0)]
    silk(img, spokes + rings, 0.7)


def draw_hammock(stage):
    """거미줄 해먹 한 단계 → (캔버스, 문 안쪽, 문턱). 앞 레이어는 HAMMOCK_FRONT[stage], 누울 자리는 HAMMOCK_LIE[stage]에 둔다."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    front = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    k = HAMMOCK_K[stage]
    cx = 64
    px0, px1 = cx - 46 * k, cx + 46 * k  # 기둥
    top = 124 - 72 * k  # 기둥 꼭대기
    e0, e1 = (cx - 33 * k, top + 16 * k), (cx + 33 * k, top + 16 * k)  # 해먹 양 끝 (줄이 모이는 곳)
    back_d, rim_d, bottom_d = 10 * k, 22 * k, 30 * k  # 뒤 테두리 · 앞 테두리 · 바닥의 처짐
    with view(scale=1.0, lift=0):
        # 해먹 밑 그림자 + 기둥 + 구석 거미줄 + 기둥 발치 풀
        paint(img, aa(shapes([E(cx - 30 * k, 119, cx + 30 * k, 125)])), W_SHADOW)
        for x in (px0, px1):
            web_post(img, x, top, k)
        grass_row(img, [tuft(px0 - 2, 125, 6 * k, -1), tuft(px0 + 6 * k, 125, 5 * k, 1),
                        tuft(px1 - 6 * k, 125, 5 * k, -1), tuft(px1 + 2, 125, 6 * k, 1)])
        # 기둥 꼭대기 → 해먹 끝으로 모이는 매단 줄 (부채꼴 셋)
        silk(img, [[(pxx, top + 4 + dy), ex] for pxx, ex in ((px0, e0), (px1, e1)) for dy in (0, 3.5 * k, 7 * k)], 1.0)
        # 뒤 그물: 뒤 테두리 ~ 바닥 (반투명 바탕 + 처진 줄 + 가로지르는 살)
        back_rim, rim, bottom = sag(e0, e1, back_d), sag(e0, e1, rim_d), sag(e0, e1, bottom_d)
        n = len(rim) - 1
        veil(img, back_rim + bottom[::-1], 0.55)
        silk(img, [sag(e0, e1, d) for d in (back_d, (back_d + rim_d) / 2)] + [[back_rim[i], bottom[i]] for i in range(3, n - 2, 3)], 0.9)
        # 앞 그물: 앞 테두리 ~ 바닥 (펫 앞) — 반투명 바탕 + 처진 줄 + 살 + 굵은 테두리 실 + 양 끝 매듭
        veil(front, rim + bottom[::-1], 0.3)
        silk(front, [sag(e0, e1, d) for d in ((rim_d + bottom_d) / 2, bottom_d)] + [[rim[i], bottom[i]] for i in range(2, n - 1, 3)], 0.9)
        silk(front, [rim], 1.6)
        for ex in (e0, e1):
            blob(front, [C(ex[0], ex[1], 2.2 * k)], W_SILK, r=0, line=0.6, line_color=W_SILK_LINE)
    img.alpha_composite(front)
    HAMMOCK_FRONT[stage] = front
    HAMMOCK_LIE[stage] = {"x": cx, "y": round(top + 16 * k + rim_d * 0.3, 1), "angle": -70}
    return img, Image.new("L", (S, S), 255), Image.new("L", (S, S), 0)


def pet_lying(pet, lie, door, size, clip=True):
    """앱과 같은 방식으로 누운 펫: 프레임을 size로 줄여 lie 각도만큼 돌리고 가운데를 lie {x, y}에 놓은 128 레이어 (clip: 문 사각형으로 자름).
    CSS rotate(angle)는 시계 방향 — PIL rotate는 반시계라 -angle."""
    size = round(size)
    small = pet.resize((size, size), Image.LANCZOS).rotate(-lie["angle"], resample=Image.BICUBIC, expand=True)
    layer = Image.new("RGBA", (FRAME, FRAME), (0, 0, 0, 0))
    layer.paste(small, (round(lie["x"] - small.width / 2), round(lie["y"] - small.height / 2)), small)
    if clip:
        mask = Image.new("L", (FRAME, FRAME), 0)
        mask.paste(255, (door["x"], door["y"], door["x"] + door["w"], door["y"] + door["h"]))
        layer.putalpha(ImageChops.multiply(layer.getchannel("A"), mask))
    return layer


def preview_hammock(arts, path=None):
    """거미줄 해먹 + 누운 거미인간 (단계마다 앱 크기 2배, 위: 흰 배경 / 아래: 어두운 배경)."""
    path = path or PREVIEW_HAMMOCK
    big = 2
    cell = round(FRAME * max(HOUSE_SCALE.values()) * big) + 12
    out = Image.new("RGBA", (16 + len(STAGES) * cell, 16 + 2 * cell), (200, 200, 200, 255))
    for c, stage in enumerate(STAGES):
        side = round(FRAME * HOUSE_SCALE[stage] * big)
        art, front = arts["hammock", stage]
        comp = art.copy()
        pet = sit_frame("spider", stage)
        if pet is not None:
            size = door_pet_size(stage, body_scale("spider", stage))
            comp.alpha_composite(pet_lying(pet, HAMMOCK_LIE[stage], DOORS["hammock"][stage], size))
        comp.alpha_composite(front)
        comp = comp.resize((side, side), Image.LANCZOS)
        for b, bg in enumerate([(255, 255, 255), (40, 44, 52)]):
            tile = Image.new("RGBA", (side, side), bg + (255,))
            tile.alpha_composite(comp)
            out.paste(tile, (16 + c * cell + (cell - 12 - side) // 2, 16 + b * cell + (cell - 12 - side)))
    path.parent.mkdir(exist_ok=True)
    out.convert("RGB").save(path)


XMAS_SMOKE = {}  # 단계 → 굴뚝 입구 (그림 좌표) — draw_xmas가 채운다


def smoke_puff():
    """굴뚝 연기 한 모금 (32×32): 짙은 회색 몽글 구름 + 밝은 볼록면. 앱이 여러 장을 띄워 올리며 키우고 흐리게 한다."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    with view(scale=1.0, lift=0):
        blob(img, [C(64, 70, 30), C(40, 76, 22), C(88, 74, 24), C(60, 48, 24), C(80, 54, 18)], X_SMOKE, r=2.0, line=1.6,
             line_color=mix(X_SMOKE, LINE, 0.5),
             marks=[([C(54, 46, 12), C(36, 70, 9), C(78, 50, 8)], X_SMOKE_LIGHT)])
    return finish(img).resize((32, 32), Image.LANCZOS)


# =====================================================================
# 🧊 이글루 — 펭귄의 집 (pet.json "house": "igloo"). 하얀 얼음 벽돌을 둥글게 쌓은 반구 + 앞으로 쑥 나온 둥근 굴 입구
# + 하늘빛 벽돌 줄눈 (줄마다 엇갈림) + 오른쪽 그늘 + 바닥 눈 둔덕 + 반짝이는 얼음 별.
# =====================================================================
I_ICE = (240, 248, 254)
I_ICE_SHADE = (214, 232, 248)
I_SEAM = (156, 200, 236)
I_INSIDE = (54, 78, 118)
I_INSIDE_FLOOR = (84, 112, 150)
I_SNOW = (250, 252, 255)
I_SPARK = (190, 226, 252)

# 펭귄 몸 폭을 같은 방법으로 잰 값 — 단계별 0.46 / 0.39 / 0.43 / 0.48 / 0.53
IGLOO_FILL = {"baby": 0.46, "kinder": 0.39, "child": 0.43, "teenager": 0.48, "adult": 0.53}
IGLOO_DOOR_SIZE = {s: (round(w * IGLOO_FILL[s]), round(w * IGLOO_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
# 반구 크기 배율 (teenager 1.0) — 문은 반구 가운데보다 조금 왼쪽
IGLOO_K = {s: DOOR_SIZE[s][0] / 52 for s in STAGES}
DOORS["igloo"] = {s: _door(64 - 14 * IGLOO_K[s], *IGLOO_DOOR_SIZE[s]) for s in STAGES}


def ice_blocks(cx, base, rx, ry, rows=5):
    """반구 위 얼음 벽돌 줄눈 (가로 줄 + 줄마다 엇갈린 세로 줄) — L 도형 목록."""
    seams = []
    for i in range(1, rows):
        y = base - ry * i / rows
        half = rx * math.sqrt(max(0.0, 1 - ((base - y) / ry) ** 2))
        seams.append(L([(cx - half, y), (cx + half, y)], 1.0))
        y_lo = base - ry * (i - 1) / rows
        n = max(2, round(half * 2 / 18))
        for j in range(n + 1):
            x = cx - half + (j + (0.5 if i % 2 else 0)) * (2 * half / n)
            if cx - half + 3 < x < cx + half - 3:
                seams.append(L([(x, y), (x, y_lo)], 1.0))
    return seams


def draw_igloo(stage):
    """이글루 한 단계 → (캔버스, 문 안쪽, 문턱)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["igloo"][stage]
    k = IGLOO_K[stage]
    cx, base = 64 + 4 * k, FLOOR + 1
    rx, ry = 50 * k, 52 * k
    with view(scale=1.0, lift=0):
        dome = [E(cx - rx, base - ry, cx + rx, base + ry), ]
        blob(img, dome, I_ICE, r=0, line=1.0,
             marks=[([E(cx + rx * 0.15, base - ry * 1.05, cx + rx * 1.4, base + ry * 1.2)], I_ICE_SHADE),
                    (ice_blocks(cx, base, rx, ry), I_SEAM),
                    ([L([(cx - rx * 0.62, base - ry * 0.55), (cx - rx * 0.3, base - ry * 0.86)], 3.0 * k)], WHITE)])
        # 앞으로 나온 둥근 굴 입구 (얼음 벽돌 두 줄)
        dx0, dx1 = d["x"], d["x"] + d["w"]
        pad = 8 * k
        tx0, tx1, ty0 = dx0 - pad, dx1 + pad, d["y"] - pad
        tr = (tx1 - tx0) / 2
        tunnel_seams = [L([(tx0, ty0 + tr + 6 * k), (dx0 - 1, ty0 + tr + 6 * k)], 1.0),
                        L([(dx1 + 1, ty0 + tr + 6 * k), (tx1, ty0 + tr + 6 * k)], 1.0)]
        for a in (150, 115, 65, 30):
            ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
            tunnel_seams.append(L([((tx0 + tx1) / 2 + tr * ca, ty0 + tr - tr * sa), ((tx0 + tx1) / 2 + (tr - pad) * ca, ty0 + tr - (tr - pad) * sa)], 1.0))
        blob(img, arch(tx0, ty0, tx1, base), I_ICE, r=0, line=1.0,
             marks=[(tunnel_seams, I_SEAM), ([E(tx1 - pad * 0.9, ty0, tx1 + pad, base + 4)], I_ICE_SHADE)])
        opening = doorway(img, d, frame=I_ICE_SHADE, frame_light=WHITE, inside=I_INSIDE, floor=I_INSIDE_FLOOR, frame_pad=3.5)
        sill = door_sill(img, d, color=I_SNOW)
        # 바닥 눈 둔덕 (양옆)
        for sx, sw in ((cx - rx - 1 * k, 11 * k), (cx + rx, 9 * k)):
            sx = min(max(sx, 3 + sw), FRAME - 5 - sw)  # 프레임 안에
            blob(img, [E(sx - sw, base - 5 * k, sx + sw, base + 6 * k)], I_SNOW, r=0, line=0.8)
        # 반짝이는 얼음 별
        for sx, sy, ss in ((cx + rx * 0.55, base - ry * 0.7, 0.8), (cx - rx * 0.75, base - ry * 0.25, 0.6), (cx + rx * 0.2, base - ry * 0.95, 0.55)):
            blob(img, [T((sx, sy - 4 * ss * k), (sx + 1.1 * ss * k, sy - 1.1 * ss * k), (sx + 4 * ss * k, sy), (sx + 1.1 * ss * k, sy + 1.1 * ss * k),
                         (sx, sy + 4 * ss * k), (sx - 1.1 * ss * k, sy + 1.1 * ss * k), (sx - 4 * ss * k, sy), (sx - 1.1 * ss * k, sy - 1.1 * ss * k))],
                 I_SPARK, r=0, line=0.5)
    return img, opening, sill


# =====================================================================
# 💡 네온 집 — 흐물이의 집 (pet.json "house": "neon"). 어두운 남보라 간판 판(집 모양) 위에 야광봉 같은 네온 선으로 그린 집 —
# 분홍 지붕 지그재그 + 하늘빛 벽 테 + 초록 아치 문 + 노란 창과 별 + 흐물이 몸처럼 휘는 물결 선. 선마다 은은한 빛 번짐 + 하얀 심.
# =====================================================================
G_BOARD = (30, 24, 52)
G_BOARD_EDGE = (16, 12, 30)
G_INSIDE = (124, 106, 176)  # 문 안은 밝은 보라 — 잉크색 선인 흐물이가 묻히지 않게
G_INSIDE_FLOOR = (96, 80, 140)
G_PINK = (255, 92, 200)
G_CYAN = (80, 232, 255)
G_YELLOW = (255, 238, 96)
G_GREEN = (110, 255, 150)

# 흐물이 몸 폭을 같은 방법으로 잰 값 — 단계별 0.35 / 0.45 / 0.46 / 0.53 / 0.66
NEON_FILL = {"baby": 0.35, "kinder": 0.45, "child": 0.46, "teenager": 0.53, "adult": 0.66}
NEON_DOOR_SIZE = {s: (round(w * NEON_FILL[s]), round(w * NEON_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
NEON_K = {s: DOOR_SIZE[s][0] / 52 for s in STAGES}
DOORS["neon"] = {s: _door(64 - 16 * NEON_K[s], *NEON_DOOR_SIZE[s]) for s in STAGES}


def neon_tube(img, pts, color, w):
    """야광 선 하나: 넓고 흐린 빛 번짐 → 색 선 → 가운데 하얀 심."""
    paint(img, aa(shapes([L(pts, w * 2.6)])), mix(color, G_BOARD, 0.62))
    paint(img, aa(shapes([L(pts, w)])), color)
    paint(img, aa(shapes([L(pts, w * 0.36)])), mix(color, WHITE, 0.7))


def wavy(x0, y0, x1, y1, waves, amp, n=40):
    """두 점 사이를 흐물흐물 물결치는 점 목록 (흐물이 팔다리 같은 곡선)."""
    pts = []
    for i in range(n + 1):
        t = i / n
        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
        pts.append((x, y + amp * math.sin(t * waves * 2 * math.pi)))
    return pts


def draw_neon(stage):
    """네온 집 한 단계 → (캔버스, 문 안쪽, 문턱)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["neon"][stage]
    k = NEON_K[stage]

    def at(x, y):
        return (64 + (x - 64) * k, 122 + (y - 122) * k)

    wx0, wx1, eave, apex = 22, 106, 70, 30
    w = 2.6 * k
    with view(scale=1.0, lift=0):
        board = [T(at(wx0, 122), at(wx0, eave), at(12, eave), at(64, apex - 4), at(116, eave), at(wx1, eave), at(wx1, 122))]
        blob(img, board, G_BOARD, r=1.2, line=1.0, line_color=G_BOARD_EDGE)
        # 지붕: 분홍 지그재그 (꼭대기 노란 별)
        roof = [at(16, eave + 1), at(64, apex), at(112, eave + 1)]
        neon_tube(img, roof, G_PINK, w)
        zig = [at(30 + i * 8, eave - 8 - (6 if i % 2 else 0) - max(0, 4 - abs(i - 4)) * 4.2) for i in range(9)]
        neon_tube(img, zig, G_PINK, w * 0.7)
        sx, sy = at(64, apex - 9)
        star = [(sx + (6.5 if i % 2 == 0 else 2.6) * k * math.sin(i * math.pi / 5), sy - (6.5 if i % 2 == 0 else 2.6) * k * math.cos(i * math.pi / 5)) for i in range(11)]
        neon_tube(img, star, G_YELLOW, w * 0.9)
        # 벽: 하늘빛 테 (아래는 열림) + 처마 밑 흐물흐물 물결 선
        neon_tube(img, [at(wx0 + 4, 119), at(wx0 + 4, eave + 4), at(wx1 - 4, eave + 4), at(wx1 - 4, 119)], G_CYAN, w)
        neon_tube(img, [at(*p) for p in wavy(wx0 + 10, eave + 12, wx1 - 10, eave + 12, 3, 2.6)], G_CYAN, w * 0.6)
        # 창: 노란 네모 + 십자 창살
        cx0, cy0, cx1, cy1 = 76, 88, 98, 108
        neon_tube(img, [at(cx0, cy0), at(cx1, cy0), at(cx1, cy1), at(cx0, cy1), at(cx0, cy0)], G_YELLOW, w * 1.05)
        neon_tube(img, [at((cx0 + cx1) / 2, cy0), at((cx0 + cx1) / 2, cy1)], G_YELLOW, w * 0.5)
        neon_tube(img, [at(cx0, (cy0 + cy1) / 2), at(cx1, (cy0 + cy1) / 2)], G_YELLOW, w * 0.5)
        opening = doorway(img, d, frame=G_GREEN, frame_light=mix(G_GREEN, WHITE, 0.6), inside=G_INSIDE, floor=G_INSIDE_FLOOR, frame_pad=3.2)
        sill = door_sill(img, d, color=mix(G_GREEN, WHITE, 0.3))
    return img, opening, sill


# =====================================================================
# ❄️ 얼음성 — 눈사람의 집 (pet.json "house": "icecastle"). 연하늘·하양 얼음 블록 성벽 (비치는 듯한 빗금 반짝임) + 톱니 성가퀴에
# 매달린 고드름 + 짙은 얼음 파랑 고깔 첨탑 (처마에 눈 테·고드름, 단계가 클수록 많다) + 가운데 탑의 눈송이 둥근 창
# + 서리 낀 얼음 아치 문 (안은 짙은 얼음 파랑 — 하얀 눈사람이 또렷이) + 눈 바닥 + 반짝이는 눈송이.
# =====================================================================
IC_ICE = (226, 242, 252)
IC_ICE_SHADE = (198, 226, 247)
IC_SEAM = (156, 200, 236)
IC_GLINT = (250, 253, 255)
IC_ROOF = (84, 148, 214)
IC_ROOF_BACK = mix(IC_ROOF, (150, 190, 230), 0.3)
IC_ROOF_DARK = mix(IC_ROOF, (30, 60, 120), 0.3)
IC_ROOF_LIGHT = mix(IC_ROOF, WHITE, 0.4)
IC_ICICLE = (236, 248, 255)
IC_FROST = (186, 222, 248)
IC_INSIDE = (38, 70, 136)
IC_INSIDE_FLOOR = (58, 96, 160)
IC_WINDOW = (52, 96, 170)
IC_SNOW = (252, 253, 255)
IC_LINE = (66, 104, 150)  # 얼음 외곽선 — 검정 대신 짙은 얼음빛

# 눈사람 몸 폭을 같은 방법으로 잰 값 — 단계별 0.65 / 0.74 / 0.81 / 0.71 / 0.79
ICECASTLE_FILL = {"baby": 0.65, "kinder": 0.74, "child": 0.81, "teenager": 0.71, "adult": 0.79}
ICECASTLE_DOOR_SIZE = {s: (round(w * ICECASTLE_FILL[s]), round(w * ICECASTLE_FILL[s] * 62 / 52)) for s, (w, _) in DOOR_SIZE.items()}
# 성 크기 배율 (teenager 1.0) — 문은 성 가운데. 아기 성도 너무 작아지지 않게 문 배율보다 덜 줄인다
ICECASTLE_K = {"baby": 0.9, "kinder": 0.94, "child": 0.97, "teenager": 1.0, "adult": 1.04}
DOORS["icecastle"] = {s: _door(64, *ICECASTLE_DOOR_SIZE[s]) for s in STAGES}
# 단계별 탑 (teenager 좌표, k배로 줄임) — (가운데, 폭, 몸 위, 고깔 끝, 앞?) — 뒤 탑은 성벽 뒤, 앞 탑은 성벽 양 끝. 첫 탑은 눈송이 창
ICECASTLE_TOWERS = {
    "baby": [(64, 26, 42, 14, False), (26, 22, 60, 30, True), (102, 22, 60, 30, True)],
    "kinder": [(64, 26, 40, 12, False), (25, 22, 58, 28, True), (103, 22, 58, 28, True)],
    "child": [(64, 24, 38, 12, False), (42, 14, 50, 28, False), (86, 14, 50, 28, False), (24, 21, 58, 26, True), (104, 21, 58, 26, True)],
    "teenager": [(64, 24, 36, 12, False), (42, 15, 48, 24, False), (86, 15, 48, 24, False), (24, 21, 56, 24, True), (104, 21, 56, 24, True)],
    "adult": [(64, 26, 34, 12, False), (42, 16, 46, 22, False), (86, 16, 46, 22, False), (23, 22, 54, 22, True), (105, 22, 54, 22, True)],
}
ICECASTLE_WALL_TOP = 68  # 성벽 위 (teenager 좌표)


def ice_seams(x0, x1, top, bottom, step=9, w=0.8):
    """얼음 블록 줄눈: 가로 줄 + 엇갈린 세로 토막 — L 도형 목록."""
    seams = []
    ys = [top + step * (i + 1) for i in range(int((bottom - top) // step))]
    for i, y in enumerate(ys):
        seams.append(L([(x0 - 2, y), (x1 + 2, y)], w))
        x = x0 + 4 + (step * 0.7 if i % 2 else 0)
        while x < x1 - 2:
            seams.append(L([(x, y - step), (x, y)], w))
            x += step * 1.4
    return seams


def icicles(img, x0, x1, y, k, step=5.0, long=6.0):
    """처마·성가퀴 아래 매달린 고드름 줄 (길고 짧게 번갈아)."""
    tris = []
    x, i = x0, 0
    while x <= x1:
        h = long * k * (1.0, 0.55, 0.75)[i % 3]
        tris.append(T((x - 1.7 * k, y - 1), (x + 1.7 * k, y - 1), (x + 0.25, y + h), (x - 0.25, y + h)))
        x += step * k
        i += 1
    blob(img, tris, IC_ICICLE, r=0, line=0.55, line_color=IC_LINE)


def snowflake(img, cx, cy, r, color=WHITE, line=0.5, w=1.1):
    """눈송이 ❄ — 여섯 갈래 + 갈래마다 작은 V 가지."""
    arms = []
    for i in range(6):
        a = math.radians(90 + 60 * i)
        arms.append(L([(cx, cy), (cx + r * math.cos(a), cy - r * math.sin(a))], w))
        bx, by = cx + r * 0.6 * math.cos(a), cy - r * 0.6 * math.sin(a)
        for da in (-45, 45):
            b = a + math.radians(da)
            arms.append(L([(bx, by), (bx + r * 0.32 * math.cos(b), by - r * 0.32 * math.sin(b))], w * 0.8))
    blob(img, arms, color, r=0, line=line, line_color=IC_LINE)


def sparkle(img, cx, cy, s, color=IC_GLINT):
    """반짝이 별 (네 갈래)."""
    blob(img, [T((cx, cy - 4 * s), (cx + 1.0 * s, cy - 1.0 * s), (cx + 4 * s, cy), (cx + 1.0 * s, cy + 1.0 * s),
                 (cx, cy + 4 * s), (cx - 1.0 * s, cy + 1.0 * s), (cx - 4 * s, cy), (cx - 1.0 * s, cy - 1.0 * s))],
         color, r=0, line=0.5, line_color=IC_LINE)


def ice_tower(img, cx, w, top, tip, k, front=True, rose=False):
    """얼음 탑: 얼음 블록 몸통 (오른쪽 그늘·왼쪽 빗금 반짝임) + 짙은 얼음 파랑 고깔 (눈 테·고드름) + 좁은 아치 창 / 눈송이 둥근 창."""
    x0, x1 = cx - w / 2, cx + w / 2
    blob(img, [T((x0, top), (x1, top), (x1, 124), (x0, 124))], IC_ICE if front else IC_ICE_SHADE, r=0.6, line=0.9, line_color=IC_LINE,
         marks=[([T((cx + w * 0.22, top), (x1 + 1, top), (x1 + 1, 124), (cx + w * 0.22, 124))], IC_ICE_SHADE if front else IC_SEAM),
                (ice_seams(x0, x1, top + 2, 122, step=8 * k), IC_SEAM),
                ([L([(x0 + w * 0.2, top + 14 * k), (x0 + w * 0.42, top + 6 * k)], 1.4 * k),
                  L([(x0 + w * 0.2, top + 24 * k), (x0 + w * 0.36, top + 18 * k)], 1.0 * k)], IC_GLINT)])
    eave = top + 2
    roof = IC_ROOF if front else IC_ROOF_BACK
    cone = [T((x0 - 3 * k, eave), (cx - 1.0, tip + 1.5), (cx, tip), (cx + 1.0, tip + 1.5), (x1 + 3 * k, eave))]
    blob(img, cone, roof, r=0.5, line=0.9, line_color=IC_LINE,
         marks=[([T((cx, tip), (x1 + 4 * k, eave + 1), (cx + w * 0.08, eave + 1))], IC_ROOF_DARK if front else roof),
                ([L([(cx - w * 0.28, eave - 3 * k), (cx - 1.2, tip + 5 * k)], 1.4 * k)], IC_ROOF_LIGHT)])
    # 처마 눈 테 + 고드름
    blob(img, rrect(x0 - 3.5 * k, eave - 2.2 * k, x1 + 3.5 * k, eave + 2.4 * k, 2.2 * k), IC_SNOW, r=0, line=0.75, line_color=IC_LINE)
    icicles(img, x0 - 1 * k, x1 + 1 * k, eave + 2.4 * k, k, step=4.6, long=5.0)
    if rose:  # 가운데 탑: 눈송이 둥근 창
        ry = top + 13 * k
        rr = min(w * 0.32, 7.5 * k)
        blob(img, [C(cx, ry, rr + 2.0 * k)], IC_FROST, r=0, line=0.8, line_color=IC_LINE)
        blob(img, [C(cx, ry, rr)], IC_WINDOW, r=0, line=0.6, line_color=IC_LINE)
        snowflake(img, cx, ry, rr * 0.78, w=1.0 * k, line=0)
    else:
        ww, wh = max(4.0, w * 0.26), max(7.0, w * 0.5)
        wy = top + 8 * k
        blob(img, arch(cx - ww / 2 - 1.4, wy - 1.4, cx + ww / 2 + 1.4, wy + wh + 1.2), IC_FROST, r=0, line=0.6, line_color=IC_LINE)
        blob(img, arch(cx - ww / 2, wy, cx + ww / 2, wy + wh), IC_WINDOW, r=0, line=0.4, line_color=IC_LINE,
             marks=[([L([(cx - ww * 0.15, wy + ww * 0.5), (cx - ww * 0.15, wy + wh * 0.55)], 0.9)], IC_FROST)])
    sparkle(img, cx, tip - 1.0, 0.75 * k)  # 꼭대기 반짝


def ice_wall(img, x0, x1, top, k):
    """성벽: 얼음 블록 벽 + 위 톱니 성가퀴 (눈 모자) + 성가퀴 아래 고드름."""
    mw, gap = 6.0 * k, 4.0 * k
    merlons, caps = [], []
    x = x0 + 1
    while x + mw <= x1 + 0.5:
        merlons.append(T((x, top - 5.5 * k), (x + mw, top - 5.5 * k), (x + mw, top + 1), (x, top + 1)))
        caps.append(E(x - 0.8, top - 7.6 * k, x + mw + 0.8, top - 4.0 * k))
        x += mw + gap
    blob(img, [T((x0, top), (x1, top), (x1, 124), (x0, 124))] + merlons, IC_ICE, r=0.6, line=1.0, line_color=IC_LINE,
         marks=[(ice_seams(x0, x1, top + 2, 122, step=9 * k), IC_SEAM),
                ([L([(x0 + 4, top + 3.5 * k), (x1 - 4, top + 3.5 * k)], 1.0)], IC_SEAM),
                ([L([(x0 + 6 * k, top + 18 * k), (x0 + 13 * k, top + 9 * k)], 1.6 * k),
                  L([(x1 - 16 * k, top + 26 * k), (x1 - 10 * k, top + 18 * k)], 1.2 * k)], IC_GLINT)])
    blob(img, caps, IC_SNOW, r=0.3, line=0.7, line_color=IC_LINE)
    icicles(img, x0 + 3 * k, x1 - 3 * k, top + 4.2 * k, k, step=5.2, long=6.5)


def ice_gate(img, d, k):
    """서리 낀 얼음 아치 문: 쐐기 얼음 블록 아치 테 (꼭대기 눈송이) → 짙은 얼음 파랑 문 안. 문 안쪽 마스크를 돌려준다."""
    x0, x1, y0 = d["x"], d["x"] + d["w"], d["y"]
    pad = 7.5 * k
    ax0, ax1, ay0 = x0 - pad, x1 + pad, y0 - pad
    r = (ax1 - ax0) / 2
    acx, acy = (ax0 + ax1) / 2, ay0 + r
    vs = []
    for a in (165, 135, 105, 75, 45, 15):
        ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
        vs.append(L([(acx + r * ca, acy - r * sa), (acx + (r - pad) * ca, acy - (r - pad) * sa)], 0.9))
    vs += [L([(ax0, acy + 9 * k), (x0 - 1, acy + 9 * k)], 0.9), L([(x1 + 1, acy + 9 * k), (ax1, acy + 9 * k)], 0.9)]
    blob(img, arch(ax0, ay0, ax1, FLOOR + 1), IC_FROST, r=0, line=1.0, line_color=IC_LINE,
         marks=[(vs, IC_SEAM), ([L([(ax0 + 2.5 * k, acy + 6 * k), (acx - r * 0.55, ay0 + r * 0.25)], 1.6 * k)], IC_GLINT)])
    snowflake(img, acx, ay0 + pad * 0.5, pad * 0.42, w=1.0 * k, line=0.45)
    # 안쪽 테 → 문 안 (doorway와 같지만 외곽선은 얼음빛)
    blob(img, arch(x0 - 2.6, y0 - 2.6, x1 + 2.6, FLOOR + 1), IC_ICE, r=0, line=0.9, line_color=IC_LINE)
    return blob(img, arch(x0, y0, x1, FLOOR), IC_INSIDE, r=0, line=0.7, line_color=IC_LINE,
                marks=[([E(x0 - 6, FLOOR - 8, x1 + 6, FLOOR + 8)], IC_INSIDE_FLOOR),
                       ([E(x0 + 5, y0 + 3, x1 - 5, y0 + 20)], mix(IC_INSIDE, (0, 0, 0), 0.15))])


def ice_sill(img, d):
    """눈 문턱 (펫 앞에 온다) — 외곽선까지 넓힌 마스크를 돌려준다."""
    x0, x1 = d["x"], d["x"] + d["w"]
    m = blob(img, rrect(x0 - 7, FLOOR - 2.5, x1 + 7, FLOOR + 3.5, 2.8), IC_SNOW, r=0, line=0.9, line_color=IC_LINE,
             marks=[([E(x0 - 8, FLOOR + 1, x1 + 8, FLOOR + 8)], IC_ICE_SHADE)])
    return grow(m, OUTLINE * 0.9)


def ice_snow_base(img, x0, x1, gap, k):
    """바닥 눈 둔덕 (문 앞은 비운다)."""
    mounds = []
    x, i = x0, 0
    while x <= x1:
        if not (gap[0] <= x <= gap[1]):
            h = (5.0 + (i % 3) * 1.8) * k
            mounds.append(E(max(x - 9 * k, 5), 124 - h, min(x + 9 * k, FRAME - 5), 127))  # 1px 투명 여백 안
        x += 9 * k
        i += 1
    blob(img, mounds, IC_SNOW, r=1.0, line=0.8, line_color=IC_LINE, marks=[([E(x0 - 12, 124, x1 + 12, 133)], IC_ICE_SHADE)])


def draw_icecastle(stage):
    """얼음성 한 단계 → (캔버스, 문 안쪽, 문턱)."""
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = DOORS["icecastle"][stage]
    k = ICECASTLE_K[stage]

    def X(x):
        return 64 + (x - 64) * k

    def Y(y):
        return 122 + (y - 122) * k

    towers = [(X(cx), w * k, Y(top), Y(tip), front) for cx, w, top, tip, front in ICECASTLE_TOWERS[stage]]
    with view(scale=1.0, lift=0):
        for i, (cx, w, top, tip, front) in enumerate(towers):
            if not front:
                ice_tower(img, cx, w, top, tip, k, front=False, rose=(i == 0))
        fronts = [t for t in towers if t[4]]
        ice_wall(img, fronts[0][0], fronts[-1][0], Y(ICECASTLE_WALL_TOP), k)
        for cx, w, top, tip, _ in fronts:
            ice_tower(img, cx, w, top, tip, k)
        opening = ice_gate(img, d, k)
        sill = ice_sill(img, d)
        ice_snow_base(img, X(10), X(118), (d["x"] - 12 * k, d["x"] + d["w"] + 12 * k), k)
        # 반짝이는 눈송이·별
        for sx, sy, ss in ((10, 40, 0.8), (118, 36, 0.9), (40, 15, 0.55), (90, 14, 0.5)):
            snowflake(img, X(sx), Y(sy), 4.2 * ss * k + 1.2, color=IC_GLINT, w=1.0, line=0.5)
        for sx, sy, ss in ((52, 58, 0.55), (78, 52, 0.5), (16, 84, 0.5), (112, 90, 0.55)):
            sparkle(img, X(sx), Y(sy), ss * k)
    return img, opening, sill


HOUSE_DRAW = {"baby": draw_house_baby, "kinder": draw_house_kinder, "child": draw_house_child,
              "teenager": draw_house_teenager, "adult": draw_house_adult}


def draw(kind="house", stage="teenager"):
    """(슈퍼샘플 캔버스, 문 안쪽 마스크, 문턱 마스크)."""
    if kind == "haunted":
        return HAUNTED_DRAW[stage]()
    if kind == "xmas":
        return draw_xmas(stage)
    if kind == "castle":
        return draw_castle(stage)
    if kind == "shack":
        return draw_shack(stage)
    if kind == "charger":
        return draw_charger(stage)
    if kind == "cave":
        return draw_cave(stage)
    if kind == "modern":
        return draw_modern(stage)
    if kind == "igloo":
        return draw_igloo(stage)
    if kind == "neon":
        return draw_neon(stage)
    if kind == "hammock":
        return draw_hammock(stage)
    if kind == "icecastle":
        return draw_icecastle(stage)
    return HOUSE_DRAW[stage]()


def front_layer(img, opening, sill, door=DOOR):
    """펫 앞에 올 부분만: 문 주변(문틀·아치 위 벽 모서리)에서 문 안쪽을 뺀 것 + 문턱."""
    d = door
    pad = 8
    with view(scale=1.0, lift=0):
        region = shapes([T((d["x"] - pad, d["y"] - pad), (d["x"] + d["w"] + pad, d["y"] - pad),
                           (d["x"] + d["w"] + pad, FLOOR + 6), (d["x"] - pad, FLOOR + 6))])
    keep = ImageChops.lighter(ImageChops.subtract(region, opening), aa(sill))
    out = img.copy()
    out.putalpha(ImageChops.multiply(img.getchannel("A"), keep))
    return out


def door_pet_size(stage, body=1.0):
    """문간 펫 스프라이트 한 변 (128 그림 좌표) — 앱: 화면 DOOR_PET × 몸 배율, 그림은 HOUSE_SCALE배로 보인다."""
    return DOOR_PET * STAGE_SCALE[stage] * body / HOUSE_SCALE[stage]


def pet_in_door(pet, door=DOOR, size=DOOR_PET):
    """앱과 같은 방식: 펫 프레임을 size(그림 좌표)로 줄이고, 문 가운데·발이 문턱 뒤에 오게 놓은 뒤 문 사각형으로 자른 128 레이어."""
    size = round(size)
    small = pet.resize((size, size), Image.LANCZOS)
    cx = door["x"] + door["w"] / 2
    left = round(cx - size / 2)
    top = round(door["y"] + door["h"] + SILL_HIDE + size * FEET_PAD - size)
    layer = Image.new("RGBA", (FRAME, FRAME), (0, 0, 0, 0))
    layer.paste(small, (left, top), small)
    clip = Image.new("L", (FRAME, FRAME), 0)
    clip.paste(255, (door["x"], door["y"], door["x"] + door["w"], door["y"] + door["h"]))
    layer.putalpha(ImageChops.multiply(layer.getchannel("A"), clip))
    return layer


def build(out_dir=OUT_DIR, kinds=KINDS):
    """모든 단계의 집 (KINDS 모든 종류)을 그려 저장한다. {(kind, stage): (그림, 앞 레이어)}를 돌려준다.
    kinds: 이 종류만 다시 그린다 (예: python tools/draw_house.py xmas)."""
    out_dir = Path(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    arts = {}
    for kind in kinds:
        for stage in STAGES:
            door = DOORS[kind][stage]
            img, opening, sill = draw(kind, stage)
            art = finish(img)
            front = finish(HAMMOCK_FRONT[stage] if kind == "hammock" else front_layer(img, opening, sill, door))
            name = f"{kind}_{stage}"
            art.save(out_dir / f"{name}.png")
            front.save(out_dir / f"{name}_front.png")
            meta = {"door": door}
            if kind == "xmas":  # 굴뚝 연기 자리 (ui/house.js가 xmas_smoke.png를 피워 올린다)
                meta["smoke"] = {"x": round(XMAS_SMOKE[stage][0], 1), "y": round(XMAS_SMOKE[stage][1], 1)}
            if kind == "hammock":  # 누울 자리 (ui/house.js가 펫을 여기로 옮겨 눕힌다)
                meta["lie"] = HAMMOCK_LIE[stage]
            (out_dir / f"{name}.json").write_text(json.dumps(meta, indent=2) + "\n")
            arts[kind, stage] = (art, front)
    if "xmas" in kinds:
        smoke_puff().save(out_dir / "xmas_smoke.png")
    if "house" not in kinds:
        return arts
    # 예전 이름 (teenager 집) — 호환용 별칭
    art, front = arts["house", "teenager"]
    art.save(out_dir / "house.png")
    front.save(out_dir / "house_front.png")
    (out_dir / "house.json").write_text(json.dumps({"door": DOOR}, indent=2) + "\n")
    return arts


def body_scale(pet_id, stage):
    """pet.json stage_size (없으면 1)."""
    f = ROOT / "ui" / "pets" / pet_id / "pet.json"
    return json.loads(f.read_text()).get("stage_size", {}).get(stage, 1.0) if f.is_file() else 1.0


def sit_frame(pet_id, stage):
    """펫 시트의 sit_front 첫 프레임 (없으면 None)."""
    d = ROOT / "ui" / "pets" / pet_id
    sheet = d / f"sheet_{stage}.png"
    if not sheet.is_file():
        return None
    man = json.loads((d / "pet.json").read_text())
    row, px = man["animations"]["sit_front"]["row"], man.get("frame_sizes", {}).get(stage, FRAME)
    return Image.open(sheet).convert("RGBA").crop((0, row * px, px, (row + 1) * px)).resize((FRAME, FRAME), Image.LANCZOS)


def preview(arts, path=PREVIEW):
    """teenager 집 (그림 / 앞 레이어 / 고양이와 함께) — 예전 미리보기와 같다."""
    house, front = arts["house", "teenager"]
    with_pet = house.copy()
    with_pet.alpha_composite(pet_in_door(sit_frame("cat", "teenager"), DOOR, door_pet_size("teenager")))
    with_pet.alpha_composite(front)
    tiles = [house, front, with_pet]
    big = 2
    out = Image.new("RGBA", (len(tiles) * (FRAME * big + 16) + 16, FRAME * big * 2 + 48), (0, 0, 0, 0))
    for row, bg in enumerate([(255, 255, 255), (40, 44, 52)]):
        for i, t in enumerate(tiles):
            cell = Image.new("RGBA", (FRAME, FRAME), bg + (255,))
            cell.alpha_composite(t)
            out.paste(cell.resize((FRAME * big, FRAME * big), Image.NEAREST),
                      (16 + i * (FRAME * big + 16), 16 + row * (FRAME * big + 16)))
    bg = Image.new("RGBA", out.size, (200, 200, 200, 255))
    bg.alpha_composite(out)
    path.parent.mkdir(exist_ok=True)
    bg.convert("RGB").save(path)


def _house_rows_preview(arts, rows, path, under=None):
    """단계마다 앱 크기(128 × HOUSE_SCALE, 2배 확대)로 rows의 (집 종류, 동물)을 한 줄씩. 아래 절반은 어두운 배경.
    under(comp, stage): 동물을 앉히기 전에 집 위에 더 그린다 (굴뚝 연기)."""
    big = 2
    cell = round(FRAME * max(HOUSE_SCALE.values()) * big) + 12
    out = Image.new("RGBA", (16 + len(STAGES) * cell, 16 + 2 * len(rows) * cell), (200, 200, 200, 255))
    for c, stage in enumerate(STAGES):
        side = round(FRAME * HOUSE_SCALE[stage] * big)
        for k, (kind, pet_id) in enumerate(rows):
            art, front = arts[kind, stage]
            comp = art.copy()
            if under:
                under(comp, stage)
            pet = sit_frame(pet_id, stage)
            if pet is not None:
                comp.alpha_composite(pet_in_door(pet, DOORS[kind][stage], door_pet_size(stage, body_scale(pet_id, stage))))
            comp.alpha_composite(front)
            comp = comp.resize((side, side), Image.LANCZOS)
            for b, bg in enumerate([(255, 255, 255), (40, 44, 52)]):
                tile = Image.new("RGBA", (side, side), bg + (255,))
                tile.alpha_composite(comp)
                out.paste(tile, (16 + c * cell + (cell - 12 - side) // 2, 16 + (b * len(rows) + k) * cell + (cell - 12 - side)))
    path.parent.mkdir(exist_ok=True)
    out.convert("RGB").save(path)


def preview_all(arts, path=PREVIEW_ALL):
    _house_rows_preview(arts, [("house", "cat")], path)


def preview_haunted(arts, path=PREVIEW_HAUNTED):
    _house_rows_preview(arts, [("haunted", "pumpkin")], path)


def preview_xmas(arts, path=PREVIEW_XMAS):
    """크리스마스 벽돌집 + 루돌프 / + 산타 (굴뚝 위 연기 세 모금을 앱처럼 겹쳐 본다)."""
    puff = smoke_puff()

    def smoke(comp, stage):
        sx, sy = XMAS_SMOKE[stage]
        for j, (rise, size) in enumerate(((0, 10), (8, 13), (16, 16))):  # house.js: 오르며 커진다
            p = puff.resize((size, size), Image.LANCZOS)
            p.putalpha(p.getchannel("A").point(lambda v, a=(1.0, 0.75, 0.45)[j]: int(v * a)))
            comp.alpha_composite(p, (max(0, round(sx - size / 2 + 1.5 * j)), max(0, round(sy - size / 2 - rise))))

    _house_rows_preview(arts, [("xmas", "rudolph"), ("xmas", "santa")], path, under=smoke)


def preview_castle(arts, path=PREVIEW_CASTLE):
    """호그와트 성 + 해리 / 헤르미온느 / 해그리드."""
    _house_rows_preview(arts, [("castle", "harry"), ("castle", "hermione"), ("castle", "hagrid")], path)


def preview_shack(arts, path=PREVIEW_SHACK):
    """쓰러져 가는 나무집 + 볼드모트 / 디멘터."""
    _house_rows_preview(arts, [("shack", "voldemort"), ("shack", "dementor")], path)


def preview_charger(arts, path=PREVIEW_CHARGER):
    """충전 스테이션 + 무쇠인간."""
    _house_rows_preview(arts, [("charger", "musoe")], path)


def preview_cave(arts, path=PREVIEW_CAVE):
    """돌 동굴 + 디멘터."""
    _house_rows_preview(arts, [("cave", "dementor")], path)


def preview_modern(arts, path=PREVIEW_MODERN):
    """검은 모던 하우스 + 박쥐인간."""
    _house_rows_preview(arts, [("modern", "bat")], path)


def preview_igloo(arts, path=PREVIEW_IGLOO):
    """이글루 + 펭귄."""
    _house_rows_preview(arts, [("igloo", "penguin")], path)


def preview_neon(arts, path=PREVIEW_NEON):
    """네온 집 + 흐물이."""
    _house_rows_preview(arts, [("neon", "heumul")], path)


def preview_icecastle(arts, path=PREVIEW_ICECASTLE):
    """얼음성 + 눈사람 / 얼음공주 / 빨간머리공주."""
    _house_rows_preview(arts, [("icecastle", "snowman"), ("icecastle", "iceprincess"), ("icecastle", "redprincess")], path)


def main():
    if sys.argv[1:] in (["castle"], ["shack"]):  # 호그와트 성·나무집만 다시 그린다
        arts = build(kinds=("castle", "shack"))
        preview_castle(arts)
        preview_shack(arts)
        print("ok: castle + shack houses")
        return
    if sys.argv[1:] in (["charger"], ["cave"], ["modern"]):  # 충전 스테이션·동굴·모던 하우스만 다시 그린다
        arts = build(kinds=("charger", "cave", "modern"))
        preview_charger(arts)
        preview_cave(arts)
        preview_modern(arts)
        print("ok: charger + cave + modern houses")
        return
    if sys.argv[1:] == ["igloo"]:  # 이글루만 다시 그린다
        preview_igloo(build(kinds=("igloo",)))
        print("ok: igloo houses")
        return
    if sys.argv[1:] == ["neon"]:  # 네온 집만 다시 그린다
        preview_neon(build(kinds=("neon",)))
        print("ok: neon houses")
        return
    if sys.argv[1:] == ["hammock"]:  # 거미줄 해먹만 다시 그린다
        preview_hammock(build(kinds=("hammock",)))
        print("ok: hammock houses")
        return
    if sys.argv[1:] == ["icecastle"]:  # 얼음성만 다시 그린다
        preview_icecastle(build(kinds=("icecastle",)))
        print("ok: icecastle houses")
        return
    if sys.argv[1:] == ["xmas"]:  # 크리스마스 벽돌집만 다시 그린다
        preview_xmas(build(kinds=("xmas",)))
        print("ok: xmas houses")
        return
    if sys.argv[1:] == ["haunted"]:  # 귀신의 집만 다시 그린다 (몸 배율이 바뀌어 문을 넓혔을 때)
        preview_haunted(build(kinds=("haunted",)))
        print("ok: haunted houses")
        return
    arts = build()
    preview(arts)
    preview_all(arts)
    preview_haunted(arts)
    preview_xmas(arts)
    preview_castle(arts)
    preview_shack(arts)
    preview_charger(arts)
    preview_cave(arts)
    preview_modern(arts)
    preview_igloo(arts)
    preview_neon(arts)
    preview_hammock(arts)
    preview_icecastle(arts)
    print("ok: houses + haunted houses + xmas houses + castles + shacks + chargers + caves + modern houses + igloos + neon houses + hammocks + ice castles")


if __name__ == "__main__":
    main()
