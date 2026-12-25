// The keycaps on the desk and in the book: moulded caps with a dished top, in the colours of the keyboard's themes.

const CAP = {
  // A small cap's width, a cap's height, its corner, and how far its top lies in from its foot at the back, the sides
  // and the front, all as shares of that width; a wider cap keeps the same sides.
  unit: 54,
  high: 0.46,
  corner: 0.13,
  inset: { back: 0.07, side: 0.13, front: 0.17 },
  dish: 0.035,
  // How far the lowest letters hang under their line, as a share of their size.
  hang: 0.3,
  // The room around a cap in its picture.
  room: 3,
  // Where the small sign in the corner of the top stands, from its side and its back.
  second: { beside: 7, under: 8 },
  // The small plate of a sign: how far it stands over the sign and from the edge of the cap's top, and its corner.
  plate: { over: 3, edge: 2.5, corner: 5 },
  // In the evening its sides take the top's colour and more, as the lit page and desk shine back on them.
  shine: 2.2,
};

// The distance inside a box with round corners: above 0 inside it.
function insideBox(x, y, w, h, corner) {
  const dx = Math.max(corner - x, x - w + corner, 0);
  const dy = Math.max(corner - y, y - h + corner, 0);
  if (dx > 0 && dy > 0) return corner - Math.hypot(dx, dy);
  return Math.min(x, w - x, y, h - y);
}

// How far up a corner's round slope a point is, as a share of the slope; 9 away from the corners.
function cornerSlope(x, y, w, h, across, along) {
  const round = CAP.corner * CAP.unit;
  const dx = Math.max(round - x, x - w + round, 0);
  const dy = Math.max(round - y, y - h + round, 0);
  if (dx <= 0 || dy <= 0) return 9;
  const share = (dx * dx) / (dx * dx + dy * dy);
  return (round - Math.hypot(dx, dy)) / mix(along, across, share);
}

// How far up its sides a point of a cap is, as a share: 1 and more on its top. The four sides meet softly.
function capSlope(x, y, w, h) {
  const { unit, inset } = CAP;
  const [back, side, front] = [inset.back * unit, inset.side * unit, inset.front * unit];
  const soft = 0.16;
  let least = 9;
  for (const v of [x / side, (w - x) / side, y / back, (h - y) / front]) {
    const t = clamp(0.5 + (0.5 * (least - v)) / soft);
    least = mix(least, v, t) - soft * t * (1 - t);
  }
  return Math.min(least, cornerSlope(x, y, w, h, side, y < h / 2 ? back : front));
}

// A cap's height where its slope is `least`, `x` units from its left.
function capHeight(x, w, least) {
  const { unit, high, inset, dish } = CAP;
  const up = clamp(least);
  const round = 1 - (1 - up) ** 1.5 * 0.9 - 0.1 * (1 - up);
  const across = (x - w / 2) / (w / 2 - inset.side * unit);
  return high * unit * round - dish * unit * (1 - Math.min(1, across * across)) * step(0.86, 1.25, least);
}

// One blank cap as a relief in a box with `room` units around it.
function capRelief({ w, h, face, skirt }, s, room) {
  const f = relief(w + room * 2, h + room * 2, s);
  const [top, side] = [light(face), light(skirt)];
  // The plastic's fine tooth, less where a cap is shown large.
  const tooth = 0.1 / Math.max(1, s * 0.6);
  const [from, to] = [Math.floor(room * s), [Math.ceil((room + w) * s), Math.ceil((room + h) * s)]];
  for (let j = from; j < to[1]; j += 1) {
    const y = (j + 0.5) / s - room;
    for (let n = from, i = j * f.w + from; n < to[0]; n += 1, i += 1) {
      const x = (n + 0.5) / s - room;
      const there = insideBox(x, y, w, h, CAP.corner * CAP.unit);
      if (there <= 0) continue;
      const least = capSlope(x, y, w, h);
      f.a[i] = Math.min(1, there * s) * 255;
      f.z[i] = capHeight(x, w, least) + (noise(x * 2.1 + 9, y * 2.1 + 9) - 0.5) * tooth;
      const on = step(0.8, 1.02, least);
      f.r[i] = mix(side[0], top[0], on);
      f.g[i] = mix(side[1], top[1], on);
      f.b[i] = mix(side[2], top[2], on);
      f.shine[i] = 0.05;
    }
  }
  return f;
}

// How far a cap's picture reaches above its foot.
const capRise = () => CAP.high * CAP.unit * LOOK.lean;

// Lights and draws one blank cap.
function* capPicture(f, lamp, glow) {
  const top = yield* lightUp(f, lamp, { reaches: [[6, 0.25]], soft: 1, samples: 10, glow });
  return yield* draw(f, top, { rise: capRise() });
}

// Signs made of two of the page's pictures: `over` lies on `under`, whose lines end a little before it. Its size is a share
// of the sign's, and so are its corner, the middle and the reach of what it covers.
const PAIRS = { plain: { under: "sheet", over: "find", size: 0.72, at: 0.32, middle: 0.65, reach: 0.33 } };

