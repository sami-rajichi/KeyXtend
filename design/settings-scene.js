// Settings mock-up scene: the window, its header, the rail or Home, the page frame, the rows and their controls.
'use strict';

const px = v => Math.round(v) + 'px';
const at = r => 'left:' + px(r.x) + ';top:' + px(r.y) + ';width:' + px(r.w) + ';height:' + px(r.h);
const q = s => String(s).replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');
// A UI text: Arabic reads right to left inside its own box, and the boxes keep their places (ADR-0020).
const tx = (l, s, tag, cls) => { tag = tag || 'span'; return '<' + tag + ' class="t' + (cls ? ' ' + cls : '') + '"' + (l.ar ? ' dir="rtl"' : '') + '>' + s + '</' + tag + '>'; };
// A line built from several texts (title · page, page › sub-page) reads in the language's order.
const rd = l => l.ar ? ' dir="rtl"' : '';
// A text from data (an app, an ending, a language's own name): its own letters pick its direction.
const dx = s => '<span class="t" dir="auto">' + q(s) + '</span>';
const led = '<span class="led abs" aria-hidden="true"></span>';
const chk = () => '<span class="chk" aria-hidden="true">' + ic('check') + '</span>';
const feat = id => FEATS.find(f => f.id === id);
const fname = (l, id) => l.feats[id][0];
const ftitle = (l, id) => l.feats[id][1] || l.feats[id][0];
const vtitle = (l, S) => S.view === 'line' ? l.views[S.line] : l.views[S.view];
const isOff = (S, r) => (r.dep || []).some(d => !S.v[d]);
const quote = (l, s) => l.code === 'en' ? '“' + s + '”' : l.code === 'fr' ? '« ' + s + ' »' : '«' + s + '»';
// A typed line's value as words: empty, a space and a line break are named, anything else is quoted.
const lineName = (l, s) => s === '' ? l.ui.none : s === ' ' ? l.ui.space : s === '\n' ? l.ui.newline : quote(l, q(s));

// The app's own icon: a gear on a tile in the theme's accent.
const appIcon = () => '<span class="appi" aria-hidden="true">' + ic('settings-2') + '</span>';

function header(l, S) {
  const onPage = !(S.layout === 'B' && S.home);
  const back = S.layout === 'B' && !S.home ? '<button class="kc b2 hbk" data-act="back" aria-label="' + q(l.ui.back) + '">' + ic('arrow-left') + tx(l, l.ui.back) + '</button>' : '';
  const ib = (act, icon, name, cls) => '<button class="ib' + (cls ? ' ' + cls : '') + '" data-act="' + act + '" aria-label="' + q(name) + '" title="' + q(name) + '">' + ic(icon) + '</button>';
  return '<div class="wh">' + appIcon() +
    '<button class="ib grip" data-act="grip" aria-pressed="' + !!S.moving + '" aria-label="' + q(l.ui.grip) + '" title="' + q(l.ui.grip) + '">' + ic('grip-horizontal') + '</button>' + back +
    '<div class="wt"' + rd(l) + '>' + tx(l, l.ui.settings, 'b') + (onPage ? '<span class="dot" aria-hidden="true">·</span><span class="sub">' + tx(l, ftitle(l, S.feat)) + '</span>' : '') + '</div>' +
    ib('min', 'minus', l.ui.minimise) + ib('close', 'x', l.ui.close, 'x') + '</div>';
}

// Layout A: one keycap per feature, the current one lit.
function rail(l, S) {
  return '<nav class="rail" aria-label="' + q(l.ui.settings) + '">' + FEATS.map(f => {
    const on = f.id === S.feat;
    return '<button class="kc rk' + (on ? ' on' : '') + '" data-feat="' + f.id + '"' + (on ? ' aria-current="page"' : '') + ' aria-label="' + q(ftitle(l, f.id)) + '">' +
      ic(f.icon) + tx(l, fname(l, f.id)) + led + '</button>';
  }).join('') + '</nav>';
}

// Layout B: Home, a tile per feature.
function home(l, S) {
  return '<div class="home' + (S.anim ? ' anim' : '') + '">' + tx(l, l.ui.home, 'p') + '<div class="hts">' + FEATS.map(f =>
    '<button class="kc ht" data-feat="' + f.id + '" aria-label="' + q(ftitle(l, f.id)) + '">' + ic(f.icon) + tx(l, ftitle(l, f.id)) + led + '</button>').join('') + '</div></div>';
}

