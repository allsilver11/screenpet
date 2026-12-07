// 하우스 창: 집 그림 + 문간에 앉은 동물 + 말풍선·음식 고르기 (common.js를 먼저 읽음).
// 🏘️ 나온 펫마다 집 창이 하나씩 (house, house-1, house-2). 같이 사는 집이면 집 그림은 첫 펫(house-state.kind·home_stage)의 것이고
// 문간엔 안에 있는 펫이 백엔드가 정한 차례대로 앉음 (house-state.pet이 바뀌면 앉은 모습부터).
// 동물이 집 안에 있는 동안(house-state.housed) 문간 애니메이션은 여기서 정함:
// 대개 sit_front, 가끔(20–40초마다) 10–20초 sleep, 집을 누르면 2초 wave.
// 먹기·성장 축하·갸웃·하트는 백엔드(pet-render)가 정한 대로 보임. 집 안에서 자라면 집이 작게 폴짝 뜀 (말풍선 "I grew up!!"은 백엔드 pet-say,
// 집 크기는 백엔드가 곧이어 house-state로 바꿈 — 새 그림을 미리 받아 두었다가 한 번에 바꿔 깜빡이지 않음).
// 집은 동물의 단계에 맞는 그림(house/<kind>_<stage>.png — pet.json house: 보통 house, 호박 haunted,
// 루돌프·산타 xmas — 굴뚝에서 연기가 피어오름, 해리·헤르미온느·해그리드 castle 호그와트 성, 볼드모트 shack 쓰러져 가는 나무집,
// 디멘터 cave 돌 동굴, 무쇠인간 charger 충전 스테이션, 박쥐인간 modern 검은 모던 하우스, 펭귄 igloo 이글루, 흐물이 neon 네온 집, 거미인간 hammock 거미줄 해먹,
// 눈사람 icecastle 얼음성)을
// 128 × HOUSE_SCALE[stage] 크기로 창 오른쪽 아래에 그림 (창 크기는 src-tauri/src/house.rs가 같은 배율로 맞춤).
// 그림 json에 lie {x, y, angle}이 있으면 (해먹) 문간 동물을 그 자리로 옮겨 비스듬히 눕히고 살살 흔듦 — 잠잘 땐 돌리지 않고 웅크림.
const { invoke } = window.__TAURI__.core;
// 전역 event.listen은 손님 창 앞으로 보낸 pet-render까지 받음 — 이 창 앞으로 온 것만 들음
const here = window.__TAURI__.webviewWindow.getCurrentWebviewWindow();
// 이 창 앞으로 온 이벤트만 들음
const listen = (event, handler) => (window.spOn || ((t, e, h) => t.listen(e, h)))(here, event, handler);

const houseEl = document.getElementById("house");
const frontEl = document.getElementById("house-front");
const doorEl = document.getElementById("door");
const petEl = document.getElementById("door-pet");
const bubbleEl = document.getElementById("bubble");
const pickerEl = document.getElementById("picker");
const favBtn = document.getElementById("fav");

// 백엔드가 정하는 동작 (하우스 안에서 먹을 때) — 그 밖엔 문간 동작을 여기서 고름
const BACKEND_ANIMS = new Set(["eat", "level_up", "tilt", "heart"]);
const SLEEP_EVERY = [20000, 40000];
const SLEEP_FOR = [10000, 20000];
const WAVE_MS = 2000;
// 단계별 집 크기 배율 (src-tauri/src/house.rs house_scale, tools/draw_house.py HOUSE_SCALE와 같음)
const HOUSE_SCALE = { baby: 0.55, kinder: 0.68, child: 0.82, teenager: 1.0, adult: 1.12 };
// 집 그림 한 변 (그림 좌표)
const ART_SIZE = 128;
// 문간 스프라이트 한 변 (화면 px) = 이 값 × 몸 배율 — teenager 집 문(52) / 0.7 (프레임 안에서 몸이 차지하는 폭).
// 단계마다 문 사각형이 이 크기의 펫을 같은 비율로 채우도록 그려져 있음 (tools/draw_house.py DOOR_PET)
const DOOR_PET = (52 - 2) / 0.7;
// 프레임 아래쪽 빈 공간 비율 — 발이 문턱 바로 뒤에 오도록 그만큼 내림
const FEET_PAD_RATIO = 0.1;
// 문턱 뒤로 발을 숨기는 깊이 (그림 px, tools/draw_house.py SILL_HIDE와 같은 6)
const SILL_HIDE = 6;

