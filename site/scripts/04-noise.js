// Smooth random numbers from a table, so that a whole picture of them costs little.

// A small repeatable random number for two whole numbers.
function chance(a, b) {
  let h = Math.imul(a | 0, 374761393) + Math.imul(b | 0, 668265263);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

const NOISE = {
  many: 0xffff,
  rows: 0x3ff,
  at: Float32Array.from({ length: 0x10000 }, (_, n) => chance(n, 1)),
  // Where each row starts in the table.
  row: Int32Array.from({ length: 0x400 }, (_, n) => chance(n, 2) * 0x10000),
};

// Smooth noise from 0 to 1.
function noise(x, y) {
  const { at, row, many, rows } = NOISE;
  const i = Math.floor(x);
  const j = Math.floor(y);
  const u = x - i;
  const v = y - j;
  const s = u * u * (3 - 2 * u);
  const top = i + row[j & rows];
  const low = i + row[(j + 1) & rows];
  const a = at[top & many];
  const c = at[low & many];
  const up = a + (at[(top + 1) & many] - a) * s;
  const down = c + (at[(low + 1) & many] - c) * s;
  return up + (down - up) * v * v * (3 - 2 * v);
}

// Noise with finer noise on it, `turns` times.
function rough(x, y, turns) {
  let sum = 0;
  let size = 0.5;
  for (let n = 0; n < turns; n += 1) {
    sum += noise(x, y) * size;
    x = x * 2.03 + 17.1;
    y = y * 2.03 + 5.7;
    size *= 0.5;
  }
  return sum / (1 - size * 2);
}

// Adds a row of noise to `out`: at `from`, then every `by` further, from -share/2 to share/2.
function addNoise(out, count, from, by, y, share) {
  const { at, row, many, rows } = NOISE;
  const j = Math.floor(y);
  const part = y - j;
  const v = part * part * (3 - 2 * part);
  const top = row[j & rows];
  const low = row[(j + 1) & rows];
  let cell = -0x80000000;
  let a = 0;
  let b = 0;
  for (let n = 0; n < count; n += 1) {
    const x = from + n * by;
    const i = Math.floor(x);
    if (i !== cell) {
      cell = i;
      a = at[(i + top) & many];
      a = (a + (at[(i + low) & many] - a) * v - 0.5) * share;
      b = at[(i + 1 + top) & many];
      b = (b + (at[(i + 1 + low) & many] - b) * v - 0.5) * share;
    }
    const u = x - i;
    out[n] += a + (b - a) * u * u * (3 - 2 * u);
  }
}
