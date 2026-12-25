// The heights and colours of a thing, and how much light reaches each place of it. All on the desk is made of them, so
// all of it lies in one light.

// A relief of `wide`×`high` units at `s` points a unit.
function relief(wide, high, s) {
  const w = Math.round(wide * s);
  const h = Math.round(high * s);
  const layer = () => new Float32Array(w * h);
  // z is the height in units, a how much of the thing is there, of 255, and r, g, b its colour as light.
  // The lists come first: a browser groups things by their first names, and one with a broken width among those that
  // begin with w would slow down every loop over a relief.
  return { z: layer(), a: new Uint8Array(w * h), r: layer(), g: layer(), b: layer(), shine: layer(), w, h, s };
}

// Every `by`th height of a relief, the tallest of its square.
function coarse(z, w, h, by) {
  const cw = Math.ceil(w / by);
  const ch = Math.ceil(h / by);
  const out = new Float32Array(cw * ch);
  for (let j = 0, i = 0; j < h; j += 1) {
    let at = Math.floor(j / by) * cw;
    for (let n = 0, k = 0; n < w; n += 1, i += 1) {
      if (z[i] > out[at]) out[at] = z[i];
      k += 1;
      if (k === by) {
        k = 0;
        at += 1;
      }
    }
  }
  return { z: out, w: cw, h: ch };
}

// One pass of shadow along `from`, the way to the light: adds 1 to `lit` where nothing stands before it.
function sweep({ z, w, h }, s, [lx, ly, lz], lit, soft) {
  const byRow = Math.abs(ly) >= Math.abs(lx);
  const [major, minor, stepMajor, stepMinor] = byRow ? [h, w, w, 1] : [w, h, 1, w];
  const lead = byRow ? ly : lx;
  const shift = (byRow ? lx : ly) / Math.abs(lead);
  const fall = lz / Math.abs(lead) / s;
  const left = Math.floor(shift);
  const part = shift - left;
  // Two places more on each side stand for what lies beyond.
  let before = new Float32Array(minor + 4).fill(-1e3);
  let now = new Float32Array(minor + 4);
  for (let k = 0; k < major; k += 1) {
    let i = (lead < 0 ? k : major - 1 - k) * stepMajor;
    before[0] = before[1] = before[2];
    before[minor + 3] = before[minor + 2] = before[minor + 1];
    for (let m = 2; m < minor + 2; m += 1, i += stepMinor) {
      const edge = before[m + left] * (1 - part) + before[m + left + 1] * part - fall;
      const high = z[i];
      if (edge <= high) {
        lit[i] += 1;
        now[m] = high;
      } else {
        const dark = (edge - high) / soft;
        if (dark < 1) lit[i] += 1 - dark;
        now[m] = edge;
      }
    }
    [before, now] = [now, before];
  }
}

// How much of the lamp's wide light each point sees, 0 to 1.
function* seen(low, s, lamp, samples, soft) {
  const lit = new Float32Array(low.z.length);
  for (let n = 0; n < samples; n += 1) {
    const turn = n * 2.399963;
    const out = lamp.wide * Math.sqrt((n + 0.5) / samples);
    const [x, y, up] = lamp.from;
    sweep(low, s, [x + Math.cos(turn) * out, y + Math.sin(turn) * out, up], lit, soft);
    if (n % 2 === 1) yield;
  }
  for (let i = 0; i < lit.length; i += 1) lit[i] /= samples;
  return lit;
}

// The mean of `line`'s `count` values from `at`, `hop` apart, in a reach of `reach` each way, written into `out`.
function mean(from, out, at, hop, count, reach) {
  const size = reach * 2 + 1;
  const first = from[at];
  const last = from[at + (count - 1) * hop];
  let sum = first * (reach + 1);
  for (let n = 1; n <= reach; n += 1) sum += n < count ? from[at + n * hop] : last;
  for (let n = 0; n < count; n += 1) {
    out[at + n * hop] = sum / size;
    const next = n + reach + 1;
    const past = n - reach;
    sum += (next < count ? from[at + next * hop] : last) - (past > 0 ? from[at + past * hop] : first);
  }
}

// `from` smoothed in a square of `reach` points each way, twice over, so it is nearly round.
function blur(from, w, h, reach) {
  let [a, b] = [Float32Array.from(from), new Float32Array(from.length)];
  for (let turn = 0; turn < 2; turn += 1) {
    for (let j = 0; j < h; j += 1) mean(a, b, j * w, 1, w, reach);
    for (let n = 0; n < w; n += 1) mean(b, a, n, w, h, reach);
  }
  return a;
}

// How open to the room each point is, 0 to 1: less in corners and beside tall things.
function* openness({ z, w, h }, s, reaches) {
  const open = new Float32Array(z.length).fill(1);
  for (const [reach, share] of reaches) {
    const around = blur(z, w, h, Math.max(1, Math.round(reach * s)));
    const by = share / (reach * 0.6);
    for (let i = 0; i < z.length; i += 1) {
      const over = (around[i] - z[i]) * by;
      if (over > 0) open[i] -= over < share ? over : share;
    }
    yield;
  }
  for (let i = 0; i < z.length; i += 1) if (open[i] < 0.12) open[i] = 0.12;
  return open;
}
