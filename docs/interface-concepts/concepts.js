"use strict";

const concepts = {
  editor: ["Редактор сценариев", "Код, структура файла и журнал выполнения в одном окне.", "Выберите команду слева или измените текст через «Править код»."],
  remote: ["Плавающий пульт", "Запуск и запись поверх Блокнота. Целевое окно остаётся в поле зрения.", "Нажмите «Запись», щёлкните по листу Блокнота и остановите запись."],
  steps: ["Сценарий по шагам", "У каждого действия видны параметры и соответствующая строка исходного кода.", "Выберите шаг, чтобы найти его в коде, или запустите сценарий."],
};
const icons = {
  play: 0xe768, pause: 0xe769, stop: 0xe71a, record: 0xe7c8, check: 0xe73e,
  file: 0xe8a5, code: 0xe943, terminal: 0xe756, window: 0xe737, click: 0xe962,
  wait: 0xe916, type: 0xe765, key: 0xe751, log: 0xe8a4, pin: 0xe718,
  down: 0xe70d, up: 0xe70e, minimize: 0xe921, maximize: 0xe922, close: 0xe8bb,
  edit: 0xe70f, note: 0xe70b,
};
const fileName = "Ввод в Блокнот.cms";
const initialSource = [
  '#name "Ввод в Блокнот"', "", "// Фокус в области ввода",
  "LCLICK(320, 180)", "WAITMS(300)", "", "// Проверка ввода",
  'KEYSTRING("Проверка ввода")', "KEYPRESS(#ENTER)", 'PRINT("Ввод завершён")',
].join("\n");
const catalog = {
  LCLICK: ["Щелчок мыши", "click"], WAITMS: ["Ожидание", "wait"],
  KEYSTRING: ["Ввод текста", "type"], KEYPRESS: ["Нажатие клавиши", "key"],
  PRINT: ["Сообщение в журнал", "log"],
};
const scene = document.querySelector("#scene");
const frame = document.querySelector("#frame");
const esc = (s) => String(s).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const icon = (id) => '<i aria-hidden="true" class="ico">' + String.fromCodePoint(icons[id]) + "</i>";
const mark = '<span class="mark" aria-hidden="true"></span>';
const chromeButtons = '<span class="windowbtns" aria-hidden="true">' + ["minimize","maximize","close"].map(icon).join("") + "</span>";
let mode, source = initialSource, actions, timerId, since = 0, elapsed = 0, dueAt = 0, remaining = 0;
let state = "ready", selected = 4, cursor = 0, drawer = false, paperText = "";
let recording = [], lastClick = 0, lastPoint = null, errors = [];
let journal = [["—", "Открыт " + fileName], ["—", "Целевое окно выбрано · Блокнот"]];
const roundTime = ms => String(Math.floor(ms/60000)).padStart(2,"0") + ":" + String(Math.floor(ms/1000)%60).padStart(2,"0");
const labels = {ready:"Готов", running:"Выполняется", paused:"На паузе", recording:"Идёт запись"};
const idle = () => state === "ready";
const totalMs = () => elapsed + (["running","recording"].includes(state) ? Date.now() - since : 0);