// The page: its header, the view's five rows and the footer; each view returns {html, n, i, note, icon, ok, acts}.
function page(l, S) {
  const f = feat(S.feat), sub = S.view !== 'main';
  const out = (sub ? VIEW_FN[S.view] : MAIN_FN[f.id] || rowsView)(l, S, f);
  const back = S.layout === 'A' && sub ? '<button class="kc b2 pbtn" data-act="back" aria-label="' + q(l.ui.back) + '">' + ic('arrow-left') + tx(l, l.ui.back) + '</button>' : '';
  const adv = !sub && f.adv ? '<button class="kc b2 pbtn" data-act="adv" aria-label="' + q(l.ui.advanced) + '">' + ic('sliders-horizontal') + tx(l, l.ui.advanced) + '</button>' : '';
  const crumb = sub ? '<span class="cr" aria-hidden="true">›</span><span class="cr">' + tx(l, vtitle(l, S)) + '</span>' : '';
  return '<section class="page' + (S.anim ? ' anim' : '') + '" aria-label="' + q(ftitle(l, f.id)) + '">' +
    '<div class="ph">' + back + '<span class="phi" aria-hidden="true">' + ic(f.icon) + '</span><h2' + rd(l) + '>' + tx(l, sub ? fname(l, f.id) : ftitle(l, f.id)) + crumb + '</h2><span class="fill"></span>' + adv + '</div>' +
    '<div class="rows">' + out.html + '</div>' + footer(l, out) + '</section>';
}

// The footer: a note or a left action, the page buttons centred under the page, then the view's actions.
function footer(l, o) {
  const pager = o.n > 1 ? '<div class="pager"><button class="kc b2 pgb" data-act="prev"' + (o.i ? '' : ' disabled') + ' aria-label="' + q(l.ui.prev) + '" title="' + q(l.ui.prev) + '">' + ic('chevron-left') + '</button>' +
    '<span class="pgn num" aria-live="polite">' + tx(l, l.ui.of(o.i + 1, o.n)) + '</span>' +
    '<button class="kc b2 pgb" data-act="next"' + (o.i < o.n - 1 ? '' : ' disabled') + ' aria-label="' + q(l.ui.next) + '" title="' + q(l.ui.next) + '">' + ic('chevron-right') + '</button></div>' : '<span></span>';
  const note = '<div class="note' + (o.ok ? ' ok' : '') + '">' + (o.note ? ic(o.icon || 'check') + tx(l, o.note) : '') + '</div>';
  return '<div class="pf">' + (o.left ? '<div class="lft">' + o.left + '</div>' : note) + pager + '<div class="acts">' + (o.acts || '') + '</div></div>';
}

// Paging: the page a view shows, kept per feature and view, and its slice of items.
const pgKey = S => S.feat + ':' + S.view + (S.line ? ':' + S.line : '');
function paged(S, items, per) {
  const n = Math.max(1, Math.ceil(items.length / per)), i = Math.max(0, Math.min(S.pg[pgKey(S)] || 0, n - 1));
  return {n, i, list:items.slice(i * per, i * per + per)};
}

// One row: rows that open something are whole buttons; the rest carry their control on the right.
function row(l, S, id) {
  const r = ROWS[id], t = l.rows[id], off = isOff(S, r);
  const lb = '<div class="lb">' + tx(l, t[0], 'b') + (t[1] ? tx(l, t[1], 'small') : '') + '</div>';
  if (['nav', 'act', 'line'].includes(r.t)) {
    const data = r.t === 'nav' ? 'data-nav="' + r.to + '"' : r.t === 'line' ? 'data-line="' + id + '"' : 'data-rowact="' + id + '"';
    return '<button class="row" ' + data + (off ? ' disabled' : '') + ' aria-label="' + q(t[0]) + '">' + lb + '<span class="ctl">' + current(l, S, id) +
      '<span class="kc b2 go" aria-hidden="true">' + ic(r.t === 'act' ? 'arrow-up-right' : 'chevron-right') + '</span></span></button>';
  }
  return '<div class="row' + (off ? ' off' : '') + '" role="group" aria-label="' + q(t[0]) + '">' + lb + '<div class="ctl">' + control(l, S, id, r, off ? ' disabled' : '', t[0]) + '</div></div>';
}

// What a row that opens a page shows beside its chevron.
function current(l, S, id) {
  if (id === 'trInto') return '<span class="cur">' + tx(l, l.langs[S.tr]) + '<span class="bdg">' + S.tr.toUpperCase() + '</span></span>';
  if (ROWS[id].t === 'line') return '<span class="cur">' + tx(l, lineName(l, S.v[id])) + '</span>';
  if (id === 'emails') return '<span class="cur num">' + S.mails.length + '</span>';
  if (id === 'apps') return '<span class="cur num">' + S.apps.length + '</span>';
  return '';
}