// 지금 그림 이름 (house_<stage> | haunted_<stage> | xmas_<stage> | castle_<stage> | shack_<stage> | charger_<stage> | cave_<stage> | modern_<stage> | igloo_<stage> | neon_<stage> | hammock_<stage> | icecastle_<stage>)과 그 문 사각형 (그림 좌표)
let art = null;
let door = { x: 30, y: 60, w: 52, h: 62 };
// 누울 자리 (그림 json lie — 해먹만): { x, y: 스프라이트 가운데 (그림 좌표), angle: CSS 회전 도 } 또는 null
let lie = null;
// 해먹에서 잘 땐 돌리지 않고 스프라이트 한 변의 이만큼 위로 (tools/draw_house.py HAMMOCK_NAP_LIFT와 같음)
const NAP_LIFT = 0.12;
// 해먹 흔들림: 기울기 ±SWAY_DEG도, 한 번 오가는 데 SWAY_MS
const SWAY_DEG = 2.5;
const SWAY_MS = 4000;
let house = { pet: null, stage: "teenager", scale: 1, hungry: false, housed: false, kind: null, home_stage: null };
let manifest = null;
let display = 64;
let backendAnim = "sit_front";
let localAnim = "sit_front";
let localUntil = 0;
let nextSleep = performance.now() + rand(SLEEP_EVERY);
let animStart = performance.now();
let loadSeq = 0;
let loadedKey = null;
// 지금 시트 { url, img } — 문 크기가 바뀌면 다시 크기를 맞춤
let sheet = null;

// [lo, hi) 사이 난수
function rand([lo, hi]) {
  return lo + Math.random() * (hi - lo);
}

// 집 그림 단계 (집 주인의 단계 — 옛 상태엔 없어서 문간 동물의 단계)
function homeStage() {
  return house.home_stage ?? house.stage;
}

// 지금 단계의 집 크기 배율
function houseScale() {
  return HOUSE_SCALE[homeStage()] ?? 1;
}

// 집 종류를 고르는 기준 (src-tauri/src/house.rs house_kind, core manifest house_kind와 같음)
const HOUSE_KINDS = new Set(["house", "haunted", "xmas", "castle", "shack", "charger", "cave", "modern", "igloo", "neon", "hammock", "icecastle"]);

// pet.json house가 있으면 그 집, 없으면 보통 집
function houseKind(m) {
  return HOUSE_KINDS.has(m.house) ? m.house : "house";
}

// 지금 집 종류·단계의 그림 이름 (집 종류는 백엔드가 집 주인으로 정해 보냄 — 없으면 문간 동물의 것)
function artName(m) {
  const kind = HOUSE_KINDS.has(house.kind) ? house.kind : houseKind(m);
  return `${kind}_${homeStage()}`;
}

// 집 그림·앞 레이어·문간을 지금 단계 크기로 놓음 (집은 창 오른쪽 아래에 붙음)
function placeHouse() {
  const k = houseScale();
  const side = ART_SIZE * k;
  houseEl.style.left = "auto";
  houseEl.style.right = "0";
  houseEl.style.width = side + "px";
  houseEl.style.height = side + "px";
  houseEl.style.backgroundSize = `${side}px ${side}px`;
  frontEl.style.width = side + "px";
  frontEl.style.height = side + "px";
  doorEl.style.left = door.x * k + "px";
  doorEl.style.top = door.y * k + "px";
  doorEl.style.width = door.w * k + "px";
  doorEl.style.height = door.h * k + "px";
  placeSmoke(k);
  sizePet();
}

// 굴뚝 연기 (크리스마스 벽돌집 — <art>.json "smoke" {x, y}): 짙은 회색 한 모금(house/xmas_smoke.png) 셋이
// 굴뚝 입구에서 번갈아 피어올라 커지며 흐려짐 (CSS .smoke-puff 반복 애니메이션, 크기·높이는 집 배율 --k)
const SMOKE_PUFFS = 3;
const SMOKE_SECS = 3.6;
let smoke = null;
let smokeEl = null;

// 굴뚝 연기를 집 배율 k에 맞춰 놓음
function placeSmoke(k) {
  if (!smoke) {
    smokeEl?.remove();
    smokeEl = null;
    return;
  }
  if (!smokeEl) {
    smokeEl = document.createElement("div");
    smokeEl.id = "smoke";
    for (let i = 0; i < SMOKE_PUFFS; i++) {
      const p = document.createElement("img");
      p.className = "smoke-puff";
      p.src = "house/xmas_smoke.png";
      p.alt = "";
      p.style.animationDuration = `${SMOKE_SECS}s`;
      p.style.animationDelay = `${(-i * SMOKE_SECS) / SMOKE_PUFFS}s`;
      smokeEl.appendChild(p);
    }
    houseEl.insertBefore(smokeEl, houseEl.firstChild);
  }
  smokeEl.style.left = smoke.x * k + "px";
  smokeEl.style.top = smoke.y * k + "px";
  smokeEl.style.setProperty("--k", k);
}

