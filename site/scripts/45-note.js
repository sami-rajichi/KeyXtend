// The picture of the note that says how one turns the pages: a small sheet of cream paper under a strip of yellow tape,
// with a drawing of the book and one sentence.

const NOTE = {
  // A high note for the wood, its drawing over its words, and a low one for a small window, where it stands beside them.
  // Each has its size, how far it is turned, its rim, the drawing's size and how far that is from the words.
  high: { wide: 154, turn: -0.055, rim: 14, head: 22, art: [104, 66], apart: 13 },
  low: { wide: 290, turn: -0.03, rim: 13, head: 11, art: [74, 47], apart: 14 },
  // The letters' size and the height of a line, and of an Arabic one.
  words: { size: 14.5, line: 1.36, arabic: 1.5 },
  // The tape: its size, how much of it lies on the paper, its teeth, and how much of what is under it one still sees.
  tape: { wide: 56, high: 17, on: 0.55, tooth: 2.6, deep: 1.7, clear: 0.2 },
  // The paper lies this high, and its lower corners stand up: how far in, and how high the outer and the inner one.
  lies: 0.6,
  corner: { reach: 60, high: [8, 3] },
  // The room around it for its shadow.
  room: 15,
};

// The words of `text` in lines no longer than `most`, as `pen` writes them; all are about as long.
function wrapped(pen, text, most) {
  const cut = (wide) => text.split(" ").reduce((lines, word) => {
    const longer = lines.length > 0 ? `${lines[lines.length - 1]} ${word}` : word;
    return lines.length > 0 && pen.measureText(longer).width <= wide ? [...lines.slice(0, -1), longer] : [...lines, word];
  }, []);
  const { length } = cut(most);
  let wide = most;
  while (wide > most / 2 && cut(wide - 2).length === length) wide -= 2;
  return cut(wide).map((words) => ({ words, wide: pen.measureText(words).width }));
}

// What the note is like: its size, the box of its drawing, and its lines with where they stand, all from its corner.
function noteForm(name, { text, rtl, alone }) {
  const { wide, turn, rim, head, art: [across, down], apart } = NOTE[name];
  const { size, line, arabic } = NOTE.words;
  const pen = canvasOf(1, 1).getContext("2d");
  const font = `500 ${size * (rtl ? LOOK.arabic : 1)}px ${rtl ? '"IBM Plex Sans Arabic"' : '"IBM Plex Sans"'}`;
  pen.font = font;
  const beside = name === "low";
  const inner = wide - 2 * rim - (beside ? across + apart : 0);
  const row = size * (rtl ? arabic : line);
  const lines = wrapped(pen, text, inner);
  const block = lines.length * row;
  const high = beside ? Math.max(down, block) + 2 * head : head + down + apart + block + rim;
  // The drawing and the words beside it stand in the middle together.
  const start = beside ? (wide - across - apart - Math.max(...lines.map((one) => one.wide))) / 2 : (wide - across) / 2;
  const artLeft = beside && rtl ? wide - start - across : start;
  const x = beside ? (rtl ? artLeft - apart : artLeft + across + apart) : wide / 2;
  const top = beside ? (high - block) / 2 : head + down + apart;
  return {
    wide, high, turn: rtl ? -turn : turn, inner, font, rtl, alone, align: beside ? (rtl ? "right" : "left") : "center",
    art: { x: artLeft, y: beside ? (high - down) / 2 : head, wide: across, high: down },
    lines: lines.map((one, n) => ({ ...one, x, y: top + (n + 0.74) * row })),
  };
}

// How far the tape stands past the paper's head.
const noteTape = () => NOTE.tape.high * (1 - NOTE.tape.on);

// The size of the turned note with its tape.
function noteReach({ wide, high, turn }) {
  const [c, s] = [Math.cos(turn), Math.abs(Math.sin(turn))];
  return { wide: wide * c + high * s, high: high * c + wide * s + noteTape() };
}

// How much of the tape is at a point, x from its middle and y down from its head: its short ends are cut in teeth.
function tapeAt(x, y, s) {
  const { wide, high, tooth, deep } = NOTE.tape;
  const cut = wide / 2 - Math.abs((((y / tooth) % 1) + 1) % 1 - 0.5) * 2 * deep;
  return clamp(Math.min(cut - Math.abs(x), y, high - y) * s + 0.5);
}

