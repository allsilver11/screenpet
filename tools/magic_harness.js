// ui/magic.js(✨ 결투·빛줄기·나기니·사슴·서리·용알·🔥 모닥불)를 가짜 캔버스·rAF 위에서 돌려 보는 도구 (브라우저 없이, tools/test_magic_ui.py가 쓴다).
// node tools/magic_harness.js → 결과 JSON. 실제 그림은 보지 못한다 — 프레임 수, 남은 효과·흐려짐·펑 수, 그린 횟수만.

const fs = require("fs");
const path = require("path");
const vm = require("vm");

const SRC = fs.readFileSync(path.join(__dirname, "..", "ui", "magic.js"), "utf8");

/** 가짜 창 하나에 magic.js를 올림 */
function load() {
  const counts = {};
  // 그리기 차례: 부른 함수 이름과 globalCompositeOperation 바꾼 값 (🖐️ 서리 닦기 — 서리 바로 뒤에 지우고 되돌리는지)
  const calls = [];
  const grad = { addColorStop() {} };
  const ctx = new Proxy(
    {},
    {
      get(_, name) {
        return (...args) => {
          counts[name] = (counts[name] || 0) + 1;
          calls.push(name);
          return name.startsWith("create") ? grad : undefined;
        };
      },
      set(_, name, value) {
        if (name === "globalCompositeOperation") calls.push(`op:${value}`);
        return true;
      },
    },
  );
  const canvas = { width: 0, height: 0, getContext: () => ctx };
  let rafs = [];
  let now = 0;
  const listeners = {};
  const sandbox = {
    document: { getElementById: () => canvas, documentElement: { style: {} } },
    window: {
      innerWidth: 1920,
      innerHeight: 1040,
      addEventListener() {},
      __TAURI__: { webviewWindow: { getCurrentWebviewWindow: () => ({ listen: (name, f) => (listeners[name] = f) }) } },
    },
    performance: { now: () => now },
    requestAnimationFrame: (f) => rafs.push(f),
    location: { search: "" },
    URLSearchParams,
    Math,
    Number,
    Array,
    Object,
    console,
  };
  vm.runInNewContext(SRC, sandbox);
  return {
    listeners: () => Object.keys(listeners).sort(),
    send: (name, payload) => listeners[name]({ payload }),
    /** 프레임 n번 (걸린 것이 없으면 멈춤) — 돈 프레임 수 */
    frames(n) {
      let k = 0;
      while (rafs.length && k < n) {
        now += 16;
        const r = rafs;
        rafs = [];
        r.forEach((f) => f(now));
        k++;
      }
      return k;
    },
    rafs: () => rafs.length,
    calls: () => calls.slice(),
    count: (name) => counts[name] || 0,
    alive: () => vm.runInContext("mgFx.length", sandbox),
    ghosts: () => vm.runInContext("mgGhosts.length", sandbox),
    pops: () => vm.runInContext("mgPops.length", sandbox),
  };
}

