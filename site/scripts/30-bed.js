// The open book as it lies: two boards, the sheets on each side, the fold between them and the thumb notches.

const BED = {
  // How soon the paper rises from the fold when one side is thin, and how much later when both are thick.
  rise: [9, 21],
  // The low hump behind the fold, and how far the sheets fan out at the open edge.
  hump: 2.6,
  fan: [4, 7],
  // The least share of the block on either side, so that even the first page lies on some paper.
  least: 0.07,
  // How far a board reaches past the sheets, beside its square.
  cover: 9,
  // How much of the start side shows beside a page that lies alone.
  beside: 22,
  // The lower outer corners stand up a little, so a hand sees where to turn: how far in, and how high.
  corner: { reach: 74, high: 15 },
};

// The size of the open book with its boards, and how far its fold stands from the left.
const bedSize = () => {
  const half = LOOK.page.wide + LOOK.square + BED.cover;
  return { half, wide: half * 2, high: LOOK.page.high + LOOK.square * 2 };
};

// How the block is shared when `turned` of it, 0 to 1, lies on the start side. Before the first leaf the start side is
// the bare board.
function sides(turned) {
  const start = turned === 0 ? 0 : mix(BED.least, 1 - BED.least, turned);
  const even = 1 - Math.abs(start - 0.5) * 2;
  const of = (share) => ({
    thick: LOOK.block * share,
    rise: mix(BED.rise[0], BED.rise[1], even),
    fan: share === 0 ? 0 : mix(BED.fan[0], BED.fan[1], even),
  });
  return { start: of(start), end: of(1 - start) };
}

// The height of the top sheet, `out` units from the fold.
function sheetForm(out, { thick, rise }) {
  if (thick === 0) return LOOK.board + 0.6 * step(0, 6, out);
  const up = 1 - Math.exp(-((Math.max(0, out) / rise) ** 1.35));
  const hump = BED.hump * Math.exp(-(((out - rise * 3.4) / (rise * 2)) ** 2));
  return LOOK.board + 1.5 + (thick - 1.5) * up + hump * (0.3 + thick / LOOK.block);
}

// How far the desk is below a side's top sheet for the eye. Both sides' pages begin on the same row.
const liftOf = (side) => (LOOK.board + side.thick) * LOOK.lean;

// The heights and shades of a side along its width, for each column of the relief: `out` is the way from the fold.
function bedColumns(f, { fold, left, side, reach }) {
  const { page } = LOOK;
  const { half } = bedSize();
  const from = Math.round((left ? fold - reach : fold) * f.s);
  const count = Math.round(reach * f.s);
  const col = { from, count, out: new Float32Array(count), z: new Float32Array(count), shade: new Float32Array(count), kind: new Uint8Array(count) };
  for (let n = 0; n < count; n += 1) {
    const out = Math.abs((from + n + 0.5) / f.s - fold);
    const top = sheetForm(Math.min(out, page.wide), side);
    const past = out - page.wide;
    col.out[n] = out;
    // 1 is the page, 2 the fanned edges of the sheets, 3 the board.
    col.kind[n] = past <= 0 ? 1 : past <= side.fan ? 2 : 3;
    // Little light reaches the bottom of the fold.
    col.shade[n] = 1 - 0.62 * Math.exp(-((out / 3.4) ** 1.4));
    if (col.kind[n] === 1) col.z[n] = top;
    else if (col.kind[n] === 2) col.z[n] = LOOK.board + (top - LOOK.board) * (1 - past / side.fan);
    else col.z[n] = LOOK.board - 2 * (1 - step(0, 3, half - out));
  }
  return col;
}

// Fills one row of a side: `down` is the way from the page's head.
function bedRow(f, j, down, side, kit) {
  const { page, square } = LOOK;
  if (down < -square || down > page.high + square) return;
  const { s, w, z, a, r, g, b } = f;
  const { col, print, thick } = side;
  const { grain, cloth, paper, dye } = kit;
  const row = (j % PAPER.tile) * PAPER.tile;
  const weave = Math.round((j % cloth.h) * cloth.w);
  const onPage = down >= 0 && down <= page.high;
  const near = 2 * (1 - step(0, 3, Math.min(down + square, page.high + square - down)));
  const lift = BED.corner.high * (thick > 8 ? 1 : thick > 0 ? 0.6 : 0);
  const { reach } = BED.corner;
  for (let n = 0, i = j * w + col.from; n < col.count; n += 1, i += 1) {
    a[i] = 255;
    const kind = onPage ? col.kind[n] : 3;
    if (kind === 3) {
      const k = weave + (n % cloth.w);
      z[i] = Math.min(col.kind[n] === 3 ? col.z[n] : LOOK.board, LOOK.board - near) + cloth.thread[k] * 0.5;
      dyePoint(f, i, dye, cloth.thread[k], cloth.tone[k], 1);
      continue;
    }
    if (kind === 2) {
      const by = sheets(1 - (col.out[n] - page.wide) / side.fan, down, thick) * 0.94;
      z[i] = col.z[n];
      [r[i], g[i], b[i]] = [paper[0] * by, paper[1] * by, paper[2] * by];
      continue;
    }
    const up = col.out[n] - page.wide + down - page.high + reach;
    z[i] = up > 0 ? col.z[n] + lift * (up / reach) ** 2 : col.z[n];
    const by = grain[row + ((col.from + n) % PAPER.tile)] * col.shade[n];
    if (print) printPoint(f, i, print, n, Math.round(down * s), by);
    else [r[i], g[i], b[i]] = [paper[0] * by, paper[1] * by, paper[2] * by];
  }
}