function readSource() {
  errors = [];
  actions = [];
  source.split("\n").forEach((raw, row) => {
    const s = raw.trim();
    if (!s || s.startsWith("//") || /^#name\s+"[^"]*"$/i.test(s)) return;
    const m = /^([A-Z]+)\s*\((.*)\)$/i.exec(s);
    const op = m && m[1].toUpperCase();
    const arg = m && m[2].trim();
    const valid = op === "LCLICK" ? /^\d+\s*,\s*\d+$/.test(arg)
      : op === "WAITMS" ? /^\d{1,7}$/.test(arg)
      : op === "KEYSTRING" || op === "PRINT" ? /^"[^"]*"$/.test(arg)
      : op === "KEYPRESS" && /^#ENTER$/i.test(arg);
    if (!valid) { errors.push(row); return; }
    const value = arg.replace(/^"|"$/g, "");
    const param = op === "LCLICK" ? arg.replace(/\s*,\s*/, " × ")
      : op === "WAITMS" ? value + " мс" : op === "KEYPRESS" ? "Enter" : value;
    actions.push({row, op, value, param, label: catalog[op][0], glyph: catalog[op][1]});
  });
}
function highlighted(line) {
  return line.split(/(\/\/.*$|"[^"]*"|#\w+|\b[A-Z]+\b|\d+)/g).map(token => {
    const type = token.startsWith("//") ? "comment" : token.startsWith('"') ? "str"
      : token.toLowerCase() === "#name" ? "dir" : token.startsWith("#") ? "key"
      : /^[A-Z]+$/.test(token) ? "cmd" : /^\d+$/.test(token) ? "num" : "";
    return type ? '<span class="t-' + type + '">' + esc(token) + "</span>" : esc(token);
  }).join("");
}
function codeLines() {
  return source.split("\n").map((l,i) => `<button class="line-btn ${selected===i?"selected":""}" data-row="${i}" aria-label="Строка ${i+1}"><span class="ln">${i+1}</span><span class="src">${highlighted(l) || " "}</span></button>`).join("");
}
function btn(cmd, text, glyph, style = "soft", disabled = false, shortcut = "") {
  return `<button class="btn ${style}" data-cmd="${cmd}" title="${esc(text)}" ${disabled ? "disabled" : ""}>${icon(glyph)}${text ? "<span>"+esc(text)+"</span>" : ""}${shortcut ? "<kbd>"+shortcut+"</kbd>" : ""}</button>`;
}
function transport(compact = false) {
  if (state === "recording") return btn("stop", "Остановить запись", "stop", "primary") +
    btn("play", compact ? "Старт" : "Запустить", "play", "soft", true);
  const playing = state === "running", paused = state === "paused";
  return btn("play", playing ? "Пауза" : paused ? "Продолжить" : compact ? "Старт" : "Запустить", playing ? "pause" : "play", "primary", state === "recording", compact || playing || paused ? "" : "F5") +
    `<button class="btn soft" data-cmd="stop" title="Остановить" aria-label="Остановить" ${idle() ? "disabled" : ""}>${icon("stop")}</button>` +
    btn("record", "Запись", "record", "soft record", !idle());
}
function status() { return `<span class="status"><i class="led"></i>${labels[state]}</span>`; }
function chrome(sub) { return `<div class="app-chrome"><div class="app-id">${mark} CmsDesk</div><span class="chrome-file">${sub}</span>${chromeButtons}</div>`; }
function sourceEdit() { return btn("edit", "Править код", "edit", "edit-btn", !idle()); }
function log(message) { journal.push([new Date().toLocaleTimeString("ru-RU", {hour12:false}), message]); }
function editor() {
  const outline = actions.map(a => `<button class="nav-row ${a.row===selected?"chosen":""}" data-row="${a.row}">${icon(a.glyph)}${a.label}</button>`).join("");
  const lines = journal.slice(-20).map(([t,m]) => `<div><time>${esc(t)}</time>${esc(m)}</div>`).join("");
  return `<section class="editor-win">${chrome("Редактор сценариев")}
    <div class="toolbar">${transport()}<i class="vbar"></i>${btn("check","Проверить","check","",!idle())}<div class="grow"></div><div class="device">${icon("window")} Окно · Блокнот</div></div>
    <div class="editor-work"><aside class="explorer"><div class="kicker">Текущий файл</div><div class="project-file">${icon("file")} ${fileName}</div><hr class="aside-break"><div class="kicker">Структура сценария</div>${outline}</aside>
    <div class="editor-main"><div class="filetab">${icon("code")} ${fileName}<span class="grow"></span>${sourceEdit()}</div><div class="code">${codeLines()}</div>
    <div class="editor-log"><div class="log-head">${icon("terminal")} Журнал выполнения</div><div class="log-list">${lines}</div></div></div></div>
    <div class="foot-status">${status()}<span class="grow"></span><span>Строка ${selected+1}</span><span>UTF-8</span><span>CMS</span></div></section>`;
}
function remote() {
  const point = state === "recording" && lastPoint ? '<span class="click-marker" style="left:'+lastPoint.x+'px;top:'+lastPoint.y+'px" aria-hidden="true"><small>'+lastPoint.x+' × '+lastPoint.y+'</small></span>' : "";
  return `<section class="note-window"><div class="note-title">${icon("note")} Проверка.txt — Блокнот ${chromeButtons}</div><div class="note-menu"><span>Файл</span><span>Правка</span><span>Вид</span></div>
    <div class="paper" ${state === "recording" ? 'tabindex="0" role="button" aria-label="Записать щелчок в Блокноте" data-cmd="capture"' : ""}><strong>Проверка ввода</strong><br>Окно для тестового сценария.<br><br><span class="outtext">${esc(paperText)}</span><span class="caret"></span>${point}</div>
    <div class="note-foot">Обычный текст &emsp; · &emsp; UTF-8</div></section>
    <section class="pult"><div class="pult-title">${mark} CmsDesk · Пульт<span class="grow"></span><span title="Поверх целевого окна">${icon("pin")}</span></div>
    <div class="pult-body"><div class="kicker">Текущий сценарий</div><h2>${fileName}</h2><div class="chip-line">${icon("window")} Целевое окно · Блокнот</div>
    <div class="clock-line"><time data-clock>${roundTime(totalMs())}</time>${status()}</div>
    <div class="run-controls">${transport(true)}</div>${state === "recording" ? '<div class="rec-count">Щёлкните по листу · Записано: '+recording.filter(s => s.startsWith("LCLICK")).length+"</div>" : ""}</div>
    <button class="toggle-link" data-cmd="drawer" aria-expanded="${drawer}">${icon("code")} Исходный код ${icon(drawer?"up":"down")}</button>
    ${drawer ? '<div class="mini-code code">'+codeLines()+'</div><div class="mini-edit">'+sourceEdit()+'</div>' : ""}</section>
    <div class="remote-foot"><kbd>Ctrl + Alt + F8</kbd> Остановить сценарий</div>`;
}
function detail(a) {
  if (!a) return "Выберите строку с командой.";
  if (a.op === "LCLICK") return "Один щелчок левой кнопкой в точке " + a.param + " окна Блокнота.";
  if (a.op === "WAITMS") return "Подождать " + a.value + " мс перед следующим действием.";
  if (a.op === "KEYSTRING") return "Ввести в Блокнот текст «" + a.value + "».";
  if (a.op === "KEYPRESS") return "Нажать и отпустить клавишу Enter.";
  return "Добавить в журнал сообщение «" + a.value + "».";
}
function steps() {
  const rows = actions.map((a,i) => `<button class="action-row ${a.row===selected?"selected":""}" data-row="${a.row}"><span class="step-no">${String(i+1).padStart(2,"0")}</span><span class="step-icon">${icon(a.glyph)}</span><b>${a.label}</b><span class="param">${esc(a.param)}</span></button>`).join("");
  return `<section class="steps-win">${chrome("Просмотр по шагам")}<div class="sheet-heading"><div><div class="kicker">Сценарий</div><h2>Ввод в Блокнот</h2></div><span class="grow"></span>${transport()}</div>
    <div class="sheet-area"><div class="sequence"><div class="panel-title"><h3>Порядок действий</h3><small>${String(actions.length).padStart(2,"0")} всего</small></div>${rows}</div>
    <div class="inspector"><div class="ins-top"><h3>Исходный код</h3>${sourceEdit()}</div><div class="code">${codeLines()}</div><div class="detail"><div class="kicker">Строка ${selected+1}</div><p>${esc(detail(actions.find(a => a.row===selected)))}</p></div></div></div>
    <div class="foot-status">${status()}<span>${esc(journal.at(-1)[1])}</span><span class="grow"></span>${icon("window")} Блокнот</div></section>`;
}
function fit() {
  const ratio = frame.clientWidth / 1120;
  frame.style.height = (584 * ratio) + "px";
  scene.style.transform = "scale(" + ratio + ")";
}
function render() {
  // Preserve the code and list positions when the user selects another row.
  const positions = [".sequence",".explorer",".code"].map(key => [key, scene.querySelector(key)?.scrollTop || 0]);
  const focused = document.activeElement;
  const sameMode = scene.classList.contains(mode);
  const focusKey = sameMode && scene.contains(focused) && focused.dataset.cmd && focused.dataset.cmd !== "capture" ? focused.dataset.cmd : null;
  scene.className = mode + " " + state;
  scene.innerHTML = mode === "editor" ? editor() : mode === "remote" ? remote() : steps();
  if (state === "recording" && mode !== "remote") {
    scene.insertAdjacentHTML("beforeend", `<div class="rec-layer"><div class="rec-card"><div class="kicker">Запись в макете</div><h3>Блокнот</h3><button data-cmd="capture" class="rec-paper">Щёлкните в этой области</button><div class="rec-bottom"><span>Щелчков: ${recording.filter(s => s.startsWith("LCLICK")).length}</span>${btn("stop","Остановить","stop","primary")}</div></div></div>`);
  }
  for (const [key,pos] of positions) { const el=scene.querySelector(key); if (el && sameMode) el.scrollTop=pos; }
  const list = scene.querySelector(".log-list");
  if (list) list.scrollTop = list.scrollHeight;
  if (focusKey) scene.querySelector('[data-cmd="'+focusKey+'"]:not(:disabled)')?.focus({preventScroll:true});
}
function navigate() {
  const key = location.hash.slice(1);
  mode = Object.hasOwn(concepts,key) ? key : "editor";
  const [name,description,hint] = concepts[mode];
  document.getElementById("concept-title").textContent = name;
  document.getElementById("concept-about").textContent = description;
  document.getElementById("hint").textContent = hint;
  document.getElementById("folio").textContent = "0" + (Object.keys(concepts).indexOf(mode)+1) + " / 03";
  document.querySelectorAll("nav a").forEach(a => a.dataset.view === mode ? a.setAttribute("aria-current","page") : a.removeAttribute("aria-current"));
  render(); fit();
}
function check() {
  if (errors.length) {
    selected = errors[0];
    const msg = "Строка " + (selected+1) + " выходит за рамки команд макета";
    log(msg); render(); notify(msg); return false;
  }
  if (!actions.length) { notify("В сценарии нет действий."); return false; }
  return true;
}
function notify(message) {
  scene.querySelector(".notice")?.remove();
  const box = document.createElement("div");
  box.className="notice"; box.role="status"; box.textContent=message;
  scene.append(box); setTimeout(() => box.remove(), 3200);
}
function tick() {
  if (state !== "running") return;
  if (cursor >= actions.length) { finish("Сценарий завершён"); return; }
  const a = actions[cursor++];
  selected = a.row;
  if (a.op === "KEYSTRING") paperText += a.value;
  if (a.op === "KEYPRESS") paperText += "\n";
  log(a.op === "PRINT" ? a.value : a.label + " · " + a.param);
  render();
  scheduleTick(a.op === "WAITMS" ? Number(a.value) : 420);
}
function scheduleTick(delay) {
  dueAt = Date.now() + delay;
  timerId = setTimeout(tick, delay);
}
function finish(message) {
  clearTimeout(timerId);
  elapsed = totalMs();
  if (state === "recording" && recording.length) {
    source += "\n\n// Записано в макете\n" + recording.join("\n");
    readSource(); selected = actions.at(-1).row;
  }
  recording = []; state = "ready";
  log(message); render();
}
function togglePlay() {
  if (state === "recording") return;
  if (state === "running") {
    clearTimeout(timerId); remaining = Math.max(0, dueAt - Date.now());
    elapsed = totalMs(); state = "paused"; log("Пауза"); render(); return;
  }
  if (idle()) {
    if (!check()) return;
    elapsed = 0; cursor = 0; paperText = ""; log("Запуск сценария");
    state = "running"; since = Date.now(); tick();
  } else {
    state = "running"; since = Date.now(); render(); scheduleTick(remaining);
  }
}
function editSource() {
  if (!idle()) return;
  const dlg = document.createElement("dialog");
  dlg.className="edit-dialog";
  dlg.innerHTML = `<form><h2>${fileName}</h2><label for="cms-source">Исходный код</label><textarea id="cms-source" spellcheck="false"></textarea><div class="dlg-actions"><button type="button" data-cancel>Отмена</button><button type="submit">Применить</button></div></form>`;
  document.body.append(dlg);
  const field = dlg.querySelector("textarea"); field.value = source;
  dlg.querySelector("[data-cancel]").onclick = () => dlg.close();
  dlg.querySelector("form").onsubmit = e => { e.preventDefault(); source=field.value.replace(/\r\n?/g,"\n"); readSource(); selected=Math.min(selected,source.split("\n").length-1); log("Текст сценария изменён"); dlg.close(); render(); };
  dlg.onclose = () => dlg.remove();
  dlg.showModal(); field.focus();
}
scene.addEventListener("click", e => {
  const b=e.target.closest("[data-cmd],[data-row]");
  if (!b || b.disabled) return;
  if (b.hasAttribute("data-row")) {
    selected=Number(b.dataset.row); const parent=b.parentElement.className.split(" ")[0]; render();
    scene.querySelector("." + parent + ' [data-row="' + selected + '"]')?.focus({preventScroll:true}); return;
  }
  switch (b.dataset.cmd) {
    case "play": togglePlay(); break;
    case "stop": if (!idle()) finish(state === "recording" ? "Запись остановлена" : "Выполнение остановлено"); break;
    case "record":
      if (!idle()) break;
      recording=[]; lastClick=0; lastPoint=null; elapsed=0; since=Date.now(); state="recording"; render(); break;
    case "capture": {
      if (state !== "recording") break;
      const now=Date.now(), bounds=b.getBoundingClientRect(), scale=frame.clientWidth/1120;
      const x=e.detail ? Math.max(0,Math.round((e.clientX-bounds.left)/scale)) : 10;
      const y=e.detail ? Math.max(0,Math.round((e.clientY-bounds.top)/scale)) : 10;
      if (lastClick) recording.push("WAITMS("+Math.min(now-lastClick,9999999)+")");
      recording.push("LCLICK("+x+", "+y+")"); lastClick=now; lastPoint={x,y}; render(); break;
    }
    case "check": if(check()){ log("Команды примера распознаны"); render(); notify("Команды примера распознаны"); } break;
    case "drawer": drawer=!drawer; render(); break;
    case "edit": editSource(); break;
  }
});
window.addEventListener("keydown", e => {
  if (document.querySelector("dialog[open]") || e.repeat) return;
  if ((e.key === "F5" && e.shiftKey) || (e.key === "F8" && e.ctrlKey && e.altKey)) {
    e.preventDefault(); if (!idle()) finish(state === "recording" ? "Запись остановлена" : "Выполнение остановлено");
  } else if (e.key === "F5") { e.preventDefault(); if(idle()) togglePlay(); }
  else if (e.target.matches('.paper[data-cmd="capture"]') && ["Enter"," "].includes(e.key)) { e.preventDefault(); e.target.click(); }
});
setInterval(() => {
  const clock=scene.querySelector("[data-clock]");
  if(clock && !idle()) clock.textContent=roundTime(totalMs());
}, 200);
readSource(); navigate();
window.addEventListener("hashchange",navigate);
new ResizeObserver(fit).observe(frame.parentElement);