const duel = (reach, light = "red") => ({ kind: "duel", red: [100, 300], green: [700, 300], clash: [400, 300], reach, width: 8, light });
const bolt = { kind: "bolt", from: [100, 100], to: [400, 200], color: "green", width: 6 };
const frost = { kind: "frost", x: 0, y: 0, size: 300, inward: [1, 1], level: 0.8 };
const stag = { kind: "stag", x: 300, y: 300, size: 120, dir: 1, alpha: 1 };
const snake = { kind: "snake", x: 500, y: 1000, size: 200, dir: -1, t: 1, alpha: 0.5 };
const out = {};
let h = load();
out.listeners = h.listeners();
out.idle = h.rafs();
// 이상한 값은 버리고, 많아도 MG_MAX까지
h.send("trail-magic", [{ kind: "nope", x: 1, y: 1 }, { ...bolt, from: [NaN, 0] }, { ...stag, size: 0 }, null, { ...frost, level: 0 }, stag]);
out.filtered = h.alive();
h.send("trail-magic", Array.from({ length: 40 }, () => stag));
out.capped = h.alive();
// 서리만이면 한 번만 그리고 프레임을 돌리지 않음
h = load();
h.send("trail-magic", [frost]);
out.frost_rafs = h.rafs();
out.frost_drawn = h.count("arc") > 0;
// 결투·사슴·뱀은 프레임을 돌림, 금빛 결투도
h = load();
h.send("trail-magic", [duel(1, "gold"), stag, snake, frost]);
out.moving_frames = h.frames(30);
out.ellipses = h.count("ellipse");
// 맞부딪혀 있던 결투가 사라지면 펑, 빛줄기는 흐려짐 → 잠깐 뒤 멈춤
h.send("trail-magic", [bolt]);
h.frames(3);
h.send("trail-magic", []);
out.pops = h.pops();
out.ghosts = h.ghosts();
out.end_frames = h.frames(500);
out.rafs_end = h.rafs();
out.pops_end = h.pops();
out.ghosts_end = h.ghosts();
// 아직 뻗는 중이던 결투가 사라지면 펑 없음
h = load();
h.send("trail-magic", [duel(0.5)]);
h.frames(2);
h.send("trail-magic", []);
out.no_pop = h.pops();
// 🥚 용알·🐉 아기 용 (해그리드): 이상한 값은 버리고 프레임을 돌림, 아기 용은 끝 무렵 불 퐁 (그라데이션)
const egg = { kind: "egg", x: 400, y: 900, size: 30, crack: 0.5 };
const baby = { kind: "hatchling", x: 400, y: 900, size: 50, t: 4.2, len: 5, dir: 1 };
h = load();
h.send("trail-magic", [egg, baby, { ...egg, crack: NaN }, { ...baby, len: 0 }]);
out.hagrid_filtered = h.alive();
out.hagrid_frames = h.frames(20);
out.hagrid_ellipses = h.count("ellipse");
out.hagrid_flame = h.count("createRadialGradient");
// 🔥 모닥불 (해그리드): 이상한 값은 버리고 프레임을 돌리며 불빛·돌·불꽃·불티를 그림, 꺼진 불은 장작만
const fire = { kind: "campfire", x: 600, y: 1000, size: 60, level: 1 };
h = load();
h.send("trail-magic", [fire, { ...fire, level: NaN }]);
out.fire_filtered = h.alive();
out.fire_frames = h.frames(20);
out.fire_glow = h.count("createRadialGradient");
out.fire_curves = h.count("quadraticCurveTo");
out.fire_arcs = h.count("arc");
h = load();
h.send("trail-magic", [{ ...fire, level: 0 }]);
h.frames(1);
out.out_glow = h.count("createRadialGradient");
out.out_rects = h.count("roundRect");
// 🪄 날아간 지팡이 · 💡 루모스 불빛 (⚔️ 결투·마법사): 이상한 값은 버리고 프레임을 돌리며 지팡이 (선)·빛 번짐 (그라데이션)을 그림
const wand = { kind: "wand", from: [400, 900], to: [460, 1000], k: 0.5, size: 40 };
const glow = { kind: "glow", x: 300, y: 800, size: 90, level: 1 };
h = load();
h.send("trail-magic", [wand, glow, { ...wand, k: NaN }, { ...glow, size: 0 }]);
out.wizard_filtered = h.alive();
out.wizard_frames = h.frames(10);
out.wizard_glow = h.count("createRadialGradient");
out.wizard_turns = h.count("rotate");
// 🌑 녹스 연기: 이상한 값은 버리고 프레임을 돌리며 검은 연기 덩이 (그라데이션 원)를 그림
const puff = { kind: "puff", x: 300, y: 800, size: 40, k: 0.4 };
h = load();
h.send("trail-magic", [puff, { ...puff, k: NaN }, { ...puff, size: 0 }]);
out.puff_filtered = h.alive();
out.puff_frames = h.frames(10);
out.puff_gradients = h.count("createRadialGradient");
out.puff_arcs = h.count("arc");
// 🦦 은빛 수달 (헤르미온느 패트로누스) · 👻 영혼 줄기 (디멘터): 이상한 값은 버리고 프레임을 돌리며 그림 — 수달은 몸 (타원)·꼬리 (곡선)·기울기 (rotate),
// 영혼 줄기는 일렁이는 가닥 (곡선)·빨려 올라가는 작은 빛 (그라데이션 원)
const otter = { kind: "otter", x: 500, y: 400, size: 120, dir: -1, alpha: 1, tilt: 0.3, t: 0.8 };
const soul = { kind: "soul", from: [900, 980], to: [900, 760], width: 36, level: 0.8, t: 1 };
h = load();
h.send("trail-magic", [otter, soul, { ...otter, tilt: NaN }, { ...soul, to: [NaN, 1] }, { ...soul, width: 0 }]);
out.otter_soul_filtered = h.alive();
out.otter_soul_frames = h.frames(10);
out.otter_soul_ellipses = h.count("ellipse");
out.otter_soul_curves = h.count("quadraticCurveTo") + h.count("bezierCurveTo");
out.otter_soul_turns = h.count("rotate");
out.otter_soul_gradients = h.count("createRadialGradient");
h = load();
h.send("trail-magic", [{ ...soul, level: 0 }]);
h.frames(3);
out.soul_dim_curves = h.count("quadraticCurveTo") + h.count("bezierCurveTo");
// 🖐️ 서리 닦은 자리: 서리 위에 지우고 (destination-out) 바로 되돌림, 서리처럼 가만히 (프레임 안 돌림), 이상한 값은 버림, MG_MAX와 따로 셈
const wipe = { kind: "frost_wipe", x: 60, y: 40, r: 30, clear: 1 };
h = load();
h.send("trail-magic", [frost, ...Array.from({ length: 30 }, (_, i) => ({ ...wipe, x: 20 + 8 * i })), { ...wipe, r: 0 }, { ...wipe, clear: NaN }, { ...wipe, x: Infinity }, stag]);
out.wipe_alive = h.alive();
h = load();
h.send("trail-magic", [wipe, frost]);
out.wipe_rafs = h.rafs();
out.wipe_calls = h.calls();
// 😜 말썽이: 💣 폭탄 (공·꼭지·심지·불꽃) · 💥 펑 (섬광·연기·별·BOOM 글자) · 💢 화난 표시 — 이상한 값은 버리고 프레임을 돌림, 다 지난 펑은 안 그림
const bomb = { kind: "bomb", x: 500, y: 900, size: 30, fuse: 0.6, t: 1.2 };
const boom = { kind: "boom", x: 700, y: 1000, size: 160, k: 0.2 };
const anger = { kind: "anger", x: 300, y: 800, size: 28, t: 3 };
h = load();
h.send("trail-magic", [bomb, boom, anger, { ...bomb, fuse: NaN }, { ...boom, size: 0 }, { ...anger, t: Infinity }]);
out.rascal_filtered = h.alive();
out.rascal_frames = h.frames(10);
out.rascal_text = h.count("fillText");
out.rascal_curves = h.count("quadraticCurveTo");
out.rascal_flash = h.count("createRadialGradient");
h = load();
h.send("trail-magic", [{ ...boom, k: 1 }]);
h.frames(2);
out.boom_done_text = h.count("fillText");
// 😜 💥 금은 서리처럼 가만히 (받을 때 한 번만 그림) · 돌멩이·글자·날아가는 그물은 프레임을 돌림 · 내려앉은 그물도 가만히 · 이상한 값은 버림
const crack = { kind: "crack", x: 400, y: 300, size: 150, seed: 7, alpha: 1 };
const letters = { kind: "letters", x: 900, y: 900, floor: 1000, dir: -1, size: 22, t: 1.0, seed: 11 };
const net = { kind: "net", x: 600, y: 1000, w: 260, h: 120, k: 1, tear: 0 };
h = load();
h.send("trail-magic", [crack, net, { ...crack, alpha: 0 }, { ...net, w: NaN }, { ...letters, floor: Infinity }]);
out.crack_alive = h.alive();
out.crack_rafs = h.rafs();
out.crack_calls = h.calls();
h = load();
h.send("trail-magic", [letters, { kind: "pebble", x: 300, y: 300, size: 20, k: 0.5 }, { ...net, k: 0.4 }]);
out.letters_frames = h.frames(5);
out.letters_text = h.count("fillText");
h = load();
h.send("trail-magic", [{ ...letters, t: 4.6 }]);
h.frames(2);
out.letters_done_text = h.count("fillText");
// ❄️ 얼음공주 눈꽃 회오리 (눈송이 선) · 🧊 얼음 상자 (반투명 네모) — 이상한 값은 버리고 프레임을 돌림, 다 지난 것은 안 그림
const flurry = { kind: "flurry", x: 400, y: 700, size: 120, k: 0.4 };
const cube = { kind: "ice_cube", x: 600, y: 1000, size: 90, k: 0.5 };
h = load();
h.send("trail-magic", [flurry, cube, { ...flurry, k: NaN }, { ...cube, size: 0 }, { ...cube, y: Infinity }]);
out.princess_filtered = h.alive();
out.princess_frames = h.frames(10);
out.princess_strokes = h.count("stroke");
out.princess_cube_rects = h.count("fillRect") + h.count("roundRect");
h = load();
h.send("trail-magic", [{ ...flurry, k: 1 }]);
h.frames(2);
out.princess_done = h.count("stroke");
// 🦶 얼음공주 쾅: 바닥을 따라 퍼지는 얼음 물결 (타원) + 뾰족 얼음 조각 — 이상한 값은 버리고, 다 지나면 안 그림
const quake = { kind: "ice_quake", x: 900, y: 1000, size: 700, k: 0.35 };
h = load();
h.send("trail-magic", [quake, { ...quake, size: 0 }, { ...quake, k: NaN }, { ...quake, size: 9000 }]);
out.quake_alive = h.alive();
out.quake_frames = h.frames(6);
out.quake_ellipses = h.count("ellipse");
out.quake_shards = h.count("fill");
h = load();
h.send("trail-magic", [{ ...quake, k: 1 }]);
h.frames(2);
out.quake_done = h.count("ellipse") + h.count("fill");
process.stdout.write(JSON.stringify(out));
