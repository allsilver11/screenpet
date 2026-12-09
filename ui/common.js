// 여러 창이 같이 쓰는 도우미 모음임 (펫·하우스·손님 창 등이 다른 스크립트보다 먼저 읽음).
// 시트 읽기(decodeSheet), 프레임 계산(frameIndex·hopLeapFrame), 말풍선·음식 고르기(setupSpeech), 글 칸(noteField), 창 키 처리.
// 동글 펫 그림 확장자: 배포 파일을 만들 때 tools/pack_webp.py가 "webp"로 바꿈 (저장소에는 PNG)
const PET_ART_EXT = "png";

// 창들이 같이 쓰는 것: 시트 읽기, 프레임 계산, 말풍선, 음식 고르기 (펫·하우스 창), 글 쓰는 창의 키.
// 일반 스크립트끼리는 최상위 const가 겹치면 안 되므로 window.__TAURI__는 함수 안에서만 꺼냄.

async function decodeSheet(url) {
  const img = new Image();
  img.src = url;
  await img.decode();
  return img;
}

// 동물 id의 pet.json과 단계별 시트 sheet_<stage>.png → { manifest, url, img, dir }.
// 돌려주는 manifest.frame_size는 이 단계 시트의 칸 크기임
async function loadPetSheet(id, stageName) {
  const manifest = await (await fetch(`pets/${id}/pet.json`)).json();
  const url = `pets/${id}/sheet_${stageName}.${PET_ART_EXT}`;
  // 크게 보이는 단계는 시트 칸이 2배임 (frame_sizes, tools/sprite_spec.py frame_px). 표시 크기는 칸과 상관없음 — head·neck 표도 이 칸의 px
  const frameSize = manifest.frame_sizes?.[stageName] ?? manifest.frame_size;
  const img = await decodeSheet(url);
  return { manifest: { ...manifest, frame_size: frameSize }, url, img, dir: `pets/${id}/` };
}

// 지난 시간(ms)에 맞는 프레임 번호를 돌려줌 (loop: false면 마지막 프레임에서 멈춤)
function frameIndex(spec, elapsedMs) {
  // 이벤트가 이번 프레임 시각 뒤에 와서 animStart가 더 늦을 수 있음 — 음수 칸은 없음
  const n = Math.max(0, Math.floor((elapsedMs / 1000) * spec.fps));
  return spec.loop === false ? Math.min(n, spec.frames - 1) : n % spec.frames;
}

// 큰 점프(백엔드 anim "bigjump") 그림이 없는 동물은 hop 줄로 대신함: hop을 그냥 틀면 땅 위에서 미리 떠 버리니까,
// 웅크림(hop 0)을 코어 hop::BIG_JUMP_CROUCH_SECS 동안 버티다가 뜨는 순간 hop 1, 그다음 hop 2로 내려설 때까지
const LEAP_CROUCH_MS = 500;
// 점프 애니메이션 프레임: 웅크리는 동안은 0, 그 뒤로 fps대로 감
function hopLeapFrame(spec, elapsedMs) {
  if (elapsedMs < LEAP_CROUCH_MS) return 0;
  const n = Math.floor(((elapsedMs - LEAP_CROUCH_MS) / 1000) * spec.fps);
  return Math.min(1 + n, spec.frames - 1);
}

// 값이 그대로면 쓰지 않는 스타일 쓰기 (rAF는 화면 주사율마다 돎 — 칸이 그대로인 프레임은 아무것도 건드리지 않음).
// 이 요소의 그 속성은 이 함수로만 씀
function styleWriter(el) {
  const shown = {};
  return (prop, value) => {
    if (shown[prop] === value) return;
    shown[prop] = value;
    el.style[prop] = value;
  };
}

