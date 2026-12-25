// The light on a bending sheet, and the shadow it throws on what lies below.

const BEND = {
  // How much light comes through the sheet, how much the lit pages send back to what looks down or aside, and how
  // bright and how narrow the sheen on the bend is.
  through: 0.38,
  below: 0.24,
  sheen: 0.2,
  narrow: 18,
  // The most darkness of the lamp's shadow and of the room's own under the sheet.
  cast: 0.4,
  under: 0.26,
  // The shadow is worked out this many units apart.
  grid: 4,
};

// The same light for what turns the other way.
const mirrored = (lamp) => ({ ...lamp, from: [-lamp.from[0], lamp.from[1], lamp.from[2]] });

// How much light each line of `bend` sends back on its first and its back side; flat paper gives 1, and more is a sheen.
function bendLight(bend, lamp) {
  const { lx, ly, lz, key, half } = lampKit(lamp);
  const [first, back] = [new Float32Array(bend.last + 1), new Float32Array(bend.last + 1)];
  const flat = ((lz + 1) / half) ** BEND.narrow;
  for (let k = 0; k <= bend.last; k += 1) {
    const facing = bend.nx[k] * lx + bend.ny[k] * ly + bend.nz[k] * lz;
    for (const [side, way] of [[first, 1], [back, -1]]) {
      const up = bend.nz[k] * way;
      const lit = facing * way;
      const room = (1 - lamp.key) * (0.62 + 0.38 * Math.max(0, up)) + BEND.below * (1 - Math.abs(up));
      const mirror = Math.max(0, (lit + up) / half) ** BEND.narrow;
      side[k] = Math.min(1, key * Math.max(0, lit) + key * BEND.through * Math.max(0, -lit) + room) + BEND.sheen * Math.max(0, mirror - flat);
    }
  }
  return [first, back];
}

// Widens the shadow's rows by the piece from the point `a` to the point `b`, each [x, y, height] on the desk.
function castPiece({ lo, hi, low, high, h, top, by }, ax, ay, az, bx, bz, end) {
  const [from, to] = ay < end ? [ay, end] : [end, ay];
  const first = Math.max(0, Math.ceil((from - top) / by - 0.5));
  const last = Math.min(h - 1, Math.floor((to - top) / by - 0.5));
  const long = end - ay;
  for (let j = first; j <= last; j += 1) {
    const part = long === 0 ? 0 : (top + (j + 0.5) * by - ay) / long;
    const x = ax + (bx - ax) * part;
    const z = az + (bz - az) * part;
    if (x < lo[j]) {
      lo[j] = x;
      low[j] = z;
    }
    if (x > hi[j]) {
      hi[j] = x;
      high[j] = z;
    }
  }
}

// Where the shadow of `bend` lies on each row of the grid when its light comes so slanting: its ends, and how high the
// sheet is over each. The sheet's lines and its own edges between them bound it.
function castRows(grid, bend, ox, oy) {
  const layer = (v) => new Float32Array(grid.h).fill(v);
  const rows = { lo: layer(1e6), hi: layer(-1e6), low: layer(0), high: layer(0), h: grid.h, top: grid.top, by: grid.step };
  const ends = [bend.from, bend.to].map((reach) =>
    Array.from(reach, (far, k) => {
      const z = bend.z[k] + far * bend.dz[k];
      return [bend.x[k] + far * bend.dx[k] + ox * z, bend.y[k] + far * bend.dy[k] + oy * z, z];
    }),
  );
  const piece = (a, b) => castPiece(rows, a[0], a[1], a[2], b[0], b[2], b[1]);
  for (let k = 0; k <= bend.last; k += 1) {
    piece(ends[0][k], ends[1][k]);
    if (k > 0) for (const end of ends) piece(end[k - 1], end[k]);
  }
  return rows;
}

// Adds one shadow to the grid: as dark as `dark`, its edge softer the higher the sheet is.
function castInto(grid, bend, { ox, oy, dark, wide }) {
  const { w, h, step: by, left, values, way } = grid;
  const { lo, hi, low, high } = castRows(grid, bend, ox, oy);
  for (let j = 0; j < h; j += 1) {
    if (hi[j] < lo[j]) continue;
    const share = dark * clamp(Math.max(high[j], low[j]) / 14);
    if (share === 0) continue;
    const [near, far] = [1.5 + low[j] * wide, 1.5 + high[j] * wide];
    const [from, to] = [lo[j] - near / 2, hi[j] + far / 2].map((x) => (x * way - left) / by - 0.5).sort((a, b) => a - b);
    for (let n = Math.max(0, Math.ceil(from)); n <= to && n < w; n += 1) {
      const x = way * (left + (n + 0.5) * by);
      const p = Math.min(1, (hi[j] - x) / far + 0.5);
      const q = Math.min(1, (x - lo[j]) / near + 0.5);
      if (p <= 0 || q <= 0) continue;
      const there = p * p * (3 - 2 * p) * q * q * (3 - 2 * q);
      values[j * w + n] = 1 - (1 - values[j * w + n]) * (1 - there * share);
    }
  }
}

// The shadows of `bend` over a picture whose left edge is `left` units from the fold and its top `top` from the page's
// head: how dark each square is, of 255.
function castGrid(bend, lamp, { left, top, wide, high, way }) {
  const by = BEND.grid;
  const [w, h] = [Math.ceil(wide / by) + 1, Math.ceil(high / by) + 1];
  const grid = { w, h, step: by, left, top, way, values: new Float32Array(w * h), line: new Float32Array(w + 1) };
  const [x, y, up] = lamp.from;
  castInto(grid, bend, { ox: -x / up, oy: -y / up, dark: BEND.cast, wide: lamp.wide * 1.3 });
  castInto(grid, bend, { ox: 0, oy: 0, dark: BEND.under, wide: 0.8 });
  // Its upper and lower ends are soft too.
  const soft = new Float32Array(w * h);
  for (let n = 0; n < w; n += 1) mean(grid.values, soft, n, w, h, 2);
  for (let i = 0; i < soft.length; i += 1) soft[i] *= 255;
  grid.values = soft;
  return grid;
}

// Fills the row `j` of a picture `count` points wide with the grid's shadow, as black.
function layCast(out, j, count, s, { w, h, step: by, values, line }) {
  const size = by * s;
  const y = clamp((j + 0.5) / size - 0.5, 0, h - 1.001);
  const row = Math.floor(y) * w;
  const v = y - Math.floor(y);
  for (let n = 0; n < w; n += 1) line[n] = values[row + n] + (values[row + w + n] - values[row + n]) * v;
  line[w] = line[w - 1];
  const start = j * count;
  out.fill(0, start, start + count);
  for (let n = 0; n < w; n += 1) {
    const a = line[n];
    let m = n + 1;
    while (m < w && line[m] - a < 0.8 && a - line[m] < 0.8) m += 1;
    const from = start + Math.round((n + 0.5) * size);
    if (m - n > 8) {
      // Over a long even part all is filled in one go.
      if (a >= 0.5) out.fill(a << 24, from, start + Math.min(count, Math.round((m - 0.5) * size)));
      n = m - 2;
      continue;
    }
    const to = start + Math.min(count, Math.round((n + 1.5) * size));
    const more = (((line[n + 1] - a) / size) * 65536) | 0;
    for (let o = from, dark = (a * 65536) | 0; o < to; o += 1, dark += more) out[o] = (dark >> 16) << 24;
  }
}
