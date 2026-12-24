// The sample's pages and the leaf that turns. Clicks only: no scrolling, no dragging.
const $ = (q) => document.querySelector(q);
const TURN_MS = 620;
const ICONS = ["house", "keyboard", "mouse", "mic", "clipboard", "key-round", "camera", "palette", "circle-help"];
const DRAW = {
  house: '<path d="M4 11l8-7 8 7v9h-5v-6h-6v6H4z"/>', keyboard: '<rect x="2.5" y="6" width="19" height="12" rx="2"/><path d="M6.5 10h.01M10.2 10h.01M13.8 10h.01M17.5 10h.01M8 14h8"/>',
  mouse: '<rect x="6" y="2.5" width="12" height="19" rx="6"/><path d="M12 6.5v4"/>', mic: '<rect x="9" y="2.5" width="6" height="11" rx="3"/><path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21"/>',
  clipboard: '<rect x="5" y="4.5" width="14" height="17" rx="2"/><path d="M9 3h6v3H9z"/>', "key-round": '<circle cx="8" cy="15.5" r="4.5"/><path d="M11.5 12.5L20 4m-3.5 3.500l3 3"/>',
  camera: '<path d="M4 7.500h3.500L9.5 5h5l2 2.500H20v11.500H4z"/><circle cx="12" cy="13" r="3.4"/>', palette: '<circle cx="12" cy="12" r="9"/><path d="M12 3v18M12 7.500h7.500M12 12h9M12 16.500h7.5"/>',
  "circle-help": '<circle cx="12" cy="12" r="9.2"/><path d="M9.3 9.300a2.8 2.8 0 1 1 3.9 2.700c-.9.4-1.2.9-1.2 1.800M12 17h.01"/>' };
const icon = (d) => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;
const note = (kind, [head, body]) => `<div class="note ${kind}"><b>${head}</b>${body}</div>`;
const steps = (list) => `<ol>${list.map((s) => `<li><span>${s}</span></li>`).join("")}</ol>`;

const warning = (t) => { const rtl = t.dir === "rtl", x = rtl ? 424 : 24, a = "start";
  return `<svg class="pic" viewBox="0 0 448 214" direction="${t.dir}" role="img" aria-label="${t.dlg.join(". ")}"><rect width="448" height="214" rx="4" fill="#0b61a4"/>
    <text x="${x}" y="46" text-anchor="${a}" fill="#fff" font-size="24">${t.dlg[0]}</text>
    <rect x="${rtl ? 60 : 24}" y="66" width="364" height="8" fill="#5c97c6"/><rect x="${rtl ? 168 : 24}" y="84" width="256" height="8" fill="#5c97c6"/>
    <text x="${x}" y="126" text-anchor="${a}" fill="#fff" font-size="18" text-decoration="underline">${t.dlg[1]}</text>
    <rect x="${rtl ? 24 : 214}" y="156" width="210" height="40" fill="#0b61a4" stroke="#fff" stroke-width="2"/><text x="${rtl ? 129 : 319}" y="182" text-anchor="middle" fill="#fff" font-size="17">${t.dlg[2]}</text>
    ${dot(rtl ? 402 - t.dlg[1].length * 8 : 46 + t.dlg[1].length * 9, 120, 1)}${dot(rtl ? 250 : 198, 176, 2)}</svg>`; };
const dot = (x, y, n) => `<circle cx="${x}" cy="${y}" r="15" fill="#ffd54a"/><text x="${x}" y="${y + 6.5}" text-anchor="middle" font-size="18" font-weight="600" fill="#1b1b1b" direction="ltr">${n}</text>`;
const press = (marks = true) => { const cap = (x, y, w, on, d = "") => `<g><rect x="${x}" y="${y + 3}" width="${w}" height="34" rx="6" fill="${on ? "#003e7e" : "#b4b9be"}"/><rect x="${x}" y="${y}" width="${w}" height="34" rx="6" fill="${on ? "#005fb8" : "#fff"}"/>${d}</g>`;
  let k = ""; for (let r = 0; r < 4; r++) for (let c = 0; c < 5; c++) k += cap(16 + c * 42 + r * 5, 24 + r * 42, 37, false);
  for (let r = 0; r < 4; r++) k += cap(262, 24 + r * 42, 44, r === 0, r === 0 ? '<g transform="translate(272 29)" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><path d="M12 7.300V10M19 10v5a7 7 0 0 1-14 0V9c0-3.5 2.6-6.5 6-7"/><circle cx="17" cy="4" r="2"/></g>' : "");
  return `<svg class="pic" viewBox="0 0 448 208" role="img" aria-hidden="true"><rect x="4" y="10" width="314" height="184" rx="12" fill="#e9ebeb"/>${k}${marks ? dot(318, 24, 1) : ""}
    <circle cx="386" cy="104" r="34" fill="none" stroke="#c9ced2" stroke-width="8"/><path d="M386 70a34 34 0 1 1-29.4 51" fill="none" stroke="#005fb8" stroke-width="8" stroke-linecap="round"/>
    <path d="M378 90l0 30 7-6.5 5 11 6-2.6-5-11 9.5-1z" fill="#1b1b1b" stroke="#fff" stroke-width="1.5"/>${marks ? dot(430, 72, 2) : ""}</svg>`; };

