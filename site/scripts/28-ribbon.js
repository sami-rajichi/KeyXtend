// The ribbon: woven silk with a firm edge on each side. It is drawn over what it lies on, so nothing shows through it.

const SILK = {
  // The ribs of the weave and the small loops of its edges, in units along it, and how wide those edges are.
  rib: 1.25,
  loop: 2.1,
  edge: 0.2,
  // How bright its sheen is, and how dark and how soft its shadow.
  sheen: 0.42,
  dark: 0.34,
  soft: 3.4,
  // The room of the open book's ribbon: how wide it is, how far below the desk's row it goes, and where the fold is.
  room: { wide: 90, high: 30, x: 24 },
};

// The ribbon's middle, its slant and its light for each row of a picture: `path(y)` gives [x, light, height] in units.
function ribbonRows(path, from, rows, s) {
  const list = Array.from({ length: rows + 1 }, (_, j) => path(from + (j + 0.5) / s));
  return list.slice(0, rows).map(([x, lit, high], j) => ({ x, lit, high, slant: (list[j + 1][0] - x) * s }));
}

// The silk's light at `across`, -1 to 1, on the row `y`: a sheen that wanders as the ribbon bends, and its ribs.
function silkLight(across, y, slant, lit) {
  const off = Math.abs(across);
  const ribs = 1 + 0.07 * Math.sin((y * 2 * Math.PI) / SILK.rib) * (1 - off * 0.4);
  const at = 0.75 * Math.sin(y * 0.021 + slant * 5) - slant * 1.4;
  const sheen = SILK.sheen * Math.exp(-(((across - at) / 0.62) ** 2)) * (0.6 + 0.8 * noise(y * 0.013, 5));
  // The edge is woven thicker: a dark line beside it, then a bright cord.
  const inner = 1 - SILK.edge;
  const cord = off > inner ? 0.94 + 0.16 * Math.sin((y * 2 * Math.PI) / SILK.loop) : 1 - 0.24 * step(inner - 0.14, inner, off);
  return (0.74 + sheen) * ribs * cord * lit;
}

// One row of the ribbon and of the thin shadow beside it, into the picture's points.
function ribbonRow(out, j, w, { list, from, to, left, s }, colour) {
  const { wide } = LOOK.ribbon;
  const half = wide / 2;
  const { x, lit, high, slant } = list[j];
  const y = from + (j + 0.5) / s;
  const long = Math.sqrt(1 + slant * slant);
  const body = half * (1 + 0.03 * Math.sin((y * 2 * Math.PI) / SILK.loop));
  for (let n = 0, i = j * w; n < w; n += 1, i += 1) {
    const over = ((left + n + 0.5) / s - x) / long;
    const end = (to - 1 - (0.5 + over / wide) * 7 - y) * s + 0.5;
    const there = clamp((body - Math.abs(over)) * s + 0.5) * clamp(end);
    const far = Math.abs(over - 1.2 - high * 0.5) - half + SILK.soft * 0.4;
    const dark = SILK.dark * (1 - step(0, SILK.soft + high * 0.3, far)) * clamp(end / 4 + high * 0.4);
    const by = there > 0 ? silkLight(over / half, y, slant, lit) : 0;
    const solid = there + dark * (1 - there);
    if (solid <= 0) continue;
    const share = there / solid;
    out[i] = (((solid * 255) | 0) << 24) | (inked(colour[0] * by * share, colour[1] * by * share, colour[2] * by * share) & 0xffffff);
  }
}

// Draws the ribbon on `pen`, whose picture has `s` points a unit, from `from` to `to` units down. `colour` is its light,
// already in the lamp's; its end is cut slanting.
function* layRibbon(pen, s, { from, to, path, colour }) {
  const { wide } = LOOK.ribbon;
  const rows = Math.round((to - from) * s);
  const list = ribbonRows(path, from, rows, s);
  const [least, most] = [Math.min(...list.map((r) => r.x)), Math.max(...list.map((r) => r.x))];
  const left = Math.floor((least - wide) * s);
  const w = Math.ceil((most + wide * 2.4) * s) - left;
  const image = new ImageData(w, rows);
  const out = new Int32Array(image.data.buffer);
  const kit = { list, from, to, left, s };
  yield* inRows(rows, (first, last) => {
    for (let j = first; j < last; j += 1) ribbonRow(out, j, w, kit, colour);
  }, 48);
  const picture = canvasOf(w, rows);
  picture.getContext("2d").putImageData(image, 0, 0);
  pen.drawImage(picture, left, Math.round(from * s));
}

// The ribbon's colour in the light of `lamp`, `here` bright.
function silkOf(look, evening, here) {
  const lamp = evening ? LOOK.evening : LOOK.day;
  const lit = flatLight(lamp);
  return light((evening ? look.et66.dark : look.et66.light).enter).map((v, c) => v * lit[c] * here);
}

// The closed book's ribbon: it hangs out of the block's tail and lies on the desk. `foot` is the picture's row where the
// block meets the desk, `x` where it leaves the block and `way` 1 when it bends to the right.
function* closedRibbon(pen, s, look, evening, { x, foot, way, here }) {
  const { long } = COVER.ribbon;
  const path = (y) => {
    const down = y - foot;
    const on = Math.max(0, down);
    // Down the block it is in shade, then it lies back on the desk and takes the light.
    const lit = down < 0 ? 0.62 + 0.1 * step(-12, 0, down) : mix(0.8, 1.06, step(0, 9, down));
    return [x + way * on * 0.16, lit, 0.4 + 3 * Math.exp(-(((down - 2) / 5) ** 2))];
  };
  yield* layRibbon(pen, s, { from: foot - 15, to: foot + long, path, colour: silkOf(look, evening, here) });
}

// The open book's ribbon as a picture of its own, with its corner in units from the fold and the page's head: down the
// fold, over the page's foot, and `drop` units further onto the desk. `fold` and `head` say where the book's light is.
function* openRibbon(s, look, evening, { fold, head: above, drop, way, glow }) {
  const long = LOOK.page.high;
  const { wide, high, x: left } = SILK.room;
  const picture = canvasOf(Math.round(wide * s), Math.round((long + drop + high) * s));
  const corner = way > 0 ? -left : left - wide;
  const [head, foot, ground] = [1, long, long + drop];
  const path = (y) => {
    const t = clamp((y - head) / long);
    const wave = 4.5 + 5 * Math.sin(t * 7 - 0.6) * step(0.1, 0.42, t) + 15 * step(0.6, 1.02, t);
    const hang = Math.max(0, y - foot);
    // It turns bright where it bends over the page's edge, hangs in shade, and lies on the desk again.
    const over = y < foot ? 0.2 * step(foot - 9, foot - 1, y) : -0.34 * step(0, 4, hang) + 0.34 * step(ground - foot - 3, ground - foot + 7, hang);
    const high = y < foot ? 0.5 : 2.4;
    return [way * (wave + hang * 0.16), (0.96 + over) * (y - head < 6 ? 0.7 + 0.05 * (y - head) : 1), high];
  };
  const pen = picture.getContext("2d");
  pen.translate(-Math.round(corner * s), 0);
  yield* layRibbon(pen, s, { from: head, to: ground + 24, path, colour: silkOf(look, evening, glow(fold, above + long / 2)) });
  return { picture, x: corner, y: 0 };
}