// How high the paper lies at x, y from its corner: flat under the tape, with its lower corners standing up.
function noteHeight(x, y, { wide, high, rtl }) {
  const { reach, high: [outer, inner] } = NOTE.corner;
  const up = (from, most) => most * (Math.max(0, from + y - high + reach) / reach) ** 2;
  return NOTE.lies + up(x - wide, rtl ? inner : outer) + up(-x, rtl ? outer : inner);
}

// The note as a relief, turned about the middle of its picture.
function noteRelief(tones, form, s) {
  const { room, tape } = NOTE;
  const reach = noteReach(form);
  const f = relief(reach.wide + 2 * room, reach.high + 2 * room, s);
  const [paper, strip] = [light(tones.note), light(tones.enter)];
  const [c, d] = [Math.cos(form.turn), Math.sin(form.turn)];
  const from = { x: room + reach.wide / 2, y: room + (reach.high + noteTape()) / 2 };
  for (let j = 0, i = 0; j < f.h; j += 1) {
    const down = (j + 0.5) / s - from.y;
    for (let n = 0; n < f.w; n += 1, i += 1) {
      const across = (n + 0.5) / s - from.x;
      const x = across * c + down * d + form.wide / 2;
      const y = down * c - across * d + form.high / 2;
      const there = clamp(insideBox(x, y, form.wide, form.high, 1.2) * s + 0.5);
      const over = tapeAt(x - form.wide / 2, y + noteTape(), s);
      if (there === 0 && over === 0) continue;
      const shown = there + over * (1 - tape.clear) * (1 - there);
      const grain = 1 + (noise(x * 1.1, y * 1.1) - 0.5) * 0.03 + (noise(x * 0.09, y * 0.09) - 0.5) * 0.03;
      const silk = 1 + (noise(x * 0.5, y * 0.05 + 3) - 0.5) * 0.12;
      const part = there > 0 ? over * (1 - tape.clear) : 1;
      f.a[i] = shown * 255;
      f.z[i] = noteHeight(x, y, form) * Math.max(there, 0.5) + over * 0.35;
      f.r[i] = mix(paper[0] * grain, strip[0] * silk, part);
      f.g[i] = mix(paper[1] * grain, strip[1] * silk, part);
      f.b[i] = mix(paper[2] * grain, strip[2] * silk, part);
      f.shine[i] = 0.06 * over;
    }
  }
  return { f, from };
}

// Draws the note `form` with its shadow: its picture, whose middle is the paper's, and that middle in units.
function* notePicture(look, form, s, { evening, glow }) {
  const lamp = evening ? LOOK.evening : LOOK.day;
  const { f, from } = noteRelief(look.et66.light, form, s);
  yield;
  const shade = yield* shadow(f, lamp);
  const top = yield* lightUp(f, lamp, { reaches: [[3, 0.2]], samples: 10, glow });
  const bare = yield* draw(f, top, { rise: NOTE.corner.high[0] * LOOK.lean });
  const canvas = canvasOf(bare.width, bare.height);
  const pen = canvas.getContext("2d");
  const rise = canvas.height - f.h;
  laySoft(pen, shade, 0, rise);
  pen.drawImage(bare, 0, 0);
  pen.translate(0, rise);
  pen.scale(s, s);
  pen.translate(from.x, from.y - NOTE.lies * LOOK.lean);
  pen.rotate(form.turn);
  pen.translate(-form.wide / 2, -form.high / 2);
  const here = glow(from.x, from.y);
  const tones = Object.fromEntries(Object.entries(noteInks(look)).map(([name, hex]) => [name, litColour(hex, lamp, here)]));
  noteWords(pen, form, tones.ink);
  noteDrawing(pen, form, tones);
  return { picture: canvas, middle: { x: from.x, y: from.y + rise / s } };
}

// What the note is written and drawn with, from the book's own colours. It is cream paper by either lamp, as the cover's
// letters are.
function noteInks({ native: { light: ink }, icon }) {
  return { ink: ink.legend, page: ink.key, line: ink.legend2, cloth: icon.xTop };
}

function noteWords(pen, { lines, font, rtl, align }, colour) {
  Object.assign(pen, { font, fillStyle: colour, textAlign: align, direction: rtl ? "rtl" : "ltr" });
  for (const { words, x, y } of lines) pen.fillText(words, x, y);
}
