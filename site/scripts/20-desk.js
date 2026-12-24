// The desk: an oiled oak top of a few wide boards. The wood is drawn once, in even light; each lamp's light is laid over.

const OAK = {
  // The wood's colours from its palest to its pores.
  pale: "#C4A986",
  deep: "#927350",
  pore: "#503A26",
  // The thin dark line between two boards, and the light on the next one's edge.
  gap: "#1c100899",
  edge: "#fff0d81c",
  // Where each board begins, and how wide a year's ring is.
  boards: [-30, 208, 452, 688, 930, 1190, 1440],
  ring: 8.5,
  // The brightest light a lamp gives; the wood is drawn in it, and a lamp only takes away.
  most: 1.2,
  // How many shades between the palest and the darkest.
  shades: 1024,
};

// A board's own colours, from its palest to its pores: each tree and each cut is a little lighter or warmer.
function boardShades(n) {
  const [pale, deep, pore] = [light(OAK.pale), light(OAK.deep), light(OAK.pore)];
  const tone = 0.86 + 0.26 * chance(n, 21);
  const warm = 0.02 + chance(n, 33) * 0.09;
  const tints = [tone * (1 + warm * 0.5), tone, tone * (1 - warm)];
  return Int32Array.from({ length: OAK.shades + 1 }, (_, k) => {
    const v = (k / OAK.shades) * 2;
    const [r, g, b] = pale.map((c, i) => OAK.most * tints[i] * (v < 1 ? mix(c, deep[i], v) : mix(deep[i], pore[i], v - 1)));
    return inked(r, g, b);
  });
}

// How dark a ring is along its width: the open early wood begins at once and fades into the dense late wood.
const RING = Float32Array.from({ length: 257 }, (_, n) => {
  const part = n / 256;
  return step(0, 0.09, part) * Math.exp(-part * 3.1);
});

// One row of the wood at height `y` of board `n`, into the picture's points from `at`.
function woodRow(out, at, w, s, y, n, shades, rows) {
  const { wave, heart, tone, dash, fleck } = rows;
  for (const row of Object.values(rows)) row.fill(0, 0, w);
  const seed = n * 37.7;
  const by = 1 / s;
  // The rings' centre runs below or above the board and drifts; where it comes near, they close to an arch.
  addNoise(wave, w, seed, 0.0017 * by, y * 0.0032 + seed, 150);
  addNoise(wave, w, seed + 9, 0.012 * by, y * 0.024, 9);
  addNoise(wave, w, seed + 5, 0.05 * by, y * 0.13, 1.6);
  addNoise(heart, w, seed, 0.0011 * by, seed, 170);
  addNoise(tone, w, seed, 0.004 * by, y * 0.021, 0.34);
  addNoise(tone, w, seed, 0.016 * by, y * 1.1, 0.2);
  addNoise(dash, w, seed, 0.115 * by, y * 1.45 + seed, 1);
  addNoise(fleck, w, seed + 3, 0.05 * by, y * 0.31 + 7, 1);
  const centre = OAK.boards[n] + 120 + (chance(n, 3) - 0.5) * 150;
  const depth = 70 + chance(n, 9) * 90;
  const plain = 0.24 + 0.1 * chance(n, 14);
  const { at: lattice, many } = NOISE;
  for (let k = 0; k < w; k += 1) {
    const over = y - centre + wave[k];
    const deep = depth + heart[k];
    const ring = Math.sqrt(over * over + deep * deep) / OAK.ring;
    const year = ring | 0;
    const early = RING[((ring - year) * 256) | 0] * (0.3 + 0.7 * lattice[(year * 7 + n * 131) & many]);
    let pore = (dash[k] - 0.13) * 3.4;
    pore = pore <= 0 ? 0 : pore >= 1 ? 1 : pore;
    // A few pale flecks cross the grain, as in quartered oak.
    const pale = fleck[k] > 0.36 ? (fleck[k] - 0.36) * 1.5 : 0;
    const dark = plain + tone[k] + early * 0.36 - pale + pore * (0.12 + 0.85 * early);
    out[at + k] = shades[dark <= 0 ? 0 : dark >= 2 ? OAK.shades : (dark * 0.5 * OAK.shades) | 0];
  }
}

// The bare wood for a window of `wide`×`high` units.
function* wood(wide, high, s) {
  const w = Math.ceil(wide * s);
  const h = Math.ceil(high * s);
  const image = new ImageData(w, h);
  const out = new Int32Array(image.data.buffer);
  const rows = Object.fromEntries(["wave", "heart", "tone", "dash", "fleck"].map((name) => [name, new Float32Array(w)]));
  const shades = OAK.boards.map((_, n) => boardShades(n));
  yield* inRows(h, (from, to) => {
    for (let j = from; j < to; j += 1) {
      const y = (j + 0.5) / s;
      const n = OAK.boards.filter((edge) => edge <= y).length - 1;
      woodRow(out, j * w, w, s, y, n, shades[n], rows);
    }
  });
  const canvas = canvasOf(w, h);
  const pen = canvas.getContext("2d", { alpha: false });
  pen.putImageData(image, 0, 0);
  for (const edge of OAK.boards) {
    pen.fillStyle = OAK.gap;
    pen.fillRect(0, Math.round(edge * s), w, Math.max(1, Math.round(0.8 * s)));
    pen.fillStyle = OAK.edge;
    pen.fillRect(0, Math.round(edge * s) + Math.max(1, Math.round(0.8 * s)), w, Math.max(1, Math.round(0.8 * s)));
  }
  return canvas;
}

// How bright the desk is at a place of the room, by day from a wide window and in the evening from one lamp.
function roomLight(x, y, evening) {
  if (!evening) return 1.06 - 0.3 * step(0, 1600, x * 0.85 + y * 0.75);
  const far = Math.hypot(x - 330, (y - 130) * 1.1, 520);
  return 1.18 * (520 / far) ** 2.7;
}

// The room's light on a thing whose relief starts at x, y of the room.
const glowAt = (x, y, evening) => {
  const [least, more] = evening ? [0.42, 0.74] : [0.68, 0.32];
  return (px, py) => least + more * roomLight(x + px, y + py, evening);
};

// The lamp's light over the whole desk, as a small picture to multiply the wood with.
function lampLight(wide, high, evening) {
  const by = 24;
  const [w, h] = [Math.ceil(wide / by) + 1, Math.ceil(high / by) + 1];
  const image = new ImageData(w, h);
  const out = new Int32Array(image.data.buffer);
  const tint = flatLight(evening ? LOOK.evening : LOOK.day);
  for (let j = 0, i = 0; j < h; j += 1) {
    for (let n = 0; n < w; n += 1, i += 1) {
      const here = roomLight((n + 0.5) * by, (j + 0.5) * by, evening) / OAK.most;
      out[i] = inked(tint[0] * here, tint[1] * here, tint[2] * here);
    }
  }
  const picture = canvasOf(w, h);
  picture.getContext("2d").putImageData(image, 0, 0);
  return { picture, wide: w * by, high: h * by };
}

// Draws the desk as it looks in the lamp's light on `pen`.
function layDesk(pen, bare, s, { wide, high, evening }) {
  pen.globalCompositeOperation = "source-over";
  pen.drawImage(bare, 0, 0);
  const lamp = lampLight(wide, high, evening);
  pen.imageSmoothingEnabled = true;
  pen.imageSmoothingQuality = "medium";
  pen.globalCompositeOperation = "multiply";
  pen.drawImage(lamp.picture, 0, 0, lamp.wide * s, lamp.high * s);
  pen.globalCompositeOperation = "source-over";
}
