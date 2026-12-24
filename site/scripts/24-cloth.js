// The book's cloth: a plain weave of dyed linen thread, and the icon as it is pressed into it.

const CLOTH = {
  // A thread's width, how high it stands, how uneven it runs, and how much the colour of threads differs.
  thread: 2.75,
  high: 0.8,
  uneven: 0.8,
  differ: 0.27,
};

// The weave of a piece of `wide`×`high` units: for each point how high its thread stands, 0 to 1, and how light it is.
const clothOf = (wide, high, s) => kept(`cloth ${wide} ${high} ${s}`, function* () {
  const w = Math.round(wide * s);
  const h = Math.round(high * s);
  // The lists come first, as in a relief.
  const map = { thread: new Float32Array(w * h), tone: new Float32Array(w * h), w, h };
  const rows = {
    u: new Float32Array(w),
    v: new Float32Array(w),
    up: new Float32Array(Math.ceil(wide / CLOTH.thread) + 4),
    across: [new Float32Array(w), new Float32Array(w)],
    of: [NaN, NaN],
  };
  yield* inRows(h, (from, to) => {
    for (let j = from; j < to; j += 1) weaveRow(map, j, s, rows);
  });
  return map;
});

// The share of a linen thread that swells here and there, along thread `n` of those that run across.
function swellAcross(rows, n, w, s) {
  const slot = n & 1;
  if (rows.of[slot] !== n) {
    const row = rows.across[slot].fill(0.5);
    addNoise(row, w, 0, 0.018 / s, n * 5.17, 1);
    for (let k = 0; k < w; k += 1) row[k] = step(0.62, 0.95, row[k]);
    rows.of[slot] = n;
  }
  return rows.across[slot];
}

// One row of the weave.
function weaveRow({ w, thread, tone }, j, s, rows) {
  const { u, v, up } = rows;
  const y = (j + 0.5) / s;
  const by = 1 / (CLOTH.thread * s);
  u.fill(1);
  v.fill(y / CLOTH.thread + 1);
  addNoise(u, w, 0, 0.012 / s, y * 0.16, CLOTH.uneven);
  addNoise(v, w, 0, 0.16 / s, y * 0.012 + 40, CLOTH.uneven);
  for (let i = 0; i < up.length; i += 1) up[i] = step(0.66, 0.95, noise(i * 7.31, y * 0.022));
  const { at, many } = NOISE;
  for (let n = 0, i = j * w; n < w; n += 1, i += 1) {
    const a = u[n] + (n + 0.5) * by;
    const b = v[n];
    const col = a | 0;
    const row = b | 0;
    const across = a - col - 0.5;
    const down = b - row - 0.5;
    const over = ((col + row) & 1) === 1;
    const swollen = swellAcross(rows, row, w, s)[n];
    const p = across * (2.05 - 0.4 * up[col]);
    const q = down * (2.05 - 0.5 * swollen);
    const upright = p * p < 1 ? Math.sqrt(1 - p * p) * (over ? 1 : 0.55) * (1 - 0.8 * down * down) : 0;
    const level = q * q < 1 ? Math.sqrt(1 - q * q) * (over ? 0.55 : 1) * (1 - 0.8 * across * across) : 0;
    const first = upright > level;
    const shade = first ? at[(col * 613 + 5) & many] + 0.16 * up[col] : at[(row * 911 + 11) & many] + 0.24 * swollen;
    thread[i] = first ? upright : level;
    tone[i] = 1 + (shade - 0.5) * CLOTH.differ;
  }
}

// The dye: threads' tops take it less well, so the cloth is never one flat colour.
function dyeOf(look) {
  const deep = light(look.icon.xFront);
  return { dye: light(look.icon.xSide).map((v, c) => mix(v, deep[c], 0.66)), bare: light(look.icon.xCatch) };
}

// Dyes the point `i` of the relief `f`: its thread stands `thread` high and is `tone` light; `worn` is about 1.
function dyePoint(f, i, { dye, bare }, thread, tone, worn) {
  const by = tone * (0.42 + 0.78 * thread) * worn;
  const over = tone <= 1.02 ? 0 : tone >= 1.3 ? 1 : (tone - 1.02) / 0.28;
  const pale = 0.08 * over * thread + 0.016;
  f.r[i] = (dye[0] + (bare[0] - dye[0]) * pale) * by;
  f.g[i] = (dye[1] + (bare[1] - dye[1]) * pale) * by;
  f.b[i] = (dye[2] + (bare[2] - dye[2]) * pale) * by;
}

// The cloth as a front side shows it, `by` light: its colour in the picture.
function clothSide({ dye, bare }, by, tint) {
  const lit = dye.map((v, c) => mix(v, bare[c], 0.016) * (0.42 + 0.78 * 0.75) * by * tint[c]);
  return inked(...lit);
}

// The heights the icon is pressed to, by the colour of its parts: the K's face stands, its sides and letters sink. With
// each goes its share of foil, and how much the pressed cloth darkens, as leather does under a hot tool.
function stampLevels(icon) {
  const parts = [
    ["kSide", -3.4, 0.5, 0], ["kFront", -4.4, 0.5, 0], ["kTop", -1.1, 1, 0], ["kCatch", -1.1, 1, 0], ["kInk", -2.6, 0, 0],
    ["xSide", -3.4, 0, 0.42], ["xFront", -4.4, 0, 0.55], ["xTop", -0.8, 0, 0], ["xCatch", -0.8, 0, 0], ["xInk", -2.4, 1, 0],
  ];
  return parts.map(([part, ...level]) => [[1, 3, 5].map((at) => parseInt(icon[part].slice(at, at + 2), 16)), ...level]);
}

// The icon's picture, `size` units wide, as heights, foil and darker cloth.
const stampOf = (look, size, s) => kept(`stamp ${size} ${s}`, function* () {
  const w = Math.round(size * s);
  const pen = canvasOf(w, w).getContext("2d", { willReadFrequently: true });
  pen.drawImage(look.picture, 0, 0, w, w);
  const { data } = pen.getImageData(0, 0, w, w);
  const levels = stampLevels(look.icon);
  const [z, foil, deep] = [new Float32Array(w * w), new Float32Array(w * w), new Float32Array(w * w)];
  let [last, best] = [NaN, levels[0]];
  for (let i = 0, k = 0; i < z.length; i += 1, k += 4) {
    const there = data[k + 3] / 255;
    if (there < 0.02) continue;
    const colour = (data[k] << 16) | (data[k + 1] << 8) | data[k + 2];
    if (colour !== last) {
      const far = ([rgb]) => (rgb[0] - data[k]) ** 2 + (rgb[1] - data[k + 1]) ** 2 + (rgb[2] - data[k + 2]) ** 2;
      best = levels.reduce((a, b) => (far(b) < far(a) ? b : a));
      last = colour;
    }
    z[i] = best[1] * there;
    foil[i] = best[2] * there;
    deep[i] = best[3] * there;
  }
  yield;
  return { w, z: blur(z, w, w, Math.max(1, Math.round(0.55 * s))), foil, deep };
});

// What `write` draws on a picture of w×h points: how much of it each point holds, 0 to 1.
function printed(w, h, write) {
  const pen = canvasOf(w, h).getContext("2d", { willReadFrequently: true });
  write(pen);
  const { data } = pen.getImageData(0, 0, w, h);
  const out = new Float32Array(w * h);
  for (let i = 0; i < out.length; i += 1) out[i] = data[i * 4 + 3] / 255;
  return out;
}