// 말풍선(`pet-say`)과 음식 고르기(`food-picker`). 백엔드는 지금 동물이 있는 창에만(emit_to) 보냄.
// getManifest() = 지금 동물의 pet.json (대사 목록). 돌려주는 hidePicker는 먹기 시작하면 부름.
// isQuiet() = 참이면 다른 말풍선·음식 고르기를 띄우지 않음 (손님 편지를 말풍선에 보이는 동안 — 무엇도 덮지 않게, 그냥 버림).
// hideBubble은 편지를 띄우기 전에 부름 (남은 숨김 타이머도 끔)
// 곁에 있기·하루 일과·집중 친구의 말 (코어 brain_presence.rs) — 펫 창과 하우스 창이 같이 씀. pet.json에 있으면 그쪽이 먼저
const RHYTHM_SPEECH = {
  welcome_back: ["you're back!!"],
  good_morning: ["good morning!"],
  lunch_time: ["lunch time?"],
  go_to_bed: ["go to bed~"],
  yawn: ["*yaaawn*", "yawn~"],
  break_time: ["break time!"],
  focus: ["focus!"],
};

// 말풍선과 음식 고르기를 창에 붙임. 백엔드 이벤트를 듣고 버튼을 백엔드에 알림
function setupSpeech({ bubbleEl, pickerEl, favBtn, getManifest, isQuiet = () => false }) {
  const { invoke } = window.__TAURI__.core;
  // 전역 event.listen은 다른 창 앞으로 보낸(emit_to) 이벤트까지 받음 — 이 창 앞으로 온 것만 들음
  const here = window.__TAURI__.webviewWindow.getCurrentWebviewWindow();
  // 이 창 앞으로 온 이벤트만 들음
  const listen = (event, handler) => (window.spOn || ((t, e, h) => t.listen(e, h)))(here, event, handler);
  let bubbleTimer = null;
  let pickerTimer = null;
  // 글 말풍선(pet-say-text: "<이름>: busy~" 같은 알림)이 이때까지 떠 있음 — 그동안 짧은 대사(ouch! 등)는 덮지 않고 버림
  let messageUntil = 0;

  // 음식 고르기를 숨김
  function hidePicker() {
    pickerEl.hidden = true;
    clearTimeout(pickerTimer);
  }

  // 말풍선에 글을 ms 동안 보임
  function showBubble(text, ms) {
    const span = document.createElement("span");
    span.textContent = text;
    bubbleEl.replaceChildren(span);
    bubbleEl.hidden = false;
    clearTimeout(bubbleTimer);
    bubbleTimer = setTimeout(() => {
      bubbleEl.hidden = true;
    }, ms);
  }

  // 백엔드가 고른 상황(chatter/tickle/grumpy/hiss/hungry/full/level_up/ignore)에 맞는 대사를
  // pet.json speech에서 랜덤으로 띄움. 그 동물에 없는 상황이면 말풍선 없음.
  listen("pet-say", (e) => {
    const lines = getManifest()?.speech?.[e.payload] ?? RHYTHM_SPEECH[e.payload] ?? [];
    if (!lines.length || !pickerEl.hidden || isQuiet()) return; // 음식 고르기 버튼·편지 쪽지가 우선
    if (Date.now() < messageUntil) return; // 알림 글이 우선 (친구한테 던졌다 되돌아와 떨어질 때 busy~가 ouch!에 가리지 않게)
    showBubble(lines[Math.floor(Math.random() * lines.length)], 1500);
  });

  // 백엔드가 정한 글자 그대로 (친구가 데려갈 때 "off to <name>'s~ brb!", 부탁 거절 "<name>: busy~")
  listen("pet-say-text", (e) => {
    if (typeof e.payload !== "string" || !e.payload || !pickerEl.hidden || isQuiet()) return;
    showBubble(e.payload, 2500);
    messageUntil = Date.now() + 2500;
  });

  // 배고플 때 클릭하면 머리 위에 🍚 (좋아하는 것) 🍱 버튼 — 간식·물은 트레이·우클릭 메뉴에서 언제든
  listen("food-picker", (e) => {
    if (isQuiet()) return; // 편지 말풍선이 우선
    favBtn.textContent = e.payload.emoji;
    favBtn.title = e.payload.name;
    bubbleEl.hidden = true;
    pickerEl.hidden = false;
    clearTimeout(pickerTimer);
    pickerTimer = setTimeout(hidePicker, 6000);
  });

  // 하우스로 가기 시작하면 펫 창의 음식 고르기는 닫음
  listen("hide-picker", hidePicker);

  for (const btn of pickerEl.querySelectorAll("button")) {
    // 버튼을 누르는 게 펫 잡기(하우스 클릭)로 이어지지 않게 함
    btn.addEventListener("mousedown", (e) => e.stopPropagation());
    btn.addEventListener("click", (e) => {
      e.stopPropagation();
      invoke("feed", { food: btn.dataset.food });
      hidePicker();
    });
  }

  // 말풍선을 숨김
  function hideBubble() {
    bubbleEl.hidden = true;
    clearTimeout(bubbleTimer);
  }

  return { hidePicker, hideBubble };
}

