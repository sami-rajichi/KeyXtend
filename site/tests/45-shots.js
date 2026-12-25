// What the stand-ins for the pictures of the running app are drawn with, until those are taken: plainly in the themes'
// colours, each in a window as large as the picture. `cargo xtask site stand-ins` saves them.

// Each picture by its name: its size on the page, how much larger than on a screen it shows the app, whether each
// language has its own, and what draws it and gives its marks in the app's units.
const PICTURES = {};
const SHARP = 2;

// The signs on the keys, in a box of 24 units, as outlines.
const SIGNS = {
  rclick: "M12 7.3V10M19 10v5a7 7 0 0 1-14 0V9c0-3.5 2.6-6.5 6-7M15 4a2 2 0 1 0 4 0a2 2 0 1 0-4 0",
  grab: "M18 11.5V9a2 2 0 0 0-4 0v1.4M14 10V8a2 2 0 0 0-4 0v2M10 9.9V9a2 2 0 0 0-4 0v5M6 14a2 2 0 0 0-4 0M18 11a2 2 0 1 1 4 0v3a8 8 0 0 1-8 8h-4a8 8 0 0 1-8-8a2 2 0 1 1 4 0",
  settings: "M14 17H5M19 7h-9M14 17a3 3 0 1 0 6 0a3 3 0 1 0-6 0M4 7a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
  power: "M12 2v10M18.4 6.6a9 9 0 1 1-12.77.04",
  fill: "M3 21v-3l8-8M7 19h-4M11 8.5a5 5 0 1 0 10 0a5 5 0 1 0-10 0",
  shift: "M9 19a1 1 0 0 0 1 1h4a1 1 0 0 0 1-1v-7h5L12 4l-8 8h5z",
  back: "m15 18-6-6 6-6",
  next: "m9 18 6-6-6-6",
  less: "M5 12h14",
  more: "M5 12h14M12 5v14",
};

// What each picture is drawn with: a pen in the app's units, the colours, and the language's side.
function kitFor(lang, evening, { size: [wide, high], by }) {
  const canvas = seenOnly(canvasOf(wide * SHARP, high * SHARP));
  Object.assign(canvas.style, { position: "fixed", inset: "0", width: `${wide}px`, height: `${high}px`, zIndex: "9" });
  document.body.append(canvas);
  const pen = canvas.getContext("2d");
  pen.scale(SHARP * by, SHARP * by);
  const { look } = Book;
  const theme = evening ? look.et66.dark : look.native.light;
  const tones = { key: theme.key, ink: theme.legend, on: theme.enter, onInk: theme.enterInk, soft: `${theme.legend2}30`, line: `${theme.legend2}90` };
  // What is on: by day in the theme's colour, in the evening a dark key with a coloured sign and a small light.
  Object.assign(tones, evening
    ? { lit: theme.key, litInk: theme.enter, lamp: look.dolch.dark.ledOn, badge: theme.enterInk }
    : { lit: theme.enter, litInk: theme.enterInk, lamp: null, badge: theme.enter });
  tones.paper = litPaper(look, evening);
  pen.fillStyle = tones.paper;
  pen.fillRect(0, 0, wide / by, high / by);
  const rtl = lang === "ar";
  pen.direction = rtl ? "rtl" : "ltr";
  pen.font = rtl ? '13px "IBM Plex Sans Arabic"' : '12px "IBM Plex Sans"';
  return { pen, tones, lang, wide: wide / by, high: high / by, rim: LOOK.fade / by, rtl };
}

// A box with round corners in the colour `fill`, with a thin line around it.
function plainBox({ pen, tones }, [x, y, w, h], fill, round = 3) {
  boxPath(pen, x, y, w, h, round);
  Object.assign(pen, { fillStyle: fill, strokeStyle: tones.line, lineWidth: 0.7 });
  pen.fill();
  pen.stroke();
}

// The sign `name` of `size` units around x, y.
function signAt({ pen }, name, x, y, size, ink) {
  const by = size / 24;
  pen.save();
  pen.translate(x - 12 * by, y - 12 * by);
  pen.scale(by, by);
  Object.assign(pen, { strokeStyle: ink, lineWidth: 2, lineCap: "round", lineJoin: "round" });
  pen.stroke(new Path2D(SIGNS[name]));
  pen.restore();
}

// A flat key with a sign, lit or not. Gives its box, which is its mark.
function flatCap(kit, box, sign = null, on = false) {
  const { tones } = kit;
  const [x, y, w, h] = box;
  plainBox(kit, box, on ? tones.lit : tones.key);
  if (on && tones.lamp) dot(kit, x + w - 5, y + 5, 1.8, tones.lamp);
  if (sign) signAt(kit, sign, x + w / 2, y + h / 2, Math.min(w, h) * 0.6, on ? tones.litInk : tones.ink);
  return box;
}

function dot({ pen }, x, y, round, fill) {
  pen.fillStyle = fill;
  pen.beginPath();
  pen.arc(x, y, round, 0, Math.PI * 2);
  pen.fill();
}

// The round pad that scrolls, under the first two keys of the side block.
function scrollPad(kit, x, y, round) {
  const { pen, tones } = kit;
  plainBox(kit, [x - round, y - round, round * 2, round * 2], tones.key, round);
  const far = round * Math.SQRT1_2;
  pen.beginPath();
  for (const [dx, dy] of [[far, far], [far, -far]]) {
    pen.moveTo(x - dx, y - dy);
    pen.lineTo(x + dx, y + dy);
  }
  pen.stroke();
}

