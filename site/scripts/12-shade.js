// Lights a relief and draws it on a canvas. Colours are whole numbers here, as a picture holds them: how solid the point
// is, then blue, green and red.

const make = (name, type = "div") => Object.assign(document.createElement(type), { className: name });
const canvasOf = (w, h) => Object.assign(document.createElement("canvas"), { width: w, height: h });

// Names a canvas for the style, and hides it from those who listen, as it holds no words of its own.
function seenOnly(canvas, name = "") {
  canvas.className = name;
  canvas.setAttribute("aria-hidden", "true");
  return canvas;
}

// Light from 0 to 1 as a colour of the picture.
const lights = (v) => SCREEN[v <= 0 ? 0 : v >= 1 ? 4096 : (v * 4096) | 0];
const inked = (r, g, b) => 0xff000000 | (lights(b) << 16) | (lights(g) << 8) | lights(r);

// Part of the way from the colour `a` to the colour `b`, `part` of 256: red and blue together, then green.
const redBlue = (a, b, part) => ((Math.imul(a & 0xff00ff, 256 - part) + Math.imul(b & 0xff00ff, part)) >>> 8) & 0xff00ff;
const green = (a, b, part) => ((Math.imul(a & 0xff00, 256 - part) + Math.imul(b & 0xff00, part)) >>> 8) & 0xff00;
const between = (a, b, part) => redBlue(a, b, part) | green(a, b, part);

// The light on each of a relief's coarse squares: the lamp's own and the room's, with the lamp's distance in both.
function* lightGrid(f, lamp, { reaches, samples, soft, by, glow }) {
  const low = coarse(f.z, f.w, f.h, by);
  yield;
  const s = f.s / by;
  const lit = yield* seen(low, s, lamp, samples, soft);
  const open = yield* openness(low, s, reaches);
  for (let j = 0, i = 0; j < low.h; j += 1) {
    for (let n = 0; n < low.w; n += 1, i += 1) {
      const here = glow((n + 0.5) / s, (j + 0.5) / s);
      lit[i] *= here;
      open[i] *= here;
    }
  }
  return { lit, open, w: low.w, h: low.h, by };
}

// Where each of `count` points stands between its two squares: the first one, and the share of the second.
function squares(count, by, last) {
  const [at, part] = [new Int32Array(count), new Float32Array(count)];
  for (let n = 0; n < count; n += 1) {
    const x = clamp((n + 0.5) / by - 0.5, 0, last - 1.001);
    at[n] = Math.floor(x);
    part[n] = x - at[n];
  }
  return { at, part };
}

// The way to the lamp and what follows from it, once for a whole picture.
function lampKit(lamp) {
  const size = Math.hypot(...lamp.from);
  const [lx, ly, lz] = lamp.from.map((v) => v / size);
  return { lx, ly, lz, key: lamp.key / lz, sky: 1 - lamp.key, half: Math.hypot(lx, ly, lz + 1), lamp };
}