// Each page: [section, html from the texts]; two pages make a spread.
const PAGES = [
  [0, (t) => `<h1>${t.hello}</h1><p>${t.helloP}</p>${press(false)}${note("ok", t.helloN)}`],
  [0, (t) => `<h1>${t.toc}</h1><p>${t.tocP}</p><div class="toc">${t.tabs.map((n, i) => `<button data-sec="${i}"><span>${n}</span><i>${START[i] === null ? "…" : START[i] + 1}</i></button>`).join("")}</div>`],
  [0, (t) => `<h1>${t.ins}</h1><p>${t.insP}</p><div class="way"><h2>${t.store}</h2><p>${t.storeP}</p></div><div class="way"><h2>${t.full}</h2><p>${t.fullP}</p></div>`],
  [0, (t) => `<h1>${t.warn}</h1>${warning(t)}${steps(t.warnS)}${note("care", t.warnN)}`],
  [2, (t) => `<h1>${t.rc}</h1><p>${t.rcP}</p>${press()}${note("ok", t.rcOk)}`],
  [2, (t) => `${steps(t.rcS)}${note("care", t.rcCare)}${note("no-yet", t.rcNo)}`],
];
// Where each section starts; null is a section the sample leaves unwritten.
const START = [0, null, 4, null, null, null, null, null, null];
let lang = "en", at = 0, busy = false;
const page = (i) => `<div class="page">${PAGES[i][1](TEXT[lang])}</div><div class="no">${i + 1}</div>`;

function chrome() {
  const t = TEXT[lang], sec = PAGES[at][0];
  document.documentElement.lang = lang; document.documentElement.dir = t.dir;
  $("#tabs").innerHTML = t.tabs.map((n, i) => `<button class="cap tab ${i < sec ? "past" : "ahead"}" style="top:${14 + i * 68}px" data-sec="${i}" aria-label="${n}" title="${n}" aria-current="${i === sec}">${icon(DRAW[ICONS[i]])}</button>`).join("");
  $(".prev span").textContent = t.prev; $(".next span").textContent = t.next;
  $(".prev").disabled = at === 0; $(".next").disabled = at + 2 >= PAGES.length;
  $(".where").textContent = `${t.tabs[sec]}${t.dir === "rtl" ? "،" : ","} ${t.page} ${at + 1}–${at + 2}`;
  document.querySelectorAll(".langs .cap").forEach((b) => b.setAttribute("aria-pressed", b.dataset.lang === lang));
}
function lay(first, last) { $(".first").innerHTML = page(first); $(".last").innerHTML = page(last); }
async function go(to) {
  if (busy || to === at || to < 0 || to >= PAGES.length) return;
  busy = true; const from = at, on = to > from, rtl = TEXT[lang].dir === "rtl"; at = to; chrome();
  if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
    const leaf = document.createElement("div"); leaf.className = "leaf";
    leaf.innerHTML = `<div class="front">${page(on ? from + 1 : to + 1)}</div><div class="back">${page(on ? to : from)}</div>`;
    leaf.style[rtl ? "left" : "right"] = "10px"; leaf.style.transformOrigin = rtl ? "100% 50%" : "0% 50%";
    const far = `rotateY(${rtl ? 180 : -180}deg)`, flat = "rotateY(0deg)";
    lay(on ? from : to, on ? to + 1 : from + 1); $(".book").append(leaf);
    await leaf.animate({ transform: on ? [flat, far] : [far, flat] }, { duration: TURN_MS, easing: "cubic-bezier(.45,.05,.3,1)", fill: "forwards" }).finished;
    lay(to, to + 1); leaf.remove();
  } else lay(to, to + 1);
  busy = false;
}
document.addEventListener("click", (e) => {
  const b = e.target.closest("button"); if (!b) return;
  if (b.dataset.lang) { lang = b.dataset.lang; chrome(); lay(at, at + 1); }
  else if (b.dataset.sec) { if (START[+b.dataset.sec] === null) $(".where").textContent = TEXT[lang].sample; else go(START[+b.dataset.sec]); }
  else if (b.classList.contains("next")) go(at + 2);
  else if (b.classList.contains("prev")) go(at - 2);
});
document.addEventListener("keydown", (e) => { const f = TEXT[lang].dir === "rtl" ? -2 : 2; if (e.key === "ArrowRight") go(at + f); if (e.key === "ArrowLeft") go(at - f); });
function fit() { const s = Math.min(innerWidth / 1240, innerHeight / 800); $("#fit").style.transform = `scale(${s}) translate(-50%, -50%)`; }
addEventListener("resize", fit); fit(); chrome(); lay(0, 1);