// Gives the point `i` the colour a printed sheet has at its column `n` and row `j`.
function printPoint(f, i, print, n, j, by) {
  const k = clamp(j, 0, print.h - 1) * print.w + clamp(n - print.from, 0, print.w - 1);
  const colour = print.points[k];
  f.r[i] = LIGHTS[colour & 255] * by;
  f.g[i] = LIGHTS[(colour >> 8) & 255] * by;
  f.b[i] = LIGHTS[(colour >> 16) & 255] * by;
}
const LIGHTS = Float32Array.from({ length: 256 }, (_, n) => toLight(n / 255));

// The open book as a relief. `cuts` holds the notches seen on the start and the end side, `prints` a printed sheet for
// each side, if any.
function* bedRelief(look, s, { turned, rtl, evening, single, cuts, prints }) {
  const { around, square, page } = LOOK;
  const { high, half } = bedSize();
  const most = (LOOK.board + LOOK.block) * LOOK.lean;
  const reach = { start: single ? BED.beside : half, end: half };
  const f = relief(reach.start + reach.end + around.left + around.right, high + most + around.top + around.low, s);
  const fold = around.left + reach[rtl ? "end" : "start"];
  const both = sides(turned);
  const [coverWide, coverHigh] = closedSize();
  const kit = { paper: paperOf(look, evening), dye: dyeOf(look), grain: yield* grainOf(s), cloth: yield* clothOf(coverWide, coverHigh, s) };
  const list = ["start", "end"].map((name) => {
    const left = (name === "start") !== rtl;
    const side = both[name];
    const col = bedColumns(f, { fold, left, side, reach: reach[name] });
    const print = prints?.[name] ? { ...prints[name], from: left ? col.count - Math.round(page.wide * s) : 0 } : null;
    return Object.assign(side, { name, left, col, print, head: around.top + square + liftOf(side), cuts: cuts[name] });
  });
  yield* inRows(f.h, (from, to) => {
    for (let j = from; j < to; j += 1) for (const side of list) bedRow(f, j, (j + 0.5) / s - side.head, side, kit);
  });
  for (const side of list) {
    const edge = fold + (side.left ? -1 : 1) * page.wide;
    for (const cut of side.cuts) {
      yield* cutNotch(f, look, cut, { edge, head: side.head, right: !side.left, thick: side.thick, fan: side.fan, paper: kit.paper });
      yield;
    }
  }
  return { f, fold, list, kit };
}

// What the front of the open book shows at height z: the board's cloth, and over it the sheets as they bend.
function bedWall({ f, fold, list, kit }, lamp, glow) {
  const { board } = LOOK;
  const here = glow(fold, LOOK.around.top + LOOK.page.high);
  const tint = lamp.sky.map((v, c) => mix(v, lamp.tint[c], 0.35) * here);
  const cloth = clothSide(kit.dye, 0.5, tint);
  const lay = (by) => inked(kit.paper[0] * by * tint[0], kit.paper[1] * by * tint[1], kit.paper[2] * by * tint[2]);
  return (n, j, z, i) => {
    const x = (n + 0.5) / f.s - fold;
    if (z < board || f.z[i] < board + 1) return cloth;
    const side = list.find((one) => one.left === x < 0);
    const flat = sheetForm(Math.abs(x), side);
    // Under a corner that stands up there is only shade.
    if (z > flat + 0.6) return lay(mix(0.5, 0.24, clamp((f.z[i] - flat) / 6)));
    const part = (z - board) / Math.max(1, Math.min(f.z[i], flat) - board);
    const under = 0.42 + 0.3 * step(0, 0.5, part);
    return lay(under * sheets(part, n / f.s, side.thick) * mix(0.55, 1, step(0, 26, Math.abs(x))));
  };
}

// The open book: its picture with its shadow, the shadow alone, its ribbon, and where the fold and the page's head stand in the first two.
function* openBook(look, s, options) {
  const { evening, rtl, glow } = options;
  const lamp = evening ? LOOK.evening : LOOK.day;
  const made = yield* bedRelief(look, s, options);
  const { f, fold, list } = made;
  const top = yield* lightUp(f, lamp, { reaches: [[3, 0.2], [14, 0.26]], samples: 16, soft: 0.5, glow });
  const shade = yield* shadow(f, lamp);
  const book = yield* draw(f, top, { wall: bedWall(made, lamp, glow), shade });
  const head = LOOK.around.top + LOOK.square;
  const ribbon = yield* openRibbon(s, look, evening, { fold, head, drop: liftOf(list[1]) + LOOK.square, way: rtl ? -1 : 1, glow });
  return { book, shade, ribbon, fold, head, s };
}
