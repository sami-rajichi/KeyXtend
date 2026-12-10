// Settings mock-up: the state, the control bar, the theme's colours, the drawing and every click.
'use strict';

const $ = id => document.getElementById(id);
const copy = v => v && typeof v === 'object' ? JSON.parse(JSON.stringify(v)) : v;
const defaults = () => Object.fromEntries(Object.entries(ROWS).filter(([, r]) => 'def' in r).map(([id, r]) => [id, copy(r.def)]));

const S = {theme:'native', look:'system', lang:'en', layout:'A', feat:'look', view:'main', line:null, home:true, pg:{}, v:defaults(),
  parts:Object.fromEntries(PARTS.map(p => [p, true])), feats:Object.fromEntries(FEATURE_SW.map(f => [f[0], true])), voice:'wait',
  order:SHORTS.map(s => s[0]), ticks:[], saved:false, apps:['scrcpy'], picks:[], mails:MAILS.slice(), tr:'ar', typed:0,
  win:'open', moving:false, anim:true, winIn:true};
// Only the control bar's picks and the open feature survive a reload.
const KEEP = {theme:v => v in T, look:v => ['light','dark','system'].includes(v), lang:v => v in L, layout:v => v === 'A' || v === 'B', feat:v => !!feat(v)};
try { const s = JSON.parse(localStorage.getItem('kx-settings') || '{}'); for (const k in KEEP) if (KEEP[k](s[k])) S[k] = s[k]; } catch (e) {}
const keep = () => { try { localStorage.setItem('kx-settings', JSON.stringify(Object.fromEntries(Object.keys(KEEP).map(k => [k, S[k]])))); } catch (e) {} };
let timer = 0;

// What the owner reads under the bar after each click, in English.
const EN = L.en;
const SAY = {
  start:'<strong>The P13 Settings window.</strong> Changes apply at once; every control works. Layout A (recommended) keeps every feature one click away on the rail.',
  A:'<strong>Layout A</strong> (recommended): a rail of feature keys beside the page, so one click reaches any feature.',
  B:'<strong>Layout B</strong>: a Home page of feature tiles; each opens its page, and Back in the header returns Home.',
  look:'Each card draws the keyboard light and dark in that theme’s real colours; clicking one re-themes this window too.',
  sound:'Six rows make two pages; the large page buttons at the bottom turn them. Advanced holds the mode badge and button tips.',
  kb:'Size, key repeat, the bubble corner, then two pages of their own: Arrange shortcuts and Keyboard parts.',
  lang:'Each design is drawn as the language key really looks on the keyboard.',
  mouse:'The ring below runs for the chosen hold time; step the value and watch it change.',
  scroll:'Fast always stays faster than slow: each stepper stops one step short of the other.',
  predict:'Turning suggestions off dims the rows that need them.',
  clip:'The system’s own clipboard shortcut can open KeyXtend’s history; the keycaps show what the platform table gives.',
  fill:'Backup page opens the same page as Quick-fill. Advanced has two pages.',
  sel:'Turning the helper off dims everything under it. Translate into opens the language list.',
  voice:'Models, device and cloud live in the Voice panel; Settings keeps only the waits, under Advanced.',
  snip:'The snip settings live in the Snip panel; Advanced keeps the limits.',
  sys:'Features on or off shows how a stopped feature explains itself.',
  adv:'<strong>Advanced</strong>: the rarer limits, five rows a page; Back returns to the main page.',
  arrange:'Click shortcuts in the order you want them; each tick shows its number. Save order puts them first.',
  parts:'Each switch shows or hides a part; the mini top bar below follows at once.',
  apps:'Add lists the apps open now.', appsAdd:'Click rows to tick them, then Add (n). scrcpy is greyed: it is already in the list.',
  emails:'Up to 20 endings. Add opens a line typed with the KeyXtend keyboard.', translate:'Your keyboard’s languages come first; the Translate key’s badge follows the choice.',
  features:'Voice typing shows how a stopped feature explains itself, with Try again.',
  type:'Click the line to stand in for typing on the KeyXtend keyboard.'
};
const say = html => { $('say').innerHTML = html; };
const label = id => (EN.rows[id] || [id])[0];