// Draws the sign `id` on `pen`, `size` points wide.
function drawSign(pen, { pictures }, id, size) {
  const pair = PAIRS[id];
  if (!pair) return pen.drawImage(pictures[id], 0, 0, size, size);
  pen.drawImage(pictures[pair.under], 0, 0, size, size);
  pen.globalCompositeOperation = "destination-out";
  pen.beginPath();
  pen.arc(pair.middle * size, pair.middle * size, pair.reach * size, 0, Math.PI * 2);
  pen.fill();
  pen.globalCompositeOperation = "source-over";
  pen.drawImage(pictures[pair.over], pair.at * size, pair.at * size, pair.size * size, pair.size * size);
}

// A small picture in one colour, `size` points wide.
function signOf(look, id, size, colour) {
  const canvas = canvasOf(size, size);
  const pen = canvas.getContext("2d");
  drawSign(pen, look, id, size);
  pen.globalCompositeOperation = "source-in";
  pen.fillStyle = colour;
  pen.fillRect(0, 0, size, size);
  return canvas;
}

// A colour as the lamp shows it where the desk is `here` bright.
function litColour(hex, lamp, here) {
  const lit = flatLight(lamp);
  return `rgb(${light(hex).map((v, c) => lights(v * lit[c] * here)).join(" ")})`;
}

// Where a cap's sign begins and its word stands, down from its back, when the one is over the other or alone.
function capRows({ h, sign, word }) {
  const { inset, unit } = CAP;
  const middle = (h + (inset.back - inset.front) * unit) / 2;
  if (!sign || !word) return { middle, sign: middle - (sign?.size ?? 0) / 2, word: middle + (word?.size ?? 0) * 0.36 };
  const half = (sign.size + word.size * 1.12) / 2;
  return { middle, sign: middle - half, word: Math.min(middle + half, h - inset.front * unit - word.size * CAP.hang) };
}

// Prints a cap's top: its sign over its word, beside it, or one of them, and a second small sign in a corner. The pen's
// corner is the cap's own.
function capPrint(pen, look, key, s, colour) {
  const { inset, unit } = CAP;
  const { middle, ...rows } = capRows(key);
  const sign = (id, x, y, size) => {
    const picture = signOf(look, id, Math.round(size * s), colour);
    pen.drawImage(picture, x, y, size, size);
  };
  pen.fillStyle = colour;
  pen.textAlign = "center";
  if (key.word) pen.font = `500 ${key.word.size}px ${key.word.font}`;
  if (key.beside) {
    const all = key.sign.size + 9 + pen.measureText(key.word.text).width;
    const from = (key.w - all) / 2 - 8;
    sign(key.sign.id, from, middle - key.sign.size / 2, key.sign.size);
    pen.textAlign = "left";
    pen.fillText(key.word.text, from + key.sign.size + 9, middle + key.word.size * 0.36);
  } else {
    if (key.sign) sign(key.sign.id, (key.w - key.sign.size) / 2, rows.sign, key.sign.size);
    if (key.word) pen.fillText(key.word.text, key.w / 2, rows.word);
  }
  if (key.second) printSecond(pen, look, key, s, sign);
}

// Prints the small sign in the corner of a cap's top; where it stands out, on a small plate nearer to the corner.
function printSecond(pen, look, { w, second: { id, size, on } }, s, sign) {
  const { inset, unit, plate } = CAP;
  const nearer = plate.edge + plate.over;
  const { beside, under } = on ? { beside: nearer, under: nearer } : CAP.second;
  const [x, y] = [w - inset.side * unit - size - beside, inset.back * unit + under];
  if (!on) return sign(id, x, y, size);
  const { over } = plate;
  pen.fillStyle = on.enter;
  pen.beginPath();
  roundBox(pen, x - over, y - over, size + 2 * over, size + 2 * over, plate.corner);
  pen.fill();
  return pen.drawImage(signOf(look, id, Math.round(size * s), on.enterInk), x, y, size, size);
}

// Prints a blank cap's picture: `at` is where the cap's corner is in it, in units, and `here` how bright its place is.
function printCap(picture, look, key, s, at, lamp, here) {
  const pen = picture.getContext("2d");
  pen.save();
  pen.scale(s, s);
  // The top lies high, so it shows further up than the cap's foot.
  pen.translate(at.x, at.y - (CAP.high - CAP.dish * 0.5) * CAP.unit * LOOK.lean);
  capPrint(pen, look, key, s, litColour(key.ink, lamp, here));
  if (key.led) {
    pen.fillStyle = key.led;
    pen.shadowColor = key.led;
    pen.shadowBlur = 5 * s;
    pen.beginPath();
    pen.arc(key.w / 2, CAP.inset.back * CAP.unit + 5.5, 2.4, 0, Math.PI * 2);
    pen.fill();
  }
  pen.restore();
}
