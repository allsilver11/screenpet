"""펫 창의 클릭 받는 곳 — 창은 몸보다 넓은 네모(위로 말풍선 자리, 몸 둘레 빈칸)라서, 몸 그림 밖을 누르면 뒤 화면으로 통과시킴.

웹뷰(main.js)가 지금 칸의 불투명한 테두리(common.js opaqueBox → hitRect)를 `hit_box`로 알리고,
게임 루프가 커서가 그 밖이면 창을 클릭 통과로 둠 (코어 geom::passes_click). 펫 주변 화면이 안 눌리던 버그 (v0.7.11).
"""
import json
from pathlib import Path

from conftest import needs_node, run_node

ROOT = Path(__file__).resolve().parent.parent
COMMON = (ROOT / "ui" / "common.js").read_text(encoding="utf-8")
MAIN = (ROOT / "ui" / "main.js").read_text(encoding="utf-8")
SRC = ROOT / "src-tauri" / "src"


def _fns():
    start = COMMON.index("// 🖱️ 칸의 불투명한 테두리")
    return COMMON[start:COMMON.index("// 🖱️ 끝", start)]


@needs_node
def test_opaque_box_finds_the_drawn_pixels():
    data = [0] * (4 * 4 * 4)
    for x, y in ((1, 1), (2, 2)):
        data[(y * 4 + x) * 4 + 3] = 255
    data[(3 * 4 + 3) * 4 + 3] = 10  # 거의 투명한 점은 몸이 아님
    js = f"{_fns()}\nconsole.log(JSON.stringify([opaqueBox({data}, 4), opaqueBox(new Array(64).fill(0), 4)]));"
    assert json.loads(run_node("-e", js).stdout) == [{"x0": 1, "y0": 1, "x1": 3, "y1": 3}, None]


@needs_node
def test_hit_rect_maps_the_box_onto_the_pet_and_mirrors_when_flipped():
    pet = {"left": 10, "top": 20, "width": 128, "height": 128}
    box = {"x0": 8, "y0": 32, "x1": 24, "y1": 64}
    js = (
        f"{_fns()}\nconsole.log(JSON.stringify([hitRect({json.dumps(pet)}, {json.dumps(box)}, 64, false, 4),"
        f" hitRect({json.dumps(pet)}, {json.dumps(box)}, 64, true, 4), hitRect({json.dumps(pet)}, null, 64, false, 4)]));"
    )
    normal, flipped, whole = json.loads(run_node("-e", js).stdout)
    assert normal == {"x": 22, "y": 80, "w": 40, "h": 72}
    assert flipped == {"x": 86, "y": 80, "w": 40, "h": 72}
    assert whole == {"x": 6, "y": 16, "w": 136, "h": 136}


def test_the_pet_page_reports_its_hit_box_and_keeps_the_code_tag_clickable():
    assert 'invoke("hit_box"' in MAIN
    assert "opaqueBox(" in MAIN and "hitRect(" in MAIN
    send = MAIN[MAIN.index("function syncHitBox("):]
    send = send[: send.index("\n}\n")]
    assert "codetagEl" in send


def test_the_app_passes_clicks_outside_the_body_through():
    main = (SRC / "main.rs").read_text(encoding="utf-8")
    assert "fn hit_box(" in main and "hit_box," in main
    slots = (SRC / "slots.rs").read_text(encoding="utf-8")
    body = slots[slots.index("fn sync_click_through("):]
    body = body[: body.index("\n    }\n")]
    assert "passes_click(" in body and "is_held()" in body and "note_open" in body
    game = (SRC / "game_loop.rs").read_text(encoding="utf-8")
    assert "Input::HitBox" in game and ".set_cursor(" in game