// Lights the rows `from` to `to` of the relief `f` into `top`; `fine` are its heights with their finest detail.
function shadeRows(f, fine, top, grid, across, down, kit, from, to) {
  const { w, h, s, a, r, g, b, shine } = f;
  const { lx, ly, lz, key, sky, half } = kit;
  const { tint, sky: air } = kit.lamp;
  const { at, part } = across;
  for (let j = from; j < to; j += 1) {
    const upper = down.at[j] * grid.w;
    const lower = Math.min(down.at[j] + 1, grid.h - 1) * grid.w;
    const v = down.part[j];
    const below = j < h - 1 ? w : 0;
    for (let n = 0, i = j * w; n < w; n += 1, i += 1) {
      if (a[i] === 0) continue;
      const dx = n < w - 1 ? (fine[i + 1] - fine[i]) * s : 0;
      const dy = (fine[i + below] - fine[i]) * s;
      const up = 1 / Math.sqrt(dx * dx + dy * dy + 1);
      const p = at[n];
      const q = p + 1 < grid.w ? p + 1 : p;
      const t = part[n];
      const one = (grid.lit[upper + p] * (1 - t) + grid.lit[upper + q] * t) * (1 - v) + (grid.lit[lower + p] * (1 - t) + grid.lit[lower + q] * t) * v;
      const two = (grid.open[upper + p] * (1 - t) + grid.open[upper + q] * t) * (1 - v) + (grid.open[lower + p] * (1 - t) + grid.open[lower + q] * t) * v;
      const lean = -dx * lx - dy * ly;
      const facing = (lean + lz) * up;
      const direct = facing > 0 ? key * one * facing : 0;
      const room = sky * two * (0.62 + 0.38 * up);
      let gloss = 0;
      if (shine[i] > 0) {
        const mirror = ((lean + lz + 1) * up) / half;
        if (mirror > 0.8) {
          const m4 = mirror * mirror * mirror * mirror;
          const m16 = m4 * m4 * m4 * m4;
          gloss = shine[i] * one * m16 * m16 * m4;
        }
      }
      const red = r[i] * (direct * tint[0] + room * air[0]) + gloss * tint[0];
      const mid = g[i] * (direct * tint[1] + room * air[1]) + gloss * tint[1];
      const blue = b[i] * (direct * tint[2] + room * air[2]) + gloss * tint[2];
      top[i] = 0xff000000 | (SCREEN[blue >= 1 ? 4096 : (blue * 4096) | 0] << 16) | (SCREEN[mid >= 1 ? 4096 : (mid * 4096) | 0] << 8) | SCREEN[red >= 1 ? 4096 : (red * 4096) | 0];
    }
  }
}

// The colour each point of the relief shows. A flat white point in full light is white.
function* lightUp(f, lamp, options = {}) {
  const { reaches = [[2, 0.3], [9, 0.45]], samples = 14, soft = 0.4, fine = f.z, glow = () => 1 } = options;
  // Half a unit is fine enough for a shadow. A grid that is there already holds the shadows of other things too.
  const by = Math.max(2, Math.round(f.s * 2));
  const grid = options.grid ?? (yield* lightGrid(f, lamp, { reaches, samples, soft, by, glow }));
  const top = new Int32Array(f.w * f.h);
  const [across, down] = [squares(f.w, grid.by, grid.w), squares(f.h, grid.by, grid.h)];
  const kit = lampKit(lamp);
  yield* inRows(f.h, (from, to) => shadeRows(f, fine, top, grid, across, down, kit, from, to));
  return top;
}

// What a white sheet lying flat in the lamp's light sends back.
const flatLight = (lamp) => lamp.tint.map((v, c) => v * lamp.key + lamp.sky[c] * (1 - lamp.key));

// Lets `colour` cover `part` of 256 of the picture's point `o`, beside what covers it already. It rounds up, so that the
// parts of a solid point make a solid one.
function cover(out, o, colour, part) {
  const old = out[o];
  const there = old >>> 24;
  const more = ((colour >>> 24) * part + 255) >> 8;
  if (there === 0) out[o] = (more << 24) | (colour & 0xffffff);
  else out[o] = (Math.min(255, there + more) << 24) | between(old, colour, part);
}

// Draws the rows from `last` up to `first` of a relief, front ones first, so that what stands before hides what is
// behind. `edge` keeps for each column how far up it is filled.
function drawRows(f, top, view, first, last) {
  const { w, z, a } = f;
  const { out, edge, up, k, wall } = view;
  for (let j = last - 1; j >= first; j -= 1) {
    for (let n = 0, i = j * w; n < w; n += 1, i += 1) {
      if (a[i] === 0) continue;
      const at = j + up - z[i] * k;
      // Before a thing begins there is its foot on the ground.
      let low = edge[n] < 0 ? j + up + 1 : edge[n];
      if (at >= low) continue;
      edge[n] = at;
      const colour = a[i] === 255 ? top[i] : (a[i] << 24) | (top[i] & 0xffffff);
      if (low - at > 1.6) low = side(view, w, n, j, i, at + 1, low, z[i], a[i], colour, wall);
      let q = Math.floor(low);
      let o = q * w + n;
      const full = Math.ceil(at);
      if (low > q) cover(out, o, colour, ((low - Math.max(q, at)) * 256) | 0);
      for (q -= 1, o -= w; q >= full; q -= 1, o -= w) out[o] = colour;
      if (q >= 0 && q + 1 > at && at > q) cover(out, o, colour, ((q + 1 - at) * 256) | 0);
    }
  }
}

