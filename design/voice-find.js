// Part 3 of the voice typing mock-up (design/voice-bar.html): P13.5's find row on the Models page and Compare, and
// Compare's ticks (spec 2026-12-10-voice-models-design.md §5). It loads last, extends PAGE, ACT, PRESET, CTL and SAY, and
// wraps cloudGo and place before boot() draws the scene. Reference only, never shipped.
'use strict';

// Lucide's search icon (ISC), as the panels' search line draws it (assets/icons/lucide/search.svg).
ICONS.search = '<path d="m21 21-4.34-4.34"/><circle cx="11" cy="11" r="8"/>';

// A typed text made safe to draw, the form a search compares (any case, Arabic-Indic digits as plain ones), and the
// header's line naming the list's language.
const esc = s => s.replace(/[&<>"]/g, c => ({'&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;'})[c]);
const norm = s => String(s).toLowerCase().replace(/[٠-٩]/g, d => String(d.charCodeAt(0) - 0x660));
const forList = () => t(l.forLang, {lang:l.langFor[listLang()]});

// The chips: All, This PC, then each service switched on, in the Cloud page's order.
const chipIds = () => ['all', 'pc'].concat(S.cloud ? SVC.filter(s => S.svc[s.id].st !== 'off').map(s => s.id) : []);
const chipName = id => id === 'all' ? l.chipAll : id === 'pc' ? l.chipPc : svcName(byId(id));
// A model fits the chip, and matches when its name, its maker or its service's name holds the typed text.
const fits = (r, c) => c === 'all' ? !r.cloud || cloudOn(r) : c === 'pc' ? !r.cloud : r.cloud === c && cloudOn(r);
function found(r) {
  const q = norm(S.find.text);
  return !q.trim() || [M[r.id][0], MAKER[r.id] || '', r.cloud ? svcName(byId(r.cloud)) : ''].some(s => norm(s).includes(q));
}
// The models `keep` takes, as [row, index]: this PC's in the language's order, then each service's in the Cloud page's
// order; `shown` narrows them to the chip and the text.
function ordered(keep) {
  const all = S.models.map((r, i) => [r, i]).filter(([r]) => keep(r));
  return all.filter(([r]) => !r.cloud).concat(SVC.flatMap(s => all.filter(([r]) => r.cloud === s.id)));
}
const shown = keep => ordered(r => keep(r) && fits(r, S.find.chip) && found(r));

// The find row: the panels' search line (PanelLine.qml as a search: its icon, and its hint beside the caret until a letter
// comes) over one row of the panels' filter chips (PanelChip.qml); fitChips pages the row when it overflows.
function findRow() {
  const ids = chipIds(), on = S.aim === 'find', crt = on ? '<i class="crt"></i>' : '';
  if (!ids.includes(S.find.chip)) S.find.chip = 'all';
  const val = S.find.text ? '<span class="lv"><bdi>' + esc(S.find.text) + crt + '</bdi></span>' : '<span class="lv lh' + A + '"' + D + '>' + crt + '<span>' + l.seek + '</span></span>';
  const line = '<div class="pline seek' + (on ? ' on' : '') + '" data-a="aim:find" role="searchbox" aria-label="' + l.seek + '" tabindex="0">' + ic('search') + val + '</div>';
  const pg = '<div class="cpg" hidden>' + btn('cpg:-1', 'chevron-left', '', 'sq', false, l.pageBack) + '<div class="pgn' + A + '"></div>' +
    btn('cpg:1', 'chevron-right', '', 'sq', false, l.pageOn) + '</div>';
  return '<div class="find">' + line + '<div class="frow">' + chips(l.sides, ids.map(id => ['fchip:' + id, chipName(id)]), ids.indexOf(S.find.chip), ' in') + pg + '</div></div>';
}
// Chips that do not fit one row page as the lists do, with ‹ and › and the page count, the chosen chip's page first.
// Each drawn chip counts its check's room, so picking one never moves another, and it runs as the scene is placed.
function fitChips() {
  const row = $('stage').querySelector('.frow');
  if (!row) return;
  const flt = row.querySelector('.flt'), pg = row.querySelector('.cpg'), all = [...flt.children];
  all.forEach(c => { c.hidden = false; });
  pg.hidden = true;
  const gap = parseFloat(getComputedStyle(flt).columnGap) || 0, tick = flt.querySelector('[aria-checked="true"] .i');
  const scale = $('stage').getBoundingClientRect().width / $('stage').offsetWidth || 1;
  const check = tick ? tick.getBoundingClientRect().width / scale + (parseFloat(getComputedStyle(tick.parentNode).columnGap) || 0) : 0;
  const wide = c => c.offsetWidth + (c.getAttribute('aria-checked') === 'true' ? 0 : check);
  if (all.reduce((w, c) => w + wide(c) + gap, -gap) <= flt.clientWidth) return;
  pg.hidden = false;
  const room = flt.clientWidth, pages = [[]];
  let used = -gap;
  all.forEach(c => {
    if (used + gap + wide(c) > room && pages[pages.length - 1].length) { pages.push([]); used = -gap; }
    pages[pages.length - 1].push(c); used += gap + wide(c);
  });
  const held = pages.findIndex(p => p.some(c => c.getAttribute('aria-checked') === 'true'));
  const at = S.find.cpg = Math.max(0, Math.min(pages.length - 1, S.find.cpg < 0 ? held : S.find.cpg));
  pages.forEach((p, n) => p.forEach(c => { c.hidden = n !== at; }));
  const [back, on] = pg.querySelectorAll('button');
  back.disabled = at <= 0; on.disabled = at >= pages.length - 1;
  pg.querySelector('.pgn').innerHTML = t(l.of, {a:at + 1, b:pages.length});
}
// While the line is aimed, the keyboard's letters, Space and Delete type into it, so a search can be tried by clicks.
function wireKeys() {
  const kb = S.aim === 'find' && $('stage').querySelector('.kb');
  if (!kb) return;
  const set = (k, act, name) => { k.dataset.a = act; k.setAttribute('role', 'button'); k.tabIndex = 0; k.setAttribute('aria-label', name); };
  kb.querySelectorAll('.key.char').forEach(k => set(k, 'type:' + encodeURIComponent(k.textContent), k.textContent));
  const space = kb.querySelector('.key.space'), del = kb.querySelector('.kb-main .key.danger:last-child');
  if (space) set(space, 'type:%20', space.textContent);
  if (del) set(del, 'erase', l.del);
}
const placeBase = place;
place = () => { fitChips(); wireKeys(); placeBase(); };

// No row: one line where the rows would be, naming the list's language (Quick-fill's "No entry matches."); a chip with no
// model and no text says so too.
function holeLine() {
  const v = {lang:l.langFor[listLang()], text:'<bdi>' + esc(S.find.text) + '</bdi>'};
  return '<div class="nm' + A + '"' + D + '><span>' + t(S.find.text.trim() ? l.noMatch : l.noneHere, v) + '</span></div>';
}
const hole = () => list([]).replace('<div class="pl">', '<div class="pl hole">' + holeLine());

// The Models page: the find row, then under This PC today's local lines (best model, slow PC, models folder); under All a
// band in a row's place while no service is on. Delete file, Download and Use stay put and dim when they cannot act.
function findModels() {
  const find = findRow(), pc = S.find.chip === 'pc', rows = shown(() => true).map(([r, i]) => r.cloud ? cloudModelRow(r, i) : localRow(r, i));
  if (S.find.chip === 'all' && !svcOn() && !S.find.text) rows.push(cloudBand());
  const r = ticked(), lk = r && !r.cloud ? localLook(r) : '', def = S.models.find(m => m.def);
  const best = note('check', t(l.best, {lang:l.langFor[listLang()]}) + ' <b>' + M[def.id][0] + '</b>');
  return {icon:'audio-lines', title:l.models, sub:forList(), top:find + (pc ? best + (S.weak ? slowBand() : '') : ''),
    body:rows.length ? list(rows) : hole(), room:pc ? folderLine() : '',
    foot:btn('del', 'trash-2', l.delFile, 'danger', !['ready', 'other'].includes(lk)) + btn('dl', 'download', l.download, '', lk !== 'none') + gap +
      btn('use', 'check', l.use, 'enter', !r || (r.cloud ? cloudLook(r) !== 'ready' : lk !== 'ready'))};
}

// Compare's picks (VoiceRead.qml: a list row's tick box on a filter chip's target): this PC's downloaded models, then the
// cloud models ready to send to. Every local one starts ticked each time Compare opens; cloud ones start unticked.
const pickable = r => r.cloud ? cloudShown(r) && ['use', 'ready'].includes(cloudLook(r)) : ['use', 'ready'].includes(localLook(r));
const baseTicks = () => S.models.filter(r => !r.cloud && pickable(r)).map(r => r.id);
const pick = r => { const on = S.ctick.includes(r.id);
  return '<button class="pick' + (on ? ' sel' : '') + '" data-a="ctick:' + r.id + '" role="checkbox" aria-checked="' + on + '"><span class="ck">' + (on ? ic('check') : '') + '</span>' +
    '<span class="pnm">' + M[r.id][0] + '</span>' + (r.cloud ? mark(svcName(byId(r.cloud)), 'cloud') : '') + '</button>'; };
// Step 1: the find row, the set text in the list's language, the ticked count, the picks five a page; Start needs a tick.
function findCompare() {
  const find = findRow(), all = ordered(pickable), n = all.filter(([r]) => S.ctick.includes(r.id)).length, ll = L[listLang()];
  const [page, pages] = paged(shown(pickable).map(([r]) => r));
  const big = '<div class="big' + (ll.ar ? ' ar" dir="rtl" lang="ar"' : '"') + '>' + ll.read + '</div>';
  const picks = page.length ? page.map(pick).join('') : holeLine();
  return {icon:'scale', title:l.compare, sub:forList(), top:find,
    body:'<div class="pb"><div class="read cmp' + A + '"><p class="m"' + D + '>' + l.intro + '</p>' + big + '<p class="m"' + D + '>' + t(l.ticks, {a:n, b:all.length}) + ' · ' +
      l.homeDevice + '</p><div class="picks"' + D + '>' + picks + '</div></div>' + pager(pages) + '</div>',
    foot:gap + btn('start', 'mic', l.start, 'enter', !n)};
}
// Step 2: only the ticked models write the recording, in turn, each cloud one with its service; the sample's third writes now.
const NOW = 2;
function findComparing() {
  const run = ordered(r => pickable(r) && S.ctick.includes(r.id)).map(([r]) => r), cur = Math.max(0, Math.min(NOW, run.length - 1));
  const wait = id => (RESULT[S.lang].rows.find(x => x[0] === id) || [0, 0, 1.5])[2];
  const state = (r, i) => i < cur ? mark(t(l.doneIn, {t:secs(wait(r.id))}), 'check') : i > cur ? mark(l.waiting, '', 'out') :
    '<div class="chk' + A + '"><span' + D + '>' + l.writing + '</span><div class="prog run"><i></i></div></div>';
  const rows = run.map((r, i) => row(['1fr', 'auto'], cell(M[r.id][0]) + '<div class="marks">' + (r.cloud ? mark(svcName(byId(r.cloud)), 'cloud') : '') + state(r, i) + '</div>', '', 'flat'));
  const now = run[cur] ? ' · <b>' + M[run[cur].id][0] + '</b>' : '';
  return {icon:'scale', title:l.compare, sub:forList(), top:note('scale', t(l.step, {a:cur + 1, b:run.length}) + now), body:list(rows), foot:gap + btn('ccancel', 'x', l.cancel)};
}

// P13.5's states: the chip, a typed text (the line then aimed), six services on, the list's language held while typing
// in a Latin layout, or Compare with no tick. Each starts from part 2's sample, with OpenRouter's key in and tested.
const FIND = {fAll:{page:'models', chip:'all'}, fPc:{page:'models', chip:'pc'}, fSvc:{page:'models', chip:'openrouter'},
  fCoh:{page:'models', chip:'all', text:'coh'}, fNone:{page:'models', chip:'all', text:'granite'}, fSix:{page:'models', chip:'all', six:true},
  fHeld:{page:'models', chip:'all', text:'coh', held:'ar'}, fCmp:{page:'compare', chip:'all'}, fCmp0:{page:'compare', chip:'all', none:true}};
// The Latin layout a held Arabic list is typed from.
const LATIN = 'en';
const pageOf = p => FIND[p] ? FIND[p].page : p === 'slow' ? 'models' : p;
const modelsShown = () => pageOf(S.panel) === 'models';
const SVC0 = JSON.stringify(S.svc), TYPED0 = JSON.stringify(S.typed);
function sample(six) {
  S.cloud = true; S.weak = false; S.svc = JSON.parse(SVC0); S.typed = JSON.parse(TYPED0);
  Object.assign(S.svc.openrouter, {st:'ready', key:KEY_LEN, test:'ok'});
  if (!six) return;
  Object.assign(S.svc.custom, {st:'key', on:TODAY}); Object.assign(S.typed, {addr:{custom:HOME}, model:{custom:CU_MODEL}});
  Object.assign(S.svc.elevenlabs, {st:'ready', test:'ok', on:TODAY});
  Object.assign(S.svc.gemini, {st:'ready', key:KEY_LEN, test:'ok', on:TODAY});
  Object.assign(S.svc.assemblyai, {st:'key', on:TODAY});
}
function apply(st) {
  sample(st.six);
  S.held = st.held || '';
  if (S.held === S.lang) S.lang = LATIN;
  fresh();
  Object.assign(S.find, {chip:st.chip, text:st.text || '', cpg:-1});
  if (st.text) { S.aim = 'find'; S.held = listLang(); }
}
// The line lets go: the list follows the layout in front again.
function release() {
  const h = S.held;
  S.held = '';
  if (h && h !== S.lang) { fresh(); if (pageOf(S.panel) === 'compare') S.ctick = baseTicks(); }
}
// The Models page opens on the chip of the language's choice, at the page holding it (§5, Opening).
function openModels(p) {
  const u = inUse(), on = u.cloud && chipIds().includes(u.cloud);
  S.find.chip = p === 'slow' || !u.cloud ? 'pc' : on ? u.cloud : 'all';
  S.pg = Math.floor(Math.max(0, shown(() => true).findIndex(([r]) => r === u)) / PER);
}

// Navigation: a control on top or closing the panel clears the find row, which otherwise lasts while the panel is open;
// a state sets it; Compare's ticks reset each time Compare opens from outside its steps.
let last = 'none', fromCtl = false;
document.addEventListener('click', e => { if (e.target.closest('.o[data-k="panel"]')) fromCtl = true; }, true);
const cloudGoBase = cloudGo;
cloudGo = p => {
  cloudGoBase(p);
  const st = FIND[p], was = pageOf(last), pg = pageOf(p);
  last = p;
  if (p === 'none' || st || fromCtl) S.find = {chip:'', text:'', cpg:-1};
  fromCtl = false;
  if (st) apply(st); else if (S.held && S.aim !== 'find') release();
  if (pg === 'models' && !S.find.chip) openModels(p);
  if (pg === 'compare' && !S.find.chip) S.find.chip = 'all';
  if (['compare', 'comparing'].includes(pg) && (st || !['compare', 'comparing', 'results'].includes(was))) S.ctick = st && st.none ? [] : baseTicks();
  fallback();
};
const aimBase = ACT.aim;
Object.assign(ACT, {
  aim:x => { aimBase(x); if (x === 'find') { if (S.aim === 'find') S.held = listLang(); else release(); } },
  fchip:id => { S.find.chip = id; S.pg = 0; S.tick = []; },
  cpg:d => { S.find.cpg += +d; },
  type:x => { S.find.text += decodeURIComponent(x); S.pg = 0; S.tick = []; },
  erase:() => { S.find.text = Array.from(S.find.text).slice(0, -1).join(''); S.pg = 0; S.tick = []; },
  ctick:id => { const n = S.ctick.indexOf(id); if (n < 0) S.ctick.push(id); else S.ctick.splice(n, 1); }});
Object.assign(PAGE, {models:findModels, compare:findCompare, comparing:findComparing});
Object.keys(FIND).forEach(k => { PAGE[k] = () => PAGE[FIND[k].page](); });
// boot() goes again to a page kept between visits when it has a preset, so a state and Compare's ticks come back.
['compare', 'comparing', ...Object.keys(FIND)].forEach(k => { PRESET[k] = PRESET[k] || (() => {}); });
if (S.panel !== 'none' && !PAGE[S.panel]) S.panel = 'models';

// The controls on top, in English as on the other mock-ups, and what each state shows.
CTL.find = [['fAll','Models: All'],['fPc','Models: This PC'],['fSvc','Models: OpenRouter'],['fCoh','Search “coh”'],['fNone','No match'],
  ['fSix','Six services on'],['fHeld','Arabic list, Latin letters'],['fCmp','Compare: all ticked'],['fCmp0','Compare: none ticked']];
SAY.models += ' P13.5: one find row in place of Local | Cloud; from Home the page opens on the chip of the language’s choice, at the page holding it.';
Object.assign(SAY, {
  fAll:' <strong>Find row: All.</strong> One find row, built once for Models and Compare: the panels’ search line (the Clipboard’s and Quick-fill’s) over one row of the panels’ filter chips, All, This PC, then each service switched on in the Cloud page’s order; the chosen one is filled and checked (Google Search’s All, Images, News under its box). All lists this PC’s models in the language’s order, then each service’s, five a page.',
  fPc:' <strong>Find row: This PC.</strong> Today’s local page: the recommended model’s note, the models on this PC, and the models folder line with Change and Open. Delete file, Download and Use act on the ticked row.',
  fSvc:' <strong>Find row: one service.</strong> The OpenRouter chip lists only its models, over two pages. New: Voxtral Small Transcribe 3 and Qwen-Audio-3.1-ASR Flash, and MAI-Transcribe 2.5 in place of MAI-Transcribe 2.',
  fCoh:' <strong>Search.</strong> A click on the line aims the keyboard’s letters at it: ring, caret and accent line, as WinUI’s focused TextBox. “coh” finds both Cohere rows, Transcribe 2.0 and 2.0 Nano. A model matches by its name, its maker or its service, in any case; each letter or chip goes back to page 1. Here the keyboard’s letters, Space and Delete type into the line while it is aimed; a click on the line lets it go.',
  fNone:' <strong>No match.</strong> One line where the rows would be, as Quick-fill’s “No entry matches.”, naming the language the list is for.',
  fSix:' <strong>Six services on.</strong> When the chips no longer fit one row, the row pages with ‹ and › and its page count, as the lists page; it never scrolls (YouTube’s chip bar steps through its chips with arrows the same way). Custom address shows the model typed for it.',
  fHeld:' <strong>The list keeps its language.</strong> On Arabic, the user aimed the line, then switched to English to type Latin letters, as model names are Latin. The panel’s words follow the layout in front, but the list stays Arabic’s: For Arabic, with Cohere Transcribe 2.0 in use, Arabic’s default until the owner’s test. Once the line lets go, the list follows the layout again.',
  fCmp:' <strong>Compare: all ticked.</strong> Every downloaded model on this PC starts ticked each time Compare opens, so a run works as before until a tick is taken off; cloud models start unticked. Only ticked models run, local and cloud alike. The picks are the product’s own (a list row’s tick box on a filter chip’s target), five a page, and the same find row narrows them.',
  fCmp0:' <strong>Compare: none ticked.</strong> With no tick, Start reading is dimmed, never hidden, and the count line says 0.'});
