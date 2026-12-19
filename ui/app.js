// Phone Audio window. All the real work happens in Rust; this only draws the state and sends clicks.
(() => {
const T = window.__TAURI__;
const inv = (c, a) => T.core.invoke(c, a || {});
const $ = id => document.getElementById(id);
const esc = s => String(s == null ? "" : s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));

const L = {
  en: {
    sOn: "Connected", sOff: "Not connected",
    popup: "Show incoming calls on this PC", popupS: "Caller's name, app and voice/video, with Accept and Decline. Needs the Phone Audio Link app on the phone.",
    callMic: "Call microphone", callsOff: "Off", unknownIn: "your default microphone", audioBtn: "Audio devices",
    audioTitle: "Audio devices", outHead: "Phone sound plays on", micHead: "Phone calls", winDefault: "Windows default",
    calls: "Use this PC for phone calls", callsS: "Hear calls on the output above and talk with the mic below. On the phone, turn on \"Calls\" for this PC in its Bluetooth settings.",
    inCall: "In a call — the phone's voice plays on your output and your PC mic goes to the phone",
    phones: "PHONES", none: "No paired phones yet. Click + to add one.",
    on: "Playing on this PC", busy: "Connecting…", ready: "Ready — connect from here or the phone", off: "Off",
    connect: "Connect", disconnect: "Disconnect", connecting: "Connecting…",
    single: "One phone at a time", singleS: "Connecting a phone disconnects the other one",
    startup: "Start with Windows", startupS: "Waits quietly next to the clock",
    output: "Sound plays through", outputS: "Windows default output. Change it in Sound settings.", unknownOut: "your default output",
    soundBtn: "Sound settings",
    opts: "Options",
    listen: "Phone can connect by itself", listenS: "Tap this PC in the phone's Bluetooth menu to send audio",
    auto: "Connect when the app starts", autoS: "Connects this phone as soon as Phone Audio opens",
    howTitle: "How it works",
    how: "While connected, everything the phone plays (music, Instagram, videos, games) comes out of your PC's headset. Volume and play/pause work from the phone as usual.",
    howIphone: "On iPhone you can also pick this PC from the audio output button in Control Center or in the music app.",
    errTimeout: "The phone didn't answer. Make sure its Bluetooth is on and it's near the PC, then try again.",
    errDenied: "Windows blocked the connection. Make sure Bluetooth is on in Windows settings.",
    errDropped: "The phone connected for a moment and then let go. Unlock the phone, keep it near the PC and try again.",
    errUnknown: "Couldn't connect. Try again, or turn the phone's Bluetooth off and on.",
    emptyT: "No phones yet", emptyS: "Pair a phone with this PC over Bluetooth once. It will appear here by itself.",
    addTitle: "Add a phone",
    add1: "On the phone, open <b>Bluetooth</b> settings and keep that screen open.",
    add2: "Click <b>Open Bluetooth settings</b> below, then <b>Add device → Bluetooth</b> and pick the phone.",
    add3: "Confirm the code on both screens. The phone shows up in Phone Audio by itself.",
    add4: "Works with Android phones and iPhone. Nothing needs to be installed on the phone.",
    openBt: "Open Bluetooth settings", close: "Close", lang: "فا"
  },
  fa: {
    sOn: "وصله", sOff: "وصل نیست",
    popup: "نشون دادن تماس‌های ورودی روی کامپیوتر", popupS: "اسم تماس‌گیرنده، برنامه و صوتی/تصویری بودن، با دکمهٔ قبول و رد. برنامهٔ Phone Audio Link باید روی گوشی نصب باشه.",
    callMic: "میکروفون تماس", callsOff: "خاموش", unknownIn: "میکروفون پیش‌فرض ویندوز", audioBtn: "دستگاه‌های صدا",
    audioTitle: "دستگاه‌های صدا", outHead: "صدای گوشی پخش بشه از", micHead: "تماس تلفنی", winDefault: "پیش‌فرض ویندوز",
    calls: "تماس‌های گوشی روی کامپیوتر", callsS: "صدای تماس از خروجی بالا پخش می‌شه و با میکروفون پایین حرف می‌زنی. روی گوشی، توی تنظیمات بلوتوث این کامپیوتر، گزینهٔ «Calls» رو روشن کن.",
    inCall: "در حال تماس: صدای طرف مقابل از خروجیت پخش می‌شه و میکروفون کامپیوتر به گوشی می‌ره",
    phones: "گوشی‌ها", none: "هنوز هیچ گوشی جفت نشده. برای اضافه کردن روی + بزن.",
    on: "در حال پخش روی کامپیوتر", busy: "در حال وصل شدن…", ready: "آماده — از اینجا یا از خود گوشی وصل کن", off: "خاموش",
    connect: "وصل کن", disconnect: "قطع کن", connecting: "در حال وصل شدن…",
    single: "فقط یه گوشی همزمان", singleS: "وصل کردن یه گوشی، گوشی قبلی رو قطع می‌کنه",
    startup: "اجرا با روشن شدن ویندوز", startupS: "بی‌صدا کنار ساعت منتظر می‌مونه",
    output: "صدا پخش می‌شه از", outputS: "خروجی پیش‌فرض ویندوز. از Sound settings عوضش کن.", unknownOut: "خروجی پیش‌فرض ویندوز",
    soundBtn: "تنظیمات صدا",
    opts: "تنظیمات",
    listen: "گوشی خودش بتونه وصل شه", listenS: "از منوی بلوتوث گوشی روی اسم کامپیوتر بزن تا صدا بیاد",
    auto: "با باز شدن برنامه وصل شو", autoS: "به محض باز شدن Phone Audio این گوشی وصل می‌شه",
    howTitle: "چطوری کار می‌کنه",
    how: "تا وقتی وصله، هر چی گوشی پخش کنه (آهنگ، اینستا، ویدیو، بازی) از هدست کامپیوتر شنیده می‌شه. صدا و پخش/توقف مثل همیشه از خود گوشی کنترل می‌شه.",
    howIphone: "روی آیفون می‌تونی از دکمهٔ خروجی صدا توی Control Center یا برنامهٔ آهنگ هم این کامپیوتر رو انتخاب کنی.",
    errTimeout: "گوشی جواب نداد. مطمئن شو بلوتوثش روشنه و نزدیک کامپیوتره، بعد دوباره امتحان کن.",
    errDenied: "ویندوز اجازهٔ اتصال نداد. مطمئن شو بلوتوث توی تنظیمات ویندوز روشنه.",
    errDropped: "گوشی یه لحظه وصل شد و بعد ول کرد. قفل گوشی رو باز کن، نزدیک کامپیوتر نگهش دار و دوباره امتحان کن.",
    errUnknown: "وصل نشد. دوباره امتحان کن، یا بلوتوث گوشی رو یه بار خاموش و روشن کن.",
    emptyT: "هنوز گوشی‌ای نیست", emptyS: "یه بار گوشی رو با بلوتوث به این کامپیوتر جفت کن. خودش اینجا میاد.",
    addTitle: "اضافه کردن گوشی",
    add1: "روی گوشی، تنظیمات <b>Bluetooth</b> رو باز کن و همون صفحه بمونه.",
    add2: "پایین روی <b>باز کردن تنظیمات بلوتوث</b> بزن، بعد <b>Add device ← Bluetooth</b> و گوشی رو انتخاب کن.",
    add3: "کد رو روی هر دو صفحه تأیید کن. گوشی خودش توی Phone Audio نشون داده می‌شه.",
    add4: "با گوشی‌های اندروید و آیفون کار می‌کنه. روی گوشی هیچی لازم نیست نصب بشه.",
    openBt: "باز کردن تنظیمات بلوتوث", close: "بستن", lang: "EN"
  }
};
let S = null, sel = null;
const t = k => (L[S && S.lang] || L.en)[k] || L.en[k] || k;

const icPhone = (fold, c) => fold
  ? `<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="${c}" stroke-width="1.7"><rect x="3" y="3.5" width="18" height="17" rx="2.5"/><path d="M12 3.5v17"/></svg>`
  : `<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="${c}" stroke-width="1.7"><rect x="6.5" y="2.5" width="11" height="19" rx="2.5"/><path d="M10.5 18.5h3"/></svg>`;
const isFold = n => /fold/i.test(n);
const tg = (on, title, sub, attr) => `<button class="tg ${on ? "on" : ""}" ${attr}><div>${title}<small>${sub}</small></div><div class="sw"></div></button>`;

function side() {
  let h = `<div class="sideHead"><h3>${t("phones")}</h3><button class="plus" data-act="add" title="${esc(t("addTitle"))}"><svg width="13" height="13" viewBox="0 0 13 13"><path d="M6.5 1v11M1 6.5h11" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg></button></div>`;
  if (!S.phones.length) h += `<div class="none">${t("none")}</div>`;
  for (const p of S.phones) {
    const col = p.state === "on" ? "#3DD68C" : "#AFC2FF";
    h += `<button class="ph ${p.id === sel ? "sel" : ""}" data-sel="${esc(p.id)}"><div class="ic">${icPhone(isFold(p.name), col)}</div><div class="tx"><div class="nm">${esc(p.name)}</div><div class="st ${p.state === "on" ? "on" : ""}"><span class="dot ${p.state}"></span>${t(p.state === "on" ? "sOn" : p.state === "busy" ? "busy" : "sOff")}</div></div></button>`;
  }
  h += `<div class="glob">${tg(S.single !== false, t("single"), t("singleS"), 'data-g="single"')}${tg(S.startup !== false, t("startup"), t("startupS"), 'data-g="startup"')}<div class="ver">Phone Audio ${esc(S.version)}</div></div>`;
  $("side").innerHTML = h;
}

function main() {
  const p = S.phones.find(x => x.id === sel);
  if (!p) {
    $("main").innerHTML = `<div class="empty"><div><b>${t("emptyT")}</b>${t("emptyS")}<div style="margin-top:16px"><button class="btn pri" data-act="add">${t("addTitle")}</button></div></div></div>`;
    return;
  }
  const on = p.state === "on", busy = p.state === "busy";
  const btn = on ? `<button class="btn red go" data-act="disc">${t("disconnect")}</button>`
    : `<button class="btn pri go" data-act="conn" ${busy ? "disabled" : ""}>${busy ? t("connecting") : t("connect")}</button>`;
  const err = p.err ? `<div class="err">${esc(L.en[p.err] ? t(p.err) : p.err)}</div>` : "";
  const iphone = /iphone|ipad/i.test(p.name) ? `<p style="margin-top:8px">${t("howIphone")}</p>` : "";
  $("main").innerHTML = `
    <div class="head"><div class="big ${on ? "on" : ""}">${icPhone(isFold(p.name), on ? "#3DD68C" : "#AFC2FF")}</div>
      <div class="t"><div class="name">${esc(p.name)}</div><div class="pill ${on ? "on" : ""}"><span class="dot ${p.state}"></span>${t(p.state)}</div></div>${btn}</div>
    ${err}
    ${p.call ? `<div class="callbar">${t("inCall")}</div>` : ""}
    <div class="info out"><div class="tx">${t("output")}: <b>${esc(S.outName || t("unknownOut"))}</b><br>${t("callMic")}: <b>${S.calls === false ? t("callsOff") : esc(S.micName || t("unknownIn"))}</b></div><button class="btn sec" data-act="audio">${t("audioBtn")}</button></div>
    <div class="grid">
      <div class="sec"><h4>${t("opts")}</h4>${tg(p.listen, t("listen"), t("listenS"), 'data-p="listen"')}${tg(p.autoStart, t("auto"), t("autoS"), 'data-p="autoStart"')}</div>
      <div class="sec"><h4>${t("howTitle")}</h4><p>${t("how")}</p>${iphone}</div>
    </div>`;
}

function render() {
  if (!S) return;
  document.documentElement.lang = S.lang === "fa" ? "fa" : "en";
  document.documentElement.dir = S.lang === "fa" ? "rtl" : "ltr";
  $("langBtn").textContent = t("lang");
  if (!S.phones.some(x => x.id === sel)) { const on = S.phones.find(x => x.state === "on"); sel = on ? on.id : (S.phones[0] ? S.phones[0].id : null); }
  side(); main();
  if (modal === "add") addModal(); else if (modal === "audio") audioModal();
}

let modal = "";
function closeModal() { modal = ""; $("modal").classList.remove("show"); }
const opt = (on, title, sub, attr) => `<button class="opt ${on ? "on" : ""}" ${attr}><i></i><span>${esc(title)}${sub ? `<small>${esc(sub)}</small>` : ""}</span></button>`;
function audioModal() {
  modal = "audio";
  let h = `<h5>${t("audioTitle")}</h5><div class="mh">${t("outHead")}</div>`;
  h += opt(!S.outSel, t("winDefault"), S.defOutName, 'data-out=""');
  for (const o of S.outputs) h += opt(S.outSel === o.id, o.name, "", `data-out="${esc(o.id)}"`);
  h += `<div class="mh">${t("micHead")}</div>`;
  h += tg(S.callPopup !== false, t("popup"), t("popupS"), 'data-g="callPopup"');
  h += tg(S.calls !== false, t("calls"), t("callsS"), 'data-g="calls"');
  if (S.calls !== false) {
    h += opt(!S.micSel, t("winDefault"), S.defInName, 'data-mic=""');
    for (const o of S.inputs) h += opt(S.micSel === o.id, o.name, "", `data-mic="${esc(o.id)}"`);
  }
  h += `<div class="row" style="margin-top:16px"><button class="btn sec" data-act="mclose">${t("close")}</button></div>`;
  $("mBox").innerHTML = h;
  $("modal").classList.add("show");
}

function addModal() {
  modal = "add";
  $("mBox").innerHTML = `<h5>${t("addTitle")}</h5><ul class="steps">
    <li><span class="n">1</span>${t("add1")}</li><li><span class="n">2</span>${t("add2")}</li><li><span class="n">3</span>${t("add3")}</li></ul>
    <div class="info">${t("add4")}</div>
    <div class="row"><button class="btn sec" data-act="mclose">${t("close")}</button><button class="btn pri" data-act="bt">${t("openBt")}</button></div>`;
  $("modal").classList.add("show");
}

document.addEventListener("click", e => {
  const g = e.target.closest("[data-g]"), pp = e.target.closest("[data-p]"), s = e.target.closest("[data-sel]"), a = e.target.closest("[data-act]");
  const ou = e.target.closest("[data-out]"), mi = e.target.closest("[data-mic]");
  if (ou) { S.outSel = ou.dataset.out; render(); inv("set_audio", { key: "output", id: S.outSel }); return; }
  if (mi) { S.micSel = mi.dataset.mic; render(); inv("set_audio", { key: "mic", id: S.micSel }); return; }
  if (g) { const k = g.dataset.g; S[k] = !(S[k] !== false); render(); inv("set_global", { key: k, val: S[k] }); return; }
  if (pp) { const p = S.phones.find(x => x.id === sel); if (!p) return; const k = pp.dataset.p; p[k] = !p[k]; render(); inv("set_phone", { id: sel, key: k, val: p[k] }); return; }
  if (s) { sel = s.dataset.sel; render(); return; }
  if (!a) { if (e.target === $("modal")) closeModal(); return; }
  const act = a.dataset.act;
  if (act === "conn") { const p = S.phones.find(x => x.id === sel); if (p) { p.state = "busy"; p.err = ""; render(); } inv("connect_phone", { id: sel }); }
  else if (act === "disc") inv("disconnect_phone", { id: sel });
  else if (act === "add") addModal();
  else if (act === "mclose") closeModal();
  else if (act === "audio") audioModal();
  else if (act === "bt") inv("open_settings", { what: "bluetooth" });
  else if (act === "sound") inv("open_settings", { what: "sound" });
});
$("langBtn").onclick = () => { S.lang = S.lang === "fa" ? "en" : "fa"; render(); inv("set_lang", { lang: S.lang }); };
$("helpBtn").onclick = () => addModal();
$("minBtn").onclick = () => inv("win_action", { what: "min" });
$("closeBtn").onclick = () => inv("win_action", { what: "close" });
document.addEventListener("mousedown", e => {
  if (e.button === 0 && e.target.closest(".titlebar") && !e.target.closest("button")) { e.preventDefault(); inv("win_action", { what: "drag" }); }
});
document.addEventListener("keydown", e => { if (e.key === "Escape") closeModal(); });
document.addEventListener("contextmenu", e => e.preventDefault());

T.event.listen("state", e => { S = e.payload; render(); });
inv("get_state").then(s => { S = s; render(); });
})();
