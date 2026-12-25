// Draws a bending sheet, point by point: each row of the picture crosses every line of the bend once, and between two
// lines runs evenly over the page. It needs no graphics card, and no copy of the page's words.

const PAGE = {
  // How many sizes of a page are kept: the picture, and copies half, a quarter and an eighth as wide for where the sheet
  // is seen from its edge.
  sizes: 4,
  // The picture is this much taller than it shows, so that no rows need mixing.
  tall: 2,
};

// A page's picture as points, all sizes in one long list: `base` says where each begins and `wide` how wide it is.
function* leafPage(picture) {
  const { width, height } = picture;
  const wide = Array.from({ length: PAGE.sizes }, (_, n) => width >> n);
  const base = wide.map((_, n) => wide.slice(0, n).reduce((sum, w) => sum + w * height, 0));
  const points = new Int32Array(base[PAGE.sizes - 1] + wide[PAGE.sizes - 1] * height);
  const pen = picture.getContext("2d");
  yield* inRows(height, (from, to) => {
    points.set(new Int32Array(pen.getImageData(0, from, width, to - from).data.buffer), from * width);
  }, 384);
  for (let n = 1; n < PAGE.sizes; n += 1) {
    yield* inRows(height, (from, to) => halve(points, base[n - 1], wide[n - 1], base[n], wide[n], from, to), 256);
  }
  return { points, wide, base, high: height };
}

// Makes the rows `from` to `to` of a page half as wide.
function halve(points, base, wide, into, half, from, to) {
  for (let y = from, i = into + from * half; y < to; y += 1) {
    for (let x = 0, k = base + y * wide; x < half; x += 1, i += 1, k += 2) {
      const [p, q] = [points[k], points[k + 1]];
      // The mean of two colours, without a carry from one part into the next.
      points[i] = (p & q) + (((p ^ q) & 0xfefefefe) >>> 1);
    }
  }
}

// Lays a colour that covers `share` of 255 over the point `o`.
function layOver(out, o, colour, share) {
  const under = ((out[o] >>> 24) * (255 - share)) / 255;
  const solid = under + share;
  if (solid > 0) out[o] = (Math.round(solid) << 24) | between(out[o], colour, Math.round((share / solid) * 256));
}

// The light `lit` of 256 on a colour: under 256 it darkens, over it a sheen lies on it.
const litBy = (colour, lit) => (lit <= 256 ? redBlue(0, colour, lit) | green(0, colour, lit) : between(colour, 0xffffff, lit - 256));

// A run that lies wholly on the page: from `u`, `v` and the light `lit`, each grows by its own step from point to point.
// It mixes the points beside each place by itself, as calls in here would double the time.
function solidRun(out, o, end, points, base, w, u, v, lit, du, dv, dlit) {
  for (; o < end; o += 1) {
    const i = (base + Math.imul(v >> 16, w) + (u >> 16)) | 0;
    const light = lit >> 8;
    const under = light < 256 ? light : 256;
    const wb = Math.imul((u >> 8) & 255, under) >> 8;
    const wa = under - wb;
    const a = points[i];
    const b = points[i + 1];
    const rb = (Math.imul(a & 0xff00ff, wa) + Math.imul(b & 0xff00ff, wb)) >>> 8;
    const g = (Math.imul((a >> 8) & 255, wa) + Math.imul((b >> 8) & 255, wb)) & 0xff00;
    const colour = (rb & 0xff00ff) | g;
    out[o] = 0xff000000 | (light > 256 ? between(colour, 0xffffff, light - 256) : colour);
    u = (u + du) | 0;
    v = (v + dv) | 0;
    lit = (lit + dlit) | 0;
  }
}

// A run that lies on the page but may cross a cut-out: as above, only what is not there lets through what is below.
function cutRun(out, o, end, points, base, w, u, v, lit, du, dv, dlit) {
  for (; o < end; o += 1) {
    const i = (base + Math.imul(v >> 16, w) + (u >> 16)) | 0;
    const a = points[i];
    const b = points[i + 1];
    const both = a & b & 0xff000000;
    if (both === -0x1000000) {
      out[o] = 0xff000000 | litBy(between(a, b, (u >> 8) & 255), lit >> 8);
    } else if (((a | b) & 0xff000000) !== 0) {
      const across = (u >> 8) & 255;
      layOver(out, o, litBy(between(a, b, across), lit >> 8), ((a >>> 24) * (256 - across) + (b >>> 24) * across) >> 8);
    }
    u = (u + du) | 0;
    v = (v + dv) | 0;
    lit = (lit + dlit) | 0;
  }
}