// 첫 그림이 정해지면 보임 (house.html은 art-pending으로 시작함). 끝내 못 읽어도 ART_WAIT_MS 뒤엔 기본 집이라도 보임
const ART_WAIT_MS = 3000;
// 그림이 준비됐으니 집을 보임
function showHouse() {
  document.body.classList.remove("art-pending");
}
setTimeout(showHouse, ART_WAIT_MS);

// 단계(또는 동물 종류)가 바뀌었으면 그 단계 그림과 문을 읽음
// seq: loadPet의 순번 — 읽는 사이 다른 동물/단계로 바뀌었으면 버림
async function loadArt(name, seq) {
  const dir = "house";
  if (`${dir}/${name}` === art) return;
  let d = null;
  let puff = null;
  let bed = null;
  const read = async (from) => {
    const meta = await (await fetch(`${from}/${name}.json`)).json();
    // 그림을 먼저 받아 풀어 둠 — 없는 그림을 바로 끼우면 집이 잠깐 비어 보임
    await Promise.all([decodeSheet(`${from}/${name}.png`), decodeSheet(`${from}/${name}_front.png`)]);
    d = meta.door;
    puff = meta.smoke ?? null;
    bed = meta.lie ?? null;
  };
  try {
    await read(dir);
  } catch {
    // 그림이 없으면 예전 집 (teenager)
  }
  if (seq !== loadSeq) return;
  if (!d) {
    name = "house";
    d = { x: 30, y: 60, w: 52, h: 62 };
  }
  art = `${dir}/${name}`;
  door = d;
  smoke = puff;
  lie = bed;
  houseEl.style.backgroundImage = `url(${dir}/${name}.png)`;
  frontEl.src = `${dir}/${name}_front.png`;
  placeHouse();
  showHouse();
}

// 문간 스프라이트 크기: 화면 DOOR_PET × 몸 배율 (그림을 읽기 전에 시트가 먼저 와도 다시 맞춤)
function sizePet() {
  if (!sheet || !manifest) return;
  display = Math.round(DOOR_PET * house.scale);
  petEl.style.width = display + "px";
  const sunk = -(SILL_HIDE * houseScale() + display * FEET_PAD_RATIO);
  petEl.style.bottom = lie ? "auto" : sunk + "px";
  const k = display / manifest.frame_size;
  petEl.style.backgroundImage = `url(${sheet.url})`;
  petEl.style.backgroundSize = `${sheet.img.width * k}px ${sheet.img.height * k}px`;
}

// 문간 동물 시트를 읽음 (동물·단계·배율·집 그림이 바뀌었을 때만)
async function loadPet() {
  const key = `${house.pet}/${house.stage}/${house.scale}/${house.kind}/${house.home_stage}`;
  if (!house.pet || key === loadedKey) return;
  const seq = ++loadSeq;
  const { manifest: m, url, img } = await loadPetSheet(house.pet, house.stage);
  if (seq !== loadSeq) return; // 그 사이 다른 동물/단계로 바뀜
  await loadArt(artName(m), seq);
  if (seq !== loadSeq) return;
  loadedKey = key;
  manifest = m;
  sheet = { url, img };
  placeHouse();
  animStart = performance.now();
}

// 문간 동물의 지금 애니메이션을 정함 (바뀌면 처음부터)
function setLocal(anim, ms, now) {
  if (anim !== localAnim) animStart = now;
  localAnim = anim;
  localUntil = ms ? now + ms : 0;
}

// 지금 문간에 보일 동작
function currentAnim(now) {
  if (BACKEND_ANIMS.has(backendAnim)) return backendAnim;
  if (localUntil && now >= localUntil) {
    setLocal("sit_front", 0, now);
    nextSleep = now + rand(SLEEP_EVERY);
  }
  if (localAnim === "sit_front" && now >= nextSleep) setLocal("sleep", rand(SLEEP_FOR), now);
  return localAnim;
}

const writeDoorPet = styleWriter(petEl);

// 매 프레임 문간 동물을 그림 (집 안에 없으면 숨김)
function draw(now) {
  const hide = !house.housed || !manifest;
  if (petEl.hidden !== hide) petEl.hidden = hide;
  if (!hide) {
    const anim = currentAnim(now);
    const a = manifest.animations;
    const spec = a[anim] ?? a.sit_front ?? a.idle;
    const f = frameIndex(spec, now - animStart);
    writeDoorPet("backgroundPosition", `${-f * display}px ${-spec.row * display}px`);
    placeLying(anim, now);
  }
  requestAnimationFrame(draw);
}