// The page fades a picture's edges, so nothing one must read, as `words` in a box, may reach into them. A picture of
// `parts` of a panel has edges at each of them, and words that none of them shows may lie anywhere.
function clearOfEdges({ wide, high, rim, parts = [[0, wide]] }, words, [x, y, w, h]) {
  const seen = parts.filter(([from, to]) => x < to && x + w > from);
  if (seen.length === 0) return;
  const room = Math.min(...seen.flatMap(([from, to]) => [x - from, to - x - w]), y, high - y - h);
  if (room < rim) throw new Error(`“${words}” is ${room.toFixed(1)} from the picture's edge`);
}

// How much larger than on a screen a picture shows a panel whose words one must read, and how far apart two parts of a
// panel stand in it.
const CLOSE_BY = 0.84;
const PARTED = 12;

// The parts of a panel that a picture of `room` units shows, as the panel is wider: up to its end `to` only, or also
// what lies between `from` and `left`, where the lines begin.
const partsSeen = (room, to, from, left) => (left > from ? [[from, left], [to - room + left - from + PARTED, to]] : [[to - room, to]]);

// The soft edges of two parts that stand side by side, the second from `at` on, with the page's paper between them.
function seamBefore({ pen, high, rim, tones: { paper } }, at) {
  const [x, wide] = [at - PARTED - rim, PARTED + 2 * rim];
  const seam = pen.createLinearGradient(x, 0, x + wide, 0);
  const soft = rim / wide;
  for (const [share, there] of [[0, "00"], [soft, "ff"], [1 - soft, "ff"], [1, "00"]]) seam.addColorStop(share, paper + there);
  pen.fillStyle = seam;
  pen.fillRect(x, 0, wide, high);
}

// Draws only the `parts` of a panel, side by side. Gives each mark where its thing then is.
function partly(kit, parts, draw) {
  const { pen, high } = kit;
  const starts = parts.map((_, n) => parts.slice(0, n).reduce((sum, [from, to]) => sum + to - from + PARTED, 0));
  let marks = {};
  for (const [n, [from, to]] of parts.entries()) {
    pen.save();
    pen.beginPath();
    pen.rect(starts[n], 0, to - from, high);
    pen.clip();
    pen.translate(starts[n] - from, 0);
    marks = draw({ ...kit, parts });
    pen.restore();
  }
  for (const at of starts.slice(1)) seamBefore(kit, at);
  const put = (x) => {
    const n = Math.max(0, parts.findLastIndex(([from]) => x >= from));
    const [from, to] = parts[n];
    return starts[n] + Math.min(Math.max(x, from), to) - from;
  };
  return Object.fromEntries(Object.entries(marks).map(([name, [x, y, w, h]]) => [name, [put(x), y, put(x + w) - put(x), h]]));
}

// `words` in one line whose middle is at `y`: from `x` on, to it, or around it.
function sayAt(kit, words, x, y, align = "left", ink = kit.tones.ink) {
  const { pen } = kit;
  Object.assign(pen, { fillStyle: ink, textAlign: align, textBaseline: "middle" });
  const { actualBoundingBoxLeft: before, actualBoundingBoxRight: after } = pen.measureText(words);
  clearOfEdges(kit, words, [x - before, y - 5, before + after, 10]);
  pen.fillText(words, x, y);
}

// Words nobody needs to read here, as a bar.
function bar({ pen, tones }, x, y, wide) {
  pen.fillStyle = tones.line;
  pen.fillRect(x, y - 2, wide, 4);
}

// The system's plain arrow with its tip at x, y.
function arrow({ pen }, x, y) {
  pen.save();
  pen.translate(x, y);
  Object.assign(pen, { fillStyle: "#fff", strokeStyle: "#000", lineWidth: 1, lineJoin: "round" });
  pen.beginPath();
  for (const [px, py] of [[0, 0], [0, 16], [4, 12.4], [6.6, 18.4], [9, 17.4], [6.4, 11.6], [11.4, 11.4]]) pen.lineTo(px, py);
  pen.closePath();
  pen.fill();
  pen.stroke();
  pen.restore();
}

// A file's sheet with lines on it.
function sheet(kit, x, y, fill = kit.tones.key) {
  const { pen, tones } = kit;
  plainBox(kit, [x, y, 34, 42], fill, 2);
  pen.fillStyle = tones.line;
  for (const [n, wide] of [22, 22, 14].entries()) pen.fillRect(x + 6, y + 12 + n * 7, wide, 1.4);
  return [x, y, 34, 42];
}

// A folder as wide as a file.
function folder(kit, x, y) {
  for (const box of [[x, y, 17, 10], [x, y + 4, 38, 30]]) for (const fill of [kit.tones.paper, kit.tones.soft]) plainBox(kit, box, fill, 2);
  return [x, y, 38, 34];
}

// The small picture beside the pointer at x, y, with the sign of the lit key, and with `words` if it says any. It stands
// below at the right, or at the left where there is no room.
function badge(kit, sign, tipX, tipY, words = "") {
  const { pen, tones } = kit;
  const [w, h] = [words ? 34 + pen.measureText(words).width : 27, 19];
  const [x, y] = [tipX + 16 + w > kit.wide - kit.rim ? tipX - 16 - w : tipX + 16, tipY + 18];
  const box = [x, y, w, h];
  if (words) clearOfEdges(kit, words, box);
  plainBox(kit, box, tones.badge, 9.4);
  signAt(kit, sign, x + 13.5, y + 9.5, 13, tones.litInk);
  if (words) sayAt(kit, words, x + 25, y + 10, "left", tones.litInk);
  return box;
}

// A ring of `wide` units around x, y.
function circle({ pen, tones }, x, y, wide, line, there) {
  Object.assign(pen, { globalAlpha: there, strokeStyle: tones.on, lineWidth: line });
  pen.beginPath();
  pen.arc(x, y, (wide - line) / 2, 0, Math.PI * 2);
  pen.stroke();
  pen.globalAlpha = 1;
}