// A run at the page's edge or over a cut-out: each point is only as solid as the page is there. `share` is how much of
// the points the sheet covers, `n` the page's size and `size` how much narrower that is.
function softRun(out, o, end, page, n, u, v, lit, du, dv, dlit, share) {
  const { points, high } = page;
  const base = page.base[n];
  const w = page.wide[n];
  const size = 1 << n;
  for (; o < end; o += 1) {
    // How much of the point is on the page, from its middle to the nearest edge.
    const x = (u / 65536 + 0.5) * size;
    const y = v / 65536;
    const there = Math.min(1, x + 0.5, page.wide[0] - x + 0.5, y / PAGE.tall + 0.5, (high - y) / PAGE.tall + 0.5) * share;
    if (there > 0) {
      const col = clamp(u >> 16, 0, w - 2);
      const i = base + clamp(v >> 16, 0, high - 1) * w + col;
      const across = clamp((u >> 8) - col * 256, 0, 256);
      const [a, b] = [points[i], points[i + 1]];
      const solid = (((a >>> 24) * (256 - across) + (b >>> 24) * across) / 256) * there;
      if (solid > 0) layOver(out, o, litBy(between(a, b, across), lit >> 8), solid);
    }
    u = (u + du) | 0;
    v = (v + dv) | 0;
    lit = (lit + dlit) | 0;
  }
}

// Where each line of the bend crosses the row `m` units from the page's middle: the picture's column, and the page's
// column and row there.
function crossLines(bend, m, kit, at) {
  const { x, y, z, dx, dy, dz, u, v, du, dv, last } = bend;
  const { s, lens, lean } = kit;
  const half = kit.high / 2;
  const wide = kit.way * s;
  const far = 1 / lens;
  for (let k = 0; k <= last; k += 1) {
    const reach = (m * (1 - z[k] * far) - y[k] + half + lean * z[k]) / (dy[k] - lean * dz[k] + m * dz[k] * far);
    at.x[k] = kit.middle + (wide * (x[k] + reach * dx[k])) / (1 - (z[k] + reach * dz[k]) * far);
    at.u[k] = (u[k] + reach * du[k]) * s;
    at.v[k] = (v[k] + reach * dv[k]) * s * PAGE.tall;
  }
}

// Whether the sheet turns away from the eye at the line `k`, an end of the run `n`, or ends there. The fold is no such
// place, as there the sheet goes on under the other pages.
function isRim(x, k, n, last) {
  if (k === 0) return false;
  if (k === last) return true;
  const next = k === n ? n + 1 : n - 1;
  return x[next] > x[next - 1] !== x[n] > x[n - 1];
}

// Draws the runs of one side on one row, those that look up. `face` is the side: its page, its light, whether its fold is
// on the page's right, and from which column on it may have holes.
function drawRuns(out, start, count, at, last, face) {
  const { page, flip, grows } = face;
  const { x, u, v } = at;
  const wide = page.wide[0];
  for (let k = 1; k <= last; k += 1) {
    if (x[k] > x[k - 1] !== grows || x[k] === x[k - 1]) continue;
    // From the run's left end `a` to its right end `b`.
    const a = grows ? k - 1 : k;
    const b = grows ? k : k - 1;
    if (x[b] <= 0 || x[a] >= count) continue;
    const ua = flip ? wide - u[a] : u[a];
    const ub = flip ? wide - u[b] : u[b];
    if ((ua < 0 && ub < 0) || (ua > wide && ub > wide) || (v[a] < 0 && v[b] < 0) || (v[a] > page.high && v[b] > page.high)) continue;
    drawRun(out, start, count, at, face, a, b, ua, ub, isRim(x, a, k, last), isRim(x, b, k, last), last);
  }
}

// Draws the run from the line `a` to the line `b`, where the page's columns are `ua` and `ub`; `left` and `right` say
// whether the sheet turns away there.
function drawRun(out, start, count, at, face, a, b, ua, ub, left, right, last) {
  const { page, lit, back } = face;
  const from = at.x[a];
  const to = at.x[b];
  const long = to - from;
  const slope = Math.abs(ub - ua) / long;
  const n = slope < 1.5 ? 0 : slope < 3 ? 1 : slope < 6 ? 2 : 3;
  const du = ((ub - ua) / long / (1 << n)) * 65536;
  const dv = ((at.v[b] - at.v[a]) / long) * 65536;
  const dlit = ((lit[b] - lit[a]) / long) * 65536;
  // A rim covers only a part of its last point; where both sides meet there, the later one draws it.
  const first = left ? Math.ceil(from) : Math.ceil(from - 0.5);
  const end = right ? Math.floor(to) : Math.ceil(to - 0.5);
  const begin = first < 0 ? 0 : first;
  const stop = end > count ? count : end;
  const into = begin + 0.5 - from;
  const u = ((ua / (1 << n) - 0.5) * 65536 + du * into) | 0;
  const v = (at.v[a] * 65536 + dv * into) | 0;
  const shine = (lit[a] * 65536 + dlit * into) | 0;
  if (stop > begin) {
    const safe = safePart(page, n, begin, stop, from, long, ua, ub, at.v[a], at.v[b]);
    fillRun(out, start, begin, stop, face, n, u, v, shine, du, dv, dlit, safe);
  }
  if (left && first > 0 && first <= count && (back || a === last)) softRun(out, start + first - 1, start + first, page, n, u, v, shine, 0, 0, 0, first - from);
  if (right && end >= 0 && end < count && (back || b === last)) {
    const hop = end - begin;
    softRun(out, start + end, start + end + 1, page, n, (u + du * hop) | 0, (v + dv * hop) | 0, shine, 0, 0, 0, to - end);
  }
}

