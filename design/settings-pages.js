// Settings mock-up pages: the generic rows, Look, Languages, Mouse assist and every sub-page; each returns {html, n, i, note, acts}.
'use strict';

const applies = l => ({note:l.ui.applies, icon:'check'});
const one = (html, l) => Object.assign({html, n:1, i:0}, applies(l));
const btn = (cls, act, icon, label, on) => '<button class="kc ' + cls + ' abtn" data-act="' + act + '"' + (on === false ? ' disabled' : '') + '>' + ic(icon) + label + '</button>';

// A feature's main or Advanced rows, five to a page.
function rowsView(l, S, f) {
  const p = paged(S, S.view === 'adv' ? f.adv : f.main, PER);
  return Object.assign({html:p.list.map(id => row(l, S, id)).join(''), n:p.n, i:p.i}, applies(l));
}

// A theme's keyboard in miniature, in its own light or dark colours: Esc row, Tab row, home row with Enter, bottom row.
const MINI_ROWS = [[['danger',1]].concat(Array(10).fill(['key',1]), [['danger',1.6]]), [['keyMod',1.5]].concat(Array(10).fill(['key',1]), [['keyMod',1.1]]),
  [['keyMod',1.8]].concat(Array(9).fill(['key',1]), [['enter',1.8]]), [['keyMod',1.3],['keyMod',1],['keyMod',1],['key',5.6],['keyMod',1],['keyMod',1],['keyMod',1]]];
const SKIRT = {key:'keySk', keyMod:'modSk', enter:'enterSk', danger:'dangerSk'};
function miniKb(id, mode) {
  const t = T[id], p = t[mode], r = Math.max(1.5, t.rKey / 3);
  const face = c => id === 'et66' ? 'linear-gradient(180deg,color-mix(in srgb,' + c + ' 90%,#fff),' + c + ' 60%,color-mix(in srgb,' + c + ' 90%,#000))' : c;
  const key = ([kind, w]) => '<i style="flex:' + w + ';background:' + face(p[kind]) + ';border-radius:' + r + 'px' +
    (id === 'dolch' ? ';box-shadow:inset 0 -2px 0 ' + p[SKIRT[kind]] : ';box-shadow:0 0.5px 0 #00000033') + '"></i>';
  return '<span class="mkb" style="background:' + p.plate + ';border-radius:' + Math.round(t.rWin * .6) + 'px">' + MINI_ROWS.map(rw => '<span class="mkr">' + rw.map(key).join('') + '</span>').join('') + '</span>';
}

// Look: the three theme cards, light or dark, and the top bar's own switch.
function lookView(l, S) {
  const cards = Object.keys(T).map(id => {
    const on = id === S.theme, [nm, tg] = l.themes[id];
    return '<button class="tc" role="radio" aria-checked="' + on + '" data-theme="' + id + '" aria-label="' + q(nm) + '">' + (on ? chk() : '') +
      miniKb(id, 'light') + miniKb(id, 'dark') + tx(l, nm, 'b', 'nm') + tx(l, tg, 'small', 'tg') + '</button>';
  }).join('');
  return one('<div class="cards" role="radiogroup" aria-label="' + q(l.ui.theme) + '">' + cards + '</div>' + row(l, S, 'lookMode') +
    '<p class="intro dim">' + tx(l, l.ui.lookNote) + '</p>', l);
}

// Languages: the language key drawn in each design, as the keyboard draws it.
function langView(l, S) {
  const t = l.rows.langKey, [a, cur, b] = LK_NAMES, ar = s => /[؀-ۿ]/.test(s) ? ' ar' : '';
  const art = {carousel:'<span class="sd' + ar(a) + '">' + a + '</span><b>' + cur + '</b><span class="sd' + ar(b) + '">' + b + '</span>',
    cycle:ic('globe') + '<b>' + cur + '</b><span class="dots"><i></i><i></i><i></i></span>', list:'<b>' + cur + '</b>' + ic('chevron-up')};
  const cards = ROWS.langKey.opts.map(o => {
    const on = o === S.v.langKey;
    return '<button class="tc lkc" role="radio" aria-checked="' + on + '" data-seg="langKey" data-v="' + o + '" aria-label="' + q(l.opts[o]) + '">' + (on ? chk() : '') +
      '<span class="kc lkey" aria-hidden="true">' + art[o] + '</span>' + tx(l, l.opts[o], 'b', 'nm') + tx(l, l.lk[o], 'small', 'tg') + '</button>';
  }).join('');
  return one('<div class="row"><div class="lb">' + tx(l, t[0], 'b') + tx(l, t[1], 'small') + '</div></div><div class="cards" role="radiogroup" aria-label="' + q(t[0]) + '">' + cards + '</div>', l);
}