// 글을 쓰는 창: 우클릭 메뉴·새로 고침만 막고 타자는 그대로. Enter는 글 넣기 (버튼 위면 그 버튼만 눌리게, 한글 조합 중이면 글자 확정), Esc는 닫기
function setupFormKeys({ submit, close } = {}) {
  window.addEventListener("contextmenu", (e) => e.preventDefault());
  window.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      if (!e.isComposing && e.target.tagName !== "BUTTON") submit?.();
    } else if (e.key === "Escape") close?.();
    else if (e.key === "F5" || (e.ctrlKey && (e.key === "r" || e.key === "R"))) e.preventDefault();
  });
}

// 한 줄 글 칸 (편지·포스트잇): 쓴 글을 max자에서 자르고, 글자 수가 바뀌면 showCount(글자 수, max)를 부름. open(max)로 비우고 포커스
function noteField(inputEl, showCount) {
  let max = 80;
  // 글자 수를 다시 셈
  const count = () => showCount([...inputEl.value].length, max);
  inputEl.addEventListener("input", () => {
    const chars = [...inputEl.value];
    if (chars.length > max) inputEl.value = chars.slice(0, max).join("");
    count();
  });
  return {
    // 칸을 비우고 최대 n자로 맞춘 뒤 포커스함
    open(n) {
      max = n || 80;
      inputEl.maxLength = max * 2; // maxlength는 UTF-16 단위 — 이모지도 들어가게 넉넉히, 글자 수는 위에서 자른다
      inputEl.value = "";
      count();
      inputEl.focus();
    },
  };
}

// 키보드 UI가 없는 창: 웹뷰 기본 동작(우클릭 메뉴, F5, Ctrl+R, Alt+F4 등)을 막음.
function blockWebviewDefaults() {
  window.addEventListener("contextmenu", (e) => e.preventDefault());
  window.addEventListener("keydown", (e) => e.preventDefault());
}

// 글자를 클립보드에 (펫 머리 위 친구 코드 띠, 코드 창). 클릭 처리기 안에서 부름. 성공하면 true
async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // 예전 방식: 숨긴 입력칸을 골라 복사
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    let ok = false;
    try {
      ok = document.execCommand("copy");
    } catch {}
    ta.remove();
    return ok;
  }
}

// 🖱️ 칸의 불투명한 테두리 (펫 창이 몸 그림 밖 클릭을 뒤 화면으로 통과시키게 — main.js syncHitBox, 백엔드 hit_box)
// data = 칸 하나의 RGBA (size × size). 알파가 거의 없는 점은 뺌. 그린 게 없으면 null. x1·y1은 끝(미포함)
function opaqueBox(data, size) {
  let x0 = size, y0 = size, x1 = -1, y1 = -1;
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      if (data[(y * size + x) * 4 + 3] > 32) {
        if (x < x0) x0 = x;
        if (x > x1) x1 = x;
        if (y < y0) y0 = y;
        if (y > y1) y1 = y;
      }
    }
  }
  return x1 < 0 ? null : { x0, y0, x1: x1 + 1, y1: y1 + 1 };
}

// 칸 테두리(시트 px)를 화면의 펫 네모(pet = getBoundingClientRect) 위로 옮기고 pad만큼 넓힘. flip이면 좌우 반전.
// box가 없으면(그림을 못 읽음) 펫 네모 전체
function hitRect(pet, box, size, flip, pad) {
  const k = pet.width / size;
  const b = box ?? { x0: 0, y0: 0, x1: size, y1: size };
  const x0 = flip ? size - b.x1 : b.x0;
  return {
    x: Math.round(pet.left + x0 * k - pad),
    y: Math.round(pet.top + b.y0 * k - pad),
    w: Math.round((b.x1 - b.x0) * k + 2 * pad),
    h: Math.round((b.y1 - b.y0) * k + 2 * pad),
  };
}
// 🖱️ 끝