function control(l, S, id, r, d, name) {
  if (r.t === 'step' || r.t === 'list') return stepper(l, S, id, r, d, name);
  if (r.t === 'sw') return (r.keys ? combo(l, r.keys) : '') + sw(l, id, S.v[id], d, name, 'data-sw');
  if (r.t === 'seg') return seg(l, id, r.opts, id === 'lookMode' ? S.look : S.v[id], d, name);
  if (r.t === 'chips') return seg(l, id, r.opts, S.v[id], d, name, true) + tx(l, l.ui.days, 'span', 'unit');
  if (r.t === 'keys4') return keys4(l, S, d);
  if (r.t === 'val') return '<span class="fixed">' + ic(r.icon) + r.val + '</span>';
  return '';
}

// The least and most a stepper may reach now; a tied pair stops one step short of the other.
function bounds(S, r) {
  return [r.minRef ? S.v[r.minRef] + r.step : r.min, r.maxRef ? S.v[r.maxRef] - r.step : r.max];
}

function stepper(l, S, id, r, d, name) {
  const v = S.v[id], eps = 1e-9;
  let dn, up;
  if (r.t === 'list') { const i = r.vals.indexOf(v); dn = i > 0; up = i < r.vals.length - 1; }
  else { const [lo, hi] = bounds(S, r); dn = v > lo + eps; up = v < hi - eps; }
  const val = r.every ? l.every(fmt(v, r, l)) : fmt(v, r, l);
  const b = (dir, ok, icon, lab) => '<button class="kc b2" data-' + dir + '="' + id + '"' + (ok && !d ? '' : ' disabled') + ' aria-label="' + q(lab + ': ' + name) + '">' + ic(icon) + '</button>';
  const reset = r.reset ? '<button class="kc b2 rst" data-reset="' + id + '"' + (v === r.def || d ? ' disabled' : '') + '>' + ic('rotate-ccw') + tx(l, l.ui.reset) + '</button>' : '';
  return '<div class="stp">' + b('dn', dn, 'minus', l.ui.dn) + '<div class="val num" role="status" aria-label="' + q(name) + '">' + tx(l, val, 'b') + tx(l, range(r, l), 'small') + '</div>' +
    b('up', up, 'plus', l.ui.up) + '</div>' + reset;
}

function sw(l, id, on, d, name, data) {
  return '<button class="sw" role="switch" aria-checked="' + !!on + '" ' + data + '="' + id + '" aria-label="' + q(name) + '"' + d + '>' +
    '<span class="st">' + tx(l, on ? l.ui.on : l.ui.off) + '</span><span class="trk"><span class="kn"></span></span></button>';
}

// A key combination as the platform table gives it, drawn as small keycaps.
function combo(l, keys) {
  const caps = keys.map(([icon, name]) => '<span class="kc b2 kk">' + (icon ? ic(icon) : '') + '<span>' + name + '</span></span>').join('+');
  return '<span class="combo" aria-label="' + q(l.ui.example + ': ' + keys.map(k => k[1]).join(' + ')) + '">' + tx(l, l.ui.example) + caps + '</span>';
}

function seg(l, id, opts, cur, d, name, nums) {
  return '<div class="seg' + (opts.length > 4 ? ' five' : '') + '" role="radiogroup" aria-label="' + q(name) + '">' + opts.map(o => {
    const on = o === cur;
    return '<button class="kc sg' + (on ? ' on' : '') + '" role="radio" aria-checked="' + on + '" data-seg="' + id + '" data-v="' + o + '"' + d + '>' +
      (nums ? '<span class="num">' + num(o, l) + '</span>' : tx(l, l.opts[o])) + led + '</button>';
  }).join('') + '</div>';
}

// The selection strip's four keycaps, each one on or off.
function keys4(l, S, d) {
  return '<div class="k4" role="group">' + SEL_KEYS.map(([k, icon]) => {
    const on = S.v.selKeys[k];
    return '<button class="kc' + (on ? ' on' : '') + '" aria-pressed="' + on + '" data-k4="' + k + '"' + d + '>' + ic(icon) + tx(l, l.shorts[k]) + led + '</button>';
  }).join('') + '</div>';
}

// The whole stage: the window, or its minimised tile, or the way back in once it is closed.
function scene(l, S) {
  if (S.win === 'min') return '<button class="task" data-act="restore" aria-label="' + q(l.ui.settings) + '">' + appIcon() + tx(l, l.ui.settings) + '</button>';
  if (S.win === 'closed') return '<div class="center"><button class="kc b2 reopen" data-act="reopen">' + appIcon() + tx(l, l.ui.reopen) + '</button></div>';
  const body = S.layout === 'A' ? rail(l, S) + page(l, S) : S.home ? home(l, S) : page(l, S);
  return '<div class="win' + (S.moving ? ' moving' : '') + (S.winIn ? ' in' : '') + '" role="dialog" aria-label="' + q(l.ui.settings) + '" style="' + at(WIN) + '">' +
    header(l, S) + '<div class="wb">' + body + '</div></div>' + (S.moving ? '<div class="catch" data-act="place" aria-label="' + q(l.ui.moving) + '"></div>' : '');
}