// Mouse assist: the hold time, and the ring shrinking into the pointer for exactly that long.
function mouseView(l, S) {
  const v = S.v.hold;
  const demo = '<div class="demo" style="--dur:' + v + 's"><div class="ringd" aria-hidden="true"><span class="w w1"></span><span class="w w2"></span>' + ic('mouse-pointer-2').replace('class="i"', 'class="i p"') + '</div>' +
    '<div class="lb">' + tx(l, l.ui.holdDemo, 'b') + '<small class="num">' + tx(l, fmt(v, ROWS.hold, l)) + '</small><span class="mbadge">' + ic('mouse-pointer-click') + tx(l, l.ui.rclick) + '</span></div></div>';
  return one(row(l, S, 'hold') + demo, l);
}

// Arrange shortcuts: twelve tiles a page; ticks number in order, and Save puts them first.
function arrangeView(l, S) {
  const p = paged(S, S.order, TILES), n = S.ticks.length;
  const tiles = p.list.map(id => {
    const k = S.ticks.indexOf(id) + 1, icon = SHORTS.find(s => s[0] === id)[1];
    return '<button class="kc stl' + (k ? ' tk on' : '') + '" aria-pressed="' + !!k + '" data-tile="' + id + '" aria-label="' + q(l.shorts[id] + (k ? ' ' + k : '')) + '">' +
      (k ? '<span class="nb abs num">' + k + '</span>' : '') + ic(icon) + tx(l, l.shorts[id]) + led + '</button>';
  }).join('') + '<span class="ghost"></span>'.repeat(TILES - p.list.length);
  const intro = S.saved ? '<p class="intro ok" role="status">' + ic('circle-check') + tx(l, l.ui.saved) + '</p>' : tx(l, l.ui.arrangeLine, 'p', 'intro');
  return {html:intro + '<div class="grid">' + tiles + '</div>', n:p.n, i:p.i,
    left:btn('b2', 'clear', 'eraser', tx(l, l.ui.clear), n > 0), acts:btn('pri', 'saveOrder', 'check', tx(l, l.ui.saveOrder(n)), n > 0)};
}

// Keyboard parts: four switches, the fixed note, and the top bar drawn live as they change.
function partsView(l, S) {
  const rows = PARTS.map(id => {
    const t = l.rows[id], hint = id === 'side' && !S.parts.side ? l.ui.sideOff : t[1];
    return '<div class="row short" role="group" aria-label="' + q(t[0]) + '"><div class="lb">' + tx(l, t[0], 'b') + tx(l, hint, 'small') + '</div><div class="ctl">' +
      sw(l, id, S.parts[id], '', t[0], 'data-part') + '</div></div>';
  }).join('');
  return one(rows + preview(l, S), l);
}

// The room for word chips grows by one for each part hidden beside them.
const chipRoom = P => Math.min(7, 5 + !P.wordBtn + !P.sizeBtns);
function preview(l, S) {
  const P = S.parts, room = chipRoom(P), tb = icon => '<span class="tb">' + ic(icon) + '</span>';
  const chips = l.words.slice(0, room).map(w => '<span dir="auto">' + w + '</span>').join('');
  const sml = l.sml.map((s, i) => '<span class="sml' + (i === 1 ? ' lit' : '') + '">' + s + '</span>').join('');
  const top = tb('grip-horizontal') + '<span class="mch">' + chips + '</span>' + (P.wordBtn ? tb('square-menu') : '') + (P.modeBtn ? tb(effMode() === 'dark' ? 'sun' : 'moon') : '') +
    (P.sizeBtns ? tb('zoom-out') + tb('zoom-in') + sml : '') + tb('minus') + tb('x');
  return '<div class="pv" aria-hidden="true"><div class="mini"><div class="mtop">' + top + '</div><div class="mbody"><div class="mmain">' + '<i></i>'.repeat(42) + '</div>' +
    (P.side ? '<div class="mside">' + '<i></i>'.repeat(9) + '</div>' : '') + '</div><span class="mcorner">' + ic('move-diagonal-2') + '</span></div>' +
    '<div class="pvn">' + tx(l, l.ui.partsNote) + '<b>' + tx(l, l.ui.room(room)) + '</b></div></div>';
}