// The bar above the stage: theme, light or dark, language and the two layouts.
const ctl = (name, opts, cur, key) => '<div class="grp"><b>' + name + '</b><div class="opts" role="group" aria-label="' + name + '">' +
  opts.map(([v, t]) => '<button class="o" aria-pressed="' + (v === cur) + '" data-k="' + key + '" data-v="' + v + '">' + t + '</button>').join('') + '</div></div>';
function controls() {
  $('bar').innerHTML = ctl('Theme', Object.keys(T).map(k => [k, EN.themes[k][0]]), S.theme, 'theme') + ctl('Light or dark', [['light','Light'],['dark','Dark']], effMode(), 'mode') +
    ctl('Language', Object.keys(L).map(k => [k, L[k].name]), S.lang, 'lang') + ctl('Window layout', [['A','A · Rail (recommended)'],['B','B · Home tiles']], S.layout, 'layout');
}

function effMode() { return S.look === 'system' ? (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light') : S.look; }

// The theme's tokens as CSS variables: each palette key in kebab case, the skirts falling back to their caps.
function vars() {
  const t = T[S.theme], m = effMode(), p = Object.assign({keySk:'', modSk:'', enterSk:'', dangerSk:'', onSk:''}, t[m]), r = document.documentElement.style;
  ['keySk','modSk','enterSk','dangerSk','onSk'].forEach((k, i) => { p[k] = p[k] || p[['key','keyMod','enter','danger','on'][i]]; });
  for (const k in p) r.setProperty('--' + k.replace(/[A-Z0-9]+/g, s => '-' + s.toLowerCase()), p[k]);
  const set = {'--r-key':t.rKey + 'px', '--r-win':t.rWin + 'px', '--g':t.g, '--fw':t.fw, '--ar':t.ar, '--f-latin':t.latin, '--f-arabic':t.arabic,
    '--wall':WALL[m], '--well':'color-mix(in srgb,' + p.popBg + (m === 'light' ? ' 95%' : ' 86%') + ',#000)'};
  for (const k in set) r.setProperty(k, set[k]);
  r.colorScheme = m;
  document.body.style.fontFamily = t.latin;
}

// Keyboard focus survives a redraw: the focused control is found again by its data attributes.
function focusKey() {
  const a = document.activeElement;
  if (!a || !$('stage').contains(a)) return null;
  return [...a.attributes].filter(x => x.name.startsWith('data-')).map(x => '[' + x.name + '="' + CSS.escape(x.value) + '"]').join('') || null;
}

function render() {
  const sel = focusKey(), l = L[S.lang], st = $('stage');
  vars(); controls();
  st.dataset.style = S.theme; st.lang = l.code;
  st.style.width = W + 'px'; st.style.height = H + 'px';
  st.innerHTML = scene(l, S);
  S.anim = false; S.winIn = false;
  const el = sel && st.querySelector(sel);
  if (el && !el.disabled) el.focus({preventScroll:true});
  fit();
}

// The stage scales to the room, so nothing ever scrolls; on a large screen it grows up to 1.6 times.
function fit() {
  const st = $('stage'), f = $('fit'), k = Math.min(f.clientWidth / W, f.clientHeight / H, 1.6);
  st.style.transform = 'translate(' + Math.max(0, (f.clientWidth - W * k) / 2) + 'px,0) scale(' + k + ')';
}

// Moving between views: every view knows the one it returns to.
function go(view) { S.view = view; S.anim = true; S.saved = false; say(SAY[view] || SAY.type); }
function back() {
  if (S.view === 'main') { S.home = true; S.anim = true; say(SAY.B); return; }
  S.view = VIEWS[S.view]; S.line = null; S.anim = true; S.picks = [];
  say('Back to <strong>' + (S.view === 'main' ? ftitle(EN, S.feat) : vtitle(EN, S)) + '</strong>.');
}
function openFeat(id) {
  Object.assign(S, {feat:id, view:'main', line:null, home:false, anim:true, saved:false}); keep();
  say('<strong>' + ftitle(EN, id) + '.</strong> ' + SAY[id]);
}
function turn(d) {
  const k = pgKey(S); S.pg[k] = Math.max(0, (S.pg[k] || 0) + d); S.anim = true;
  say('Page turned. Lists never scroll: five rows a page, with large page buttons.');
}

// A stepper's click: one step, or the next value of its list, never past its ends.
function step(id, d) {
  const r = ROWS[id];
  if (r.t === 'list') S.v[id] = r.vals[Math.max(0, Math.min(r.vals.length - 1, r.vals.indexOf(S.v[id]) + d))];
  else { const [lo, hi] = bounds(S, r); S.v[id] = Math.max(lo, Math.min(hi, +(S.v[id] + d * r.step).toFixed(4))); }
  const v = fmt(S.v[id], r, EN), end = r.t === 'list' ? [r.vals[0], r.vals[r.vals.length - 1]].includes(S.v[id]) : bounds(S, r).includes(S.v[id]);
  say('<strong>' + label(id) + '</strong> set to ' + (r.every ? EN.every(v) : v) + '.' + (end ? ' That is the end of its range, so that button dims.' : ''));
}

// The view's own actions: page turns, moving and closing the window, ticks, Save, Add and the typed line.
const ACT = {
  back, adv:() => go('adv'), prev:() => turn(-1), next:() => turn(1),
  grip:() => { S.moving = !S.moving; say(S.moving ? 'Moving: click anywhere to place the window. (Click, move, click; no dragging.)' : 'Move cancelled.'); },
  place:() => { S.moving = false; say('Placed. In the product the window follows the pointer between the two clicks.'); },
  min:() => { S.win = 'min'; say('Minimised to the taskbar; click its tile to bring Settings back.'); },
  restore:() => { S.win = 'open'; S.winIn = true; say('Settings is back, on the same page.'); },
  close:() => { S.win = 'closed'; say('Closed. Settings opens again from the keyboard’s Settings key or the tray.'); },
  reopen:() => { S.win = 'open'; S.winIn = true; say('Opened again.'); },
  clear:() => { S.ticks = []; say('Ticks cleared.'); },
  saveOrder:() => { S.order = S.ticks.concat(S.order.filter(x => !S.ticks.includes(x))); S.ticks = []; S.saved = true; S.pg[pgKey(S)] = 0; S.anim = true;
    say('<strong>Saved;</strong> the keyboard shows the new order: the ticked shortcuts first, the rest after them.'); },
  toAdd:() => { S.picks = []; go('appsAdd'); },
  addApps:() => { const n = S.picks.length; S.apps = S.apps.concat(S.picks); S.picks = []; S.view = 'apps'; S.anim = true; say('Added ' + n + ' app' + (n > 1 ? 's' : '') + ' and went back.'); },
  toMail:() => { S.typed = 0; go('emailAdd'); },
  type:() => { S.typed++; const s = typedNow(S), ok = S.view !== 'emailAdd' || mailOk(S, s);
    say('Typed “' + q(s) + '”. ' + (S.view === 'emailAdd' ? (ok ? 'It looks like name.com, so Add is ready.' : S.mails.includes(s.toLowerCase()) ? 'It is already in the list, so Add waits.' : 'It does not look like name.com yet, so Add waits.') : 'Save keeps it.') + ' Click the line again for another try.'); },
  commit:() => {
    const s = typedNow(S);
    if (S.view === 'emailAdd') { S.mails.push(s.toLowerCase()); S.view = 'emails'; S.pg[pgKey(S)] = 99; say('Added <strong>' + q(s) + '</strong> to the endings.'); }
    else { S.v[S.line] = s; say('<strong>' + label(S.line) + '</strong> saved.'); S.view = 'adv'; S.line = null; }
    S.anim = true;
  },
  retry:() => { S.voice = 'start'; say('Trying again: the row says what it is doing while the helper starts.');
    clearTimeout(timer); timer = setTimeout(() => { S.voice = 'ok'; render(); say('The voice helper answered; Voice typing runs again.'); }, 1400); }
};

// One handler per kind of control, by its data attribute.
const ON = {
  feat:openFeat, act:a => ACT[a] && ACT[a](),
  sw:id => { S.v[id] = !S.v[id]; say('<strong>' + label(id) + '</strong> turned ' + (S.v[id] ? 'on' : 'off') + '.' + (ROWS[id] && Object.values(ROWS).some(r => (r.dep || []).includes(id)) ? ' Rows that need it follow.' : '')); },
  part:id => { S.parts[id] = !S.parts[id]; say('<strong>' + label(id) + '</strong> ' + (S.parts[id] ? 'shown' : 'hidden') + '. The top bar now has room for ' + chipRoom(S.parts) + ' word chips.'); },
  feature:id => { S.feats[id] = !S.feats[id]; say('<strong>' + label(id) + '</strong> turned ' + (S.feats[id] ? 'on' : 'off') + '.'); },
  dn:id => step(id, -1), up:id => step(id, 1),
  reset:id => { S.v[id] = ROWS[id].def; say('<strong>Size</strong> back to ' + fmt(S.v[id], ROWS[id], EN) + '.'); },
  k4:k => { S.v.selKeys[k] = !S.v.selKeys[k]; say('The strip ' + (S.v.selKeys[k] ? 'shows' : 'hides') + ' <strong>' + EN.shorts[k] + '</strong>.'); },
  nav:to => go(to), line:id => { S.line = id; S.typed = Math.max(0, TYPED[id].indexOf(S.v[id])); go('line'); },
  rowact:id => say('<strong>' + label(id) + '</strong>: ' + EN.rows[id][1] + ' (Opens beside Settings in the product.)'),
  theme:id => { S.theme = id; keep(); say('<strong>' + EN.themes[id][0] + '</strong> chosen: the keyboard and every window take it at once.'); },
  tile:id => { const i = S.ticks.indexOf(id); if (i < 0) S.ticks.push(id); else S.ticks.splice(i, 1); S.saved = false;
    say(i < 0 ? '<strong>' + EN.shorts[id] + '</strong> ticked as number ' + S.ticks.length + '.' : '<strong>' + EN.shorts[id] + '</strong> unticked; the others renumber.'); },
  rm:v => { if (S.view === 'apps') S.apps = S.apps.filter(a => a !== v); else S.mails = S.mails.filter(m => m !== v); say('Removed <strong>' + q(v) + '</strong>.'); },
  pick:id => { const i = S.picks.indexOf(id); if (i < 0) S.picks.push(id); else S.picks.splice(i, 1); say(S.picks.length + ' ticked; Add (' + S.picks.length + ') adds them.'); },
  tr:c => { S.tr = c; say('Translate opens in <strong>' + EN.langs[c] + '</strong>; the Translate key now shows the badge ' + c.toUpperCase() + '.'); }
};
function segPick(id, v) {
  const r = ROWS[id], val = typeof r.opts[0] === 'number' ? Number(v) : v;
  if (id === 'lookMode') { S.look = val; keep(); } else S.v[id] = val;
  say('<strong>' + label(id) + '</strong>: ' + (typeof val === 'number' ? val : EN.opts[val]) + '.');
}

function bar(k, v) {
  if (k === 'mode') S.look = v; else S[k] = v;
  if (k === 'layout') { S.home = true; S.anim = true; }
  keep(); render();
  say(k === 'layout' ? SAY[v] : k === 'theme' ? EN.themes[v][0] + ': every part of the window takes the theme.' : k === 'lang' ? 'Texts in ' + L[v].name + '.' + (v === 'ar' ? ' Arabic flips text only: each text reads right to left in its own box; the window keeps its places.' : '') : 'Now ' + v + '.');
}

document.addEventListener('click', e => {
  const o = e.target.closest('.o');
  if (o) return bar(o.dataset.k, o.dataset.v);
  const b = e.target.closest('#stage [data-feat],#stage [data-act],#stage [data-sw],#stage [data-part],#stage [data-feature],#stage [data-dn],#stage [data-up],#stage [data-reset],' +
    '#stage [data-seg],#stage [data-k4],#stage [data-nav],#stage [data-line],#stage [data-rowact],#stage [data-theme],#stage [data-tile],#stage [data-rm],#stage [data-pick],#stage [data-tr]');
  if (!b || b.disabled) return;
  const d = b.dataset;
  if (d.seg) segPick(d.seg, d.v);
  else { const k = Object.keys(ON).find(x => x in d); ON[k](d[k]); }
  const said = $('say').innerHTML;
  render();
  $('say').innerHTML = said;
});
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => { if (S.look === 'system') render(); });
addEventListener('resize', fit);
if (document.fonts && document.fonts.ready) document.fonts.ready.then(fit);
render();
say(SAY.start);