// Fills a column's front side between `from` and `to` with what `wall` shows at each height, or with the top's own
// colour when there is none. Gives where the top goes on.
function side({ out, k }, w, n, j, i, from, to, z, there, colour, wall) {
  for (let q = Math.ceil(to) - 1; q >= Math.floor(from); q -= 1) {
    const high = Math.min(to, q + 1) - Math.max(from, q);
    const shown = wall ? wall(n, j, z - (q + 0.5 - from) / k, i) : colour;
    if (shown === 0) continue;
    const solid = there === 255 ? shown : (there << 24) | (shown & 0xffffff);
    if (high > 0.996) out[q * w + n] = solid;
    else cover(out, q * w + n, solid, (high * 256) | 0);
  }
  return from;
}

// Draws the lit relief as seen a little from the front, `rise` units higher for its height and over its shadow `shade`.
// `wall(n, j, z, i)` gives the colour a front side shows at height z.
function* draw(f, top, { lean = LOOK.lean, rise = 0, wall = null, shade = null } = {}) {
  const { w, h, s } = f;
  const up = Math.round(rise * s);
  const image = new ImageData(w, h + up);
  const view = { out: new Int32Array(image.data.buffer), edge: new Float32Array(w).fill(-1), up, k: lean * s, wall };
  yield* inRows(h, (from, to) => drawRows(f, top, view, h - to, h - from));
  if (shade) yield* inRows(h + up, (from, to) => layUnder(view.out, w, shade, from, to), 64);
  const canvas = canvasOf(w, h + up);
  canvas.getContext("2d").putImageData(image, 0, 0);
  return canvas;
}

// The shadow a relief throws on the desk around it, as black that lets the desk through. It is soft, so it is a small
// picture, to be drawn `by` times larger.
function* shadow(f, lamp, { depth = 0.86, reaches = [[4, 0.55], [18, 0.4]], ink = [22, 13, 6], samples = 28 } = {}) {
  const by = Math.max(2, Math.round(f.s * 3));
  const low = coarse(f.z, f.w, f.h, by);
  yield;
  const s = f.s / by;
  const lit = yield* seen(low, s, lamp, samples, 0.8);
  const open = yield* openness(low, s, reaches);
  const image = new ImageData(low.w, low.h);
  const colour = (ink[2] << 16) | (ink[1] << 8) | ink[0];
  const out = new Int32Array(image.data.buffer);
  for (let i = 0; i < out.length; i += 1) {
    const left = lamp.key * lit[i] + (1 - lamp.key) * open[i];
    out[i] = (((255 - lights(left)) * depth) << 24) | colour;
  }
  const picture = canvasOf(low.w, low.h);
  picture.getContext("2d").putImageData(image, 0, 0);
  return { picture, by, points: out, w: low.w, h: low.h };
}

// Lays the shadow `shade` under the rows `from` to `to` of a picture `w` points wide, where it is not solid.
function layUnder(out, w, { points, by, w: wide, h: high }, from, to) {
  const { at, part } = squares(w, by, wide);
  const ink = points[0] & 0xffffff;
  for (let j = from; j < to; j += 1) {
    const y = clamp((j + 0.5) / by - 0.5, 0, high - 1.001);
    const v = y - Math.floor(y);
    const row = Math.floor(y) * wide;
    for (let n = 0, i = j * w; n < w; n += 1, i += 1) {
      const there = out[i] >>> 24;
      if (there === 255) continue;
      const k = row + at[n];
      const t = part[n];
      const up = (points[k] >>> 24) * (1 - t) + (points[k + 1] >>> 24) * t;
      const down = (points[k + wide] >>> 24) * (1 - t) + (points[k + wide + 1] >>> 24) * t;
      const dark = up + (down - up) * v;
      if (there === 0) out[i] = (dark << 24) | ink;
      else {
        const solid = there + (dark * (255 - there)) / 255;
        out[i] = (solid << 24) | between(ink, out[i], (there / solid) * 256);
      }
    }
  }
}

// Draws a small shadow at its true size.
function laySoft(pen, { picture, by }, x, y) {
  pen.imageSmoothingQuality = "medium";
  pen.drawImage(picture, x, y, picture.width * by, picture.height * by);
}