// Apps that need real key presses: the list with Remove, and Add.
function appsView(l, S) {
  const p = paged(S, S.apps, PER), icon = id => RUNNING.find(r => r[0] === id)[1];
  const rows = p.list.map(id => '<div class="lrow"><span class="tile">' + ic(icon(id)) + '</span><div class="lb"><b>' + dx(l.apps[id]) + '</b></div>' +
    '<button class="kc dng rm" data-rm="' + id + '" aria-label="' + q(l.ui.remove + ': ' + l.apps[id]) + '">' + ic('trash-2') + tx(l, l.ui.remove) + '</button></div>').join('');
  return Object.assign({html:tx(l, l.ui.appsLine, 'p', 'intro') + '<div class="llist">' + (rows || tx(l, l.ui.noApps, 'p', 'intro dim')) + '</div>', n:p.n, i:p.i,
    acts:btn('pri', 'toAdd', 'plus', tx(l, l.ui.add))}, applies(l));
}

// Apps open now: tick rows, then Add (n); an app already in the list is greyed.
function appsAddView(l, S) {
  const p = paged(S, RUNNING, PER), n = S.picks.length;
  const rows = p.list.map(([id, icon]) => {
    const had = S.apps.includes(id), on = S.picks.includes(id);
    return '<button class="lrow' + (on ? ' sel' : '') + (had ? ' dim' : '') + '" data-pick="' + id + '" aria-pressed="' + on + '"' + (had ? ' disabled' : '') + '>' +
      '<span class="ck" aria-hidden="true">' + (on ? ic('check') : '') + '</span><span class="tile">' + ic(icon) + '</span><div class="lb"><b>' + dx(l.apps[id]) + '</b>' +
      (had ? tx(l, l.ui.added, 'small') : '') + '</div></button>';
  }).join('');
  return {html:tx(l, l.ui.appsPick, 'p', 'intro') + '<div class="llist">' + rows + '</div>', n:p.n, i:p.i, acts:btn('pri', 'addApps', 'plus', tx(l, l.ui.addN(n)), n > 0)};
}

// Email endings: up to MAIL_MAX, each with Remove; Add opens the typed line.
function emailsView(l, S) {
  const p = paged(S, S.mails, PER);
  const rows = p.list.map(m => '<div class="lrow"><span class="tile">' + ic('at-sign') + '</span><div class="lb"><b>' + dx(m) + '</b></div>' +
    '<button class="kc dng rm" data-rm="' + q(m) + '" aria-label="' + q(l.ui.remove + ': ' + m) + '">' + ic('trash-2') + tx(l, l.ui.remove) + '</button></div>').join('');
  return {html:tx(l, l.rows.emails[1], 'p', 'intro') + '<div class="llist">' + rows + '</div>', n:p.n, i:p.i, note:l.ui.mailsCount(S.mails.length, MAIL_MAX), icon:'at-sign',
    acts:btn('pri', 'toMail', 'plus', tx(l, l.ui.add), S.mails.length < MAIL_MAX)};
}

