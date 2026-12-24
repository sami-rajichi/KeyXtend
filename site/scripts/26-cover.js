// The closed book: a cloth-bound board with a folding groove, the icon pressed in, words in foil, and under it the tail
// of the block with its sheets and its band.

const COVER = {
  // How far from the board's head the icon and the words stand, and the words' sizes, for each shape of the book.
  foil: 0.86,
  // The ribbon leaves the block this far from the spine, where it lies in the open book too, and is this long on the desk.
  ribbon: { x: 37, long: 25 },
};

// The size of the closed book from above, its spine with it.
const closedSize = () => [LOOK.spine + LOOK.page.wide + LOOK.square + 8, LOOK.page.high + LOOK.square * 2];
// Where the cover folds, counted from the spine's back.
const hingeAt = () => LOOK.spine + LOOK.groove.at;
// How high the closed book is.
const closedHigh = () => LOOK.block + LOOK.board * 2;

// The board's height across the book, `x` units from the spine's back: a round spine, the groove, a round edge.
function boardAcross(x, wide) {
  const { spine, groove } = LOOK;
  const top = closedHigh();
  if (x < spine) return top * (0.42 + 0.58 * Math.sqrt(1 - ((spine - x) / (spine + 0.6)) ** 2)) - 0.6;
  return top - 2.6 * (1 - step(0, 3.2, wide - x)) - groove.deep * Math.exp(-(((x - spine - groove.at) / groove.wide) ** 2));
}

// Where the words and the icon stand on the cover: the units from the relief's corner, and the side they start from.
function coverPlaces(rtl, start, wide) {
  const { cover } = LOOK;
  const inset = hingeAt() + cover.margin;
  return {
    icon: start + (rtl ? wide - inset - cover.stamp : inset),
    words: start + (rtl ? wide - inset : inset) + (cover.beside ?? 0) * (rtl ? -1 : 1),
  };
}

// Writes the cover's words with their first letter at `x`.
function coverWords(pen, words, s, x) {
  const { name, line } = LOOK.cover;
  const top = LOOK.around.top;
  pen.fillStyle = "#000";
  pen.direction = words.dir;
  pen.textAlign = "start";
  pen.font = `500 ${name.size * s}px Rubik`;
  pen.letterSpacing = `${-0.012 * name.size * s}px`;
  pen.fillText(words.name, x * s, (top + name.y) * s);
  pen.letterSpacing = "0px";
  pen.font = `400 ${line.size * words.scale * s}px ${words.font}`;
  pen.fillText(words.line, x * s, (top + line.y) * s);
}

// Lays the plain cloth over the closed book's relief.
function* coverCloth(f, fine, look, { start, wide, high, rtl }) {
  const { w, s, z } = f;
  const cloth = yield* clothOf(wide, high, s);
  const dye = dyeOf(look);
  const [left, upper] = [Math.round(start * s), Math.round(LOOK.around.top * s)];
  const across = Float32Array.from({ length: cloth.w }, (_, n) => {
    const x = (n + 0.5) / s;
    return boardAcross(rtl ? wide - x : x, wide);
  });
  const worn = new Float32Array(cloth.w);
  yield* inRows(cloth.h, (from, to) => {
    for (let j = from; j < to; j += 1) {
      const y = (j + 0.5) / s;
      const top = closedHigh() - 2.6 * (1 - step(0, 3.2, Math.min(y, high - y)));
      worn.fill(1);
      addNoise(worn, cloth.w, 0, 0.008 / s, y * 0.008, 0.12);
      for (let n = 0, i = (upper + j) * w + left, k = j * cloth.w; n < cloth.w; n += 1, i += 1, k += 1) {
        z[i] = across[n] < top ? across[n] : top;
        fine[i] = z[i] + cloth.thread[k] * CLOTH.high;
        f.a[i] = 255;
        f.shine[i] = 0.01;
        dyePoint(f, i, dye, cloth.thread[k], cloth.tone[k], worn[n]);
      }
    }
  });
}

// Presses into the relief what `at(k)` gives for each point of a w×h piece with its corner at `left`, `upper` points:
// how deep, how much foil, and how much darker the cloth turns.
function press(f, fine, { left, upper, w, h }, foil, at) {
  for (let j = 0, k = 0; j < h; j += 1) {
    for (let n = 0, i = (upper + j) * f.w + left; n < w; n += 1, i += 1, k += 1) {
      const [deep, gold, dark] = at(k);
      if (deep === 0 && gold === 0) continue;
      const thread = (fine[i] - f.z[i]) / CLOTH.high;
      f.z[i] += deep;
      fine[i] = f.z[i] + thread * CLOTH.high * (1 - 0.62 * clamp(-deep / 1.4));
      const there = gold * (0.8 + 0.2 * step(0.2, 0.6, thread));
      f.r[i] = mix(f.r[i] * (1 - dark), foil[0], there);
      f.g[i] = mix(f.g[i] * (1 - dark), foil[1], there);
      f.b[i] = mix(f.b[i] * (1 - dark), foil[2], there);
      f.shine[i] += 0.05 * there;
    }
  }
}