// The part of a run that is well inside its page, as its first point and the one after its last. Only the few points next
// to the page's edge need the slow way; the row may cross that edge.
function safePart(page, n, begin, stop, from, long, ua, ub, va, vb) {
  const wide = page.wide[0];
  const edge = 2 << n;
  if (Math.min(va, vb) <= 4 || page.high - Math.max(va, vb) <= 4) return SAFE.set(begin, begin);
  if (Math.min(ua, ub) > edge && wide - Math.max(ua, ub) > edge) return SAFE.set(begin, stop);
  const p = (edge - ua) / (ub - ua);
  const q = (wide - edge - ua) / (ub - ua);
  const one = clamp(Math.ceil(from + long * Math.min(p, q)), begin, stop);
  return SAFE.set(one, clamp(Math.floor(from + long * Math.max(p, q)), one, stop));
}
// One such part at a time, so that a picture makes no garbage.
const SAFE = {
  one: 0,
  two: 0,
  set(one, two) {
    this.one = one;
    this.two = two;
    return this;
  },
};

// Fills the points `begin` to `stop` of a run: its inside the quick way and its ends, where the page may end, the slow one.
function fillRun(out, start, begin, stop, { page, holes, flip }, n, u, v, shine, du, dv, dlit, { one, two }) {
  const hop = one - begin;
  const past = two - begin;
  if (hop > 0) softRun(out, start + begin, start + one, page, n, u, v, shine, du | 0, dv | 0, dlit | 0, 1);
  if (two > one) {
    // The columns at both ends, in the page's full size, say whether the run comes near a cut-out.
    const size = (1 << n) / 65536;
    const p = (u + du * hop) * size;
    const q = (u + du * past) * size;
    const holed = holes !== null && (flip ? Math.min(p, q) < page.wide[0] - holes + 8 : Math.max(p, q) > holes - 8);
    const run = holed ? cutRun : solidRun;
    run(out, start + one, start + two, page.points, page.base[n], page.wide[n], (u + du * hop) | 0, (v + dv * hop) | 0, (shine + dlit * hop) | 0, du | 0, dv | 0, dlit | 0);
  }
  if (stop > two) softRun(out, start + two, start + stop, page, n, (u + du * past) | 0, (v + dv * past) | 0, (shine + dlit * past) | 0, du | 0, dv | 0, dlit | 0, 1);
}

// Room for one row's crossings.
const CROSS = { x: new Float64Array(96), u: new Float64Array(96), v: new Float64Array(96) };

// Draws a bending form with its sides `faces` and its shadow into `image`; `kit` says how it lies in the picture: `s`
// points make a unit, the fold is at the column `middle`, the page's head at the row `top`, and `way` is 1 when it turns
// from the right to the left.
function drawBend(image, forms, cast, kit) {
  const { width: count, height: rows } = image;
  const out = new Int32Array(image.data.buffer);
  for (let j = 0; j < rows; j += 1) {
    layCast(out, j, count, kit.s, cast);
    const m = (j + 0.5 - kit.top) / kit.s - kit.high / 2;
    for (const { bend, faces } of forms) {
      crossLines(bend, m, kit, CROSS);
      for (const face of faces) drawRuns(out, j * count, count, CROSS, bend.last, face);
    }
  }
}

// Draws the turning leaf at the moment `t` of its turn. `pages` are its first and its back side as `leafPage` makes them.
function drawLeaf(image, pages, t, { s, way, lamp, middle, top, holes }) {
  const { wide, high } = LOOK.page;
  const kit = { s, way, middle, top, high, lens: LEAF.lens, lean: LEAF.lean };
  const bend = leafBend(t, LOOK.page);
  const seenBy = way < 0 ? mirrored(lamp) : lamp;
  const lit = bendLight(bend, seenBy);
  const cast = castGrid(bend, seenBy, { left: -middle / s, top: -top / s, wide: image.width / s, high: image.height / s, way });
  const cut = holes ? (wide - LOOK.notch.deep - LOOK.notch.slope) * s : null;
  const face = (n) => ({ page: pages[n], lit: lit[n], back: n === 1, grows: (n === 0) === (way > 0), flip: (n === 1) === (way > 0), holes: cut });
  // The back lies over the front where the leaf curls over, so it is drawn after it.
  drawBend(image, [{ bend, faces: [face(0), face(1)] }], cast, kit);
}