// The typed line: what the KeyXtend keyboard typed so far, its caret and, for an ending, its check.
const typedNow = S => { const list = TYPED[S.view === 'emailAdd' ? 'emailAdd' : S.line]; return list[S.typed % list.length]; };
const mailOk = (S, s) => MAIL_RE.test(s) && !S.mails.includes(s.toLowerCase());
function lineView(l, S) {
  const mail = S.view === 'emailAdd', s = typedNow(S), ok = !mail || mailOk(S, s), had = mail && S.mails.includes(s.toLowerCase());
  const named = s === '' || s === ' ' || s === '\n';
  const field = '<button class="fld" data-act="type" dir="ltr" aria-label="' + q(vtitle(l, S)) + '">' + (mail ? '<span class="pre">@</span>' : '') +
    (named ? tx(l, lineName(l, s), 'span', 'phd') : '<span>' + q(s) + '</span>') + '<span class="caret" aria-hidden="true"></span></button>';
  const check = mail ? '<div class="chkline ' + (ok ? 'ok' : 'bad') + '" role="status">' + ic(ok ? 'circle-check' : 'circle-alert') + tx(l, ok ? l.ui.mailOk : had ? l.ui.mailHave : l.ui.mailBad) + '</div>' : '';
  const hint = '<div class="hintline">' + ic('keyboard') + tx(l, mail ? l.ui.mailType : l.ui.lineType) + '</div>';
  return {html:'<div class="lineview">' + field + check + hint + '</div>', n:1, i:0,
    acts:btn('b2', 'back', 'x', tx(l, l.ui.cancel)) + btn('pri', 'commit', mail ? 'plus' : 'check', tx(l, mail ? l.ui.add : l.ui.save), ok)};
}

// Translate into: the strip as it will look, then the languages, the user's own first, five a page.
function translateView(l, S) {
  const p = paged(S, TLANGS, PER);
  const rows = p.list.map(([c, own]) => {
    const on = c === S.tr;
    return '<button class="lrow' + (on ? ' sel ring' : '') + '" role="radio" aria-checked="' + on + '" data-tr="' + c + '" aria-label="' + q(l.langs[c]) + '">' +
      '<span class="code">' + c.toUpperCase() + '</span><div class="lb"><b>' + dx(own) + '</b>' + tx(l, l.langs[c], 'small') + '</div>' +
      (OWN.includes(c) ? tx(l, l.ui.yours, 'span', 'own') : '') + (on ? '<span class="tick">' + ic('check') + '</span>' : '') + '</button>';
  }).join('');
  return Object.assign({html:band(l, S) + '<div class="llist" role="radiogroup" aria-label="' + q(l.views.translate) + '">' + rows + '</div>', n:p.n, i:p.i}, applies(l));
}
function band(l, S) {
  const keys = SEL_KEYS.map(([k, icon]) => '<span class="kc">' + ic(icon) + tx(l, l.shorts[k]) + (k === 'translate' ?
    '<span class="tbadge abs">' + S.tr.toUpperCase() + '</span><span class="tipb abs">' + tx(l, l.ui.tip(l.langs[S.tr])) + '</span>' : '') + '</span>').join('');
  return '<div class="band"><div class="lb">' + tx(l, l.ui.strip, 'b') + tx(l, l.rows.trInto[1], 'small') + '</div><div class="strip" aria-hidden="true">' + keys + '</div></div>';
}

// Features on or off: one switch each; a feature that waits says why and offers Try again.
function featuresView(l, S) {
  const p = paged(S, FEATURE_SW, PER);
  const rows = p.list.map(([id, icon]) => {
    const t = l.rows[id], wait = id === 'fVoice' && S.feats[id] && S.voice !== 'ok', run = S.voice === 'start';
    const said = wait ? '<span class="stat' + (run ? ' run' : '') + '" role="status">' + ic(run ? 'loader-circle' : 'circle-alert') + tx(l, run ? l.ui.starting : l.ui.waiting) + '</span>' : tx(l, t[1], 'small');
    const retry = wait && !run ? '<button class="kc b2 rst" data-act="retry">' + ic('rotate-ccw') + tx(l, l.ui.retry) + '</button>' : '';
    return '<div class="row" role="group" aria-label="' + q(t[0]) + '"><span class="tile">' + ic(icon) + '</span><div class="lb">' + tx(l, t[0], 'b') + said + '</div>' +
      '<div class="ctl">' + retry + sw(l, id, S.feats[id], '', t[0], 'data-feature') + '</div></div>';
  }).join('');
  return Object.assign({html:rows, n:p.n, i:p.i}, applies(l));
}

const MAIN_FN = {look:lookView, lang:langView, mouse:mouseView};
const VIEW_FN = {adv:rowsView, arrange:arrangeView, parts:partsView, apps:appsView, appsAdd:appsAddView, emails:emailsView, emailAdd:lineView,
  translate:translateView, features:featuresView, line:lineView};