// The closed book as a relief with room around it. The Arabic one is made mirrored, spine on the right, but the lamp
// stands on the left for both.
function* closedRelief(words, look, s) {
  const { around, cover: place } = LOOK;
  const [wide, high] = closedSize();
  const f = relief(wide + around.left + around.right, high + around.top + around.low, s);
  const rtl = words.dir === "rtl";
  const made = { f, start: around.left, wide, high, rtl, fine: new Float32Array(f.w * f.h) };
  yield* coverCloth(f, made.fine, look, made);
  const foil = light(look.icon.kTop).map((v) => v * COVER.foil);
  const at = coverPlaces(rtl, made.start, wide);
  const mark = yield* stampOf(look, place.stamp, s);
  const box = { left: Math.round(at.icon * s), upper: Math.round((around.top + place.top) * s), w: mark.w, h: mark.w };
  press(f, made.fine, box, foil, (k) => [mark.z[k], mark.foil[k], mark.deep[k]]);
  yield;
  const from = Math.round((around.top + place.name.y - place.name.size) * s);
  const tall = Math.round((place.line.y - place.name.y + place.name.size + place.line.size) * s);
  const text = printed(f.w, tall, (pen) => {
    pen.translate(0, -from);
    coverWords(pen, words, s, at.words);
  });
  const sink = blur(text, f.w, tall, 1);
  press(f, made.fine, { left: 0, upper: from, w: f.w, h: tall }, foil, (k) => [-0.9 * sink[k], text[k], 0]);
  return made;
}

// What the front of the closed book shows at height z: two boards, and between them the sheets and the band.
function closedWall(look, { f, start, wide, rtl }, lamp, glow) {
  const { board, spine, block } = LOOK;
  const top = closedHigh();
  const here = glow(start + wide / 2, LOOK.around.top + LOOK.page.high);
  const tint = lamp.sky.map((v, c) => mix(v, lamp.tint[c], 0.35) * here);
  const dye = dyeOf(look);
  const [upper, lower] = [clothSide(dye, 0.62, tint), clothSide(dye, 0.44, tint)];
  const white = light(look.native.light.key);
  const lay = (rgb, by) => inked(rgb[0] * by * tint[0], rgb[1] * by * tint[1], rgb[2] * by * tint[2]);
  const hollow = lay([0.004, 0.005, 0.008], 1);
  return (n, j, z, i) => {
    const px = (n + 0.5) / f.s;
    const x = rtl ? wide + start - px : px - start;
    const half = (z - top / 2) / (top / 2);
    const skin = x - spine * (1 - Math.sqrt(Math.max(0, 1 - half * half)));
    if (skin < 0) return 0;
    if (z < board) return lower;
    if (z > top - board || z > f.z[i] - 2.4 || skin < 2.4) return upper;
    if (skin < 5) return hollow;
    if (skin < 9.5) return lay(band(look, z), 0.5);
    // The block lies back under the boards, so its sheets darken towards both.
    const part = (z - board) / block;
    return lay(white, (0.26 + 0.38 * step(0, 0.42, 1 - part) - 0.12 * (1 - step(0, 0.25, part))) * sheets(part, px, block));
  };
}

// The closed book: its picture, its shadow, how far it reaches above its foot, and how far its spine side is from the
// picture's edge.
function* closedBook(words, look, s, { evening, glow }) {
  const lamp = evening ? LOOK.evening : LOOK.day;
  const made = yield* closedRelief(words, look, s);
  const { f, fine, start, rtl } = made;
  const top = yield* lightUp(f, lamp, { fine, reaches: [[2.5, 0.3], [10, 0.4]], glow });
  const rise = closedHigh() * LOOK.lean;
  const book = yield* draw(f, top, { rise, wall: closedWall(look, made, lamp, glow) });
  const shade = yield* shadow(f, lamp);
  const { x } = COVER.ribbon;
  const place = { x: rtl ? made.start + made.wide - x : start + x, foot: LOOK.around.top + made.high + rise, way: rtl ? -1 : 1, here: glow(start + x, made.high) };
  yield* closedRibbon(book.getContext("2d"), s, look, evening, place);
  return { book, shade, rise, start, rtl };
}