// 해먹(lie)이면 문간 동물을 누울 자리로 옮겨 눕히고 살살 흔듦 (잠잘 땐 돌리지 않고 조금 올려 웅크림). 아니면 문 가운데 바닥 (CSS 기본)
function placeLying(anim, now) {
  if (!lie) {
    writeDoorPet("left", "");
    writeDoorPet("top", "");
    writeDoorPet("transform", "");
    return;
  }
  const k = houseScale();
  const nap = anim === "sleep";
  const sway = Math.sin((now / SWAY_MS) * 2 * Math.PI) * SWAY_DEG * (nap ? 0.5 : 1);
  const y = (lie.y - door.y) * k - (nap ? display * NAP_LIFT : 0);
  writeDoorPet("left", `${((lie.x - door.x) * k).toFixed(1)}px`);
  writeDoorPet("top", `${y.toFixed(1)}px`);
  writeDoorPet("transform", `translate(-50%, -50%) rotate(${((nap ? 0 : lie.angle) + sway).toFixed(2)}deg)`);
}

const listeningState = listen("house-state", (e) => {
  const wasHoused = house.housed;
  const wasPet = house.pet;
  house = e.payload;
  if (house.housed && (!wasHoused || house.pet !== wasPet)) {
    // 막 들어왔거나 문간 차례가 바뀌었음 — 앉은 모습부터
    setLocal("sit_front", 0, performance.now());
    nextSleep = performance.now() + rand(SLEEP_EVERY);
  }
  loadPet();
});

// 첫 로드 땐 내 동물의 지금 모습을 slot_info("pet")로 물음 (이벤트가 먼저 왔으면 그쪽이 새것)
let gotRender = false;
const listeningRender = listen("pet-render", (e) => {
  gotRender = true;
  const anim = e.payload.anim;
  if (anim !== backendAnim && BACKEND_ANIMS.has(anim)) animStart = performance.now();
  if (anim === "level_up" && backendAnim !== "level_up" && e.payload.housed) houseHop();
  if (anim === "eat") speech.hidePicker();
  backendAnim = anim;
});

// 집 안에서 성장: 집이 작게 폴짝 (CSS 한 번)
function houseHop() {
  houseEl.classList.remove("house-hop");
  void houseEl.offsetWidth; // 애니메이션 재시작
  houseEl.classList.add("house-hop");
}
houseEl.addEventListener("animationend", (e) => {
  if (e.target === houseEl) houseEl.classList.remove("house-hop");
});

// 집을 눌렀는데 배고프지 않으면 손 흔들기
listen("house-wave", () => setLocal("wave", WAVE_MS, performance.now()));

const speech = setupSpeech({ bubbleEl, pickerEl, favBtn, getManifest: () => manifest });

// 집을 누른 채 DRAG_PX 넘게 움직이면 집을 끔 (창은 src-tauri/src/house.rs가 커서를 따라 옮기고, 놓으면 바닥에 앉힘).
// 움직이지 않고 놓으면 예전처럼 누르기 (배고프면 음식 고르기, 아니면 손 흔들기)
const DRAG_PX = 5;
let press = null;

houseEl.addEventListener("mousedown", (e) => {
  if (e.button === 0) press = { x: e.screenX, y: e.screenY, dragging: false };
});

window.addEventListener("mousemove", (e) => {
  if (!press) return;
  if (!(e.buttons & 1)) {
    // 창 밖에서 놓았음 — 끌기는 백엔드가 버튼 상태로 끝냄
    endPress();
    return;
  }
  if (!press.dragging && Math.hypot(e.screenX - press.x, e.screenY - press.y) > DRAG_PX) {
    press.dragging = true;
    document.body.classList.add("dragging");
    speech.hidePicker();
    invoke("house_drag_start");
  }
});

window.addEventListener("mouseup", (e) => {
  if (e.button !== 0 || !press) return;
  const clicked = !press.dragging;
  endPress();
  if (clicked) invoke("house_click");
});

// 누르기·끌기를 끝냄
function endPress() {
  press = null;
  document.body.classList.remove("dragging");
}

// 집을 우클릭해도 트레이와 같은 메뉴
houseEl.addEventListener("contextmenu", () => invoke("show_menu"));

blockWebviewDefaults();

// 그리기 고리는 먼저 돌림 — 첫 그림을 못 읽어도 다음 house-state로 다시 그릴 수 있게
requestAnimationFrame(draw);

(async () => {
  placeHouse();
  // 듣기 시작한 뒤에 지금 상태를 물음 — 그 사이 바뀐 것은 이벤트로 옴
  await Promise.all([listeningState, listeningRender]);
  house = await invoke("house_state");
  const own = await invoke("slot_info", { label: "pet" }).catch(() => null);
  if (!gotRender && own?.render && BACKEND_ANIMS.has(own.render.anim)) {
    backendAnim = own.render.anim;
    animStart = performance.now();
  }
  await loadPet();
})();
