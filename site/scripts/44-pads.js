// The two pads: the big one with the two systems, and the small one with the languages, the lamp, the sound and the
// search.

const PADS = {
  // The size of each kind of cap, of its sign, its word and its second sign, and the gap after it if it is no usual one:
  // on a small phone a finger needs more.
  big: { w: 146, h: 140, sign: 52, word: 21, second: 19 },
  wide: { w: 199, h: 62, sign: 24, word: 18, second: 15, gap: 10 },
  low: { w: 140, h: 60, sign: 20, word: 15.5, second: 13 },
  // A language's cap has two letters, and a tool's its sign over its word.
  tongue: { w: 54, h: 62, word: 18 },
  tool: { w: 82, most: 96, h: 62, sign: 21, word: 13.5 },
  smallTongue: { w: 42.5, h: 60, word: 16, gap: 9 },
  smallTool: { w: 84, h: 60, sign: 20, word: 13.8, gap: 9 },
  lowTongue: { w: 52, h: 56, word: 16 },
  lowTool: { w: 80, most: 90, h: 56, sign: 19, word: 13 },
  // The least size of a tool's word in pixels, for which its cap grows up to `most`: how wide the longest word is, of its
  // size, and what is left of the cap's top beside it.
  legible: 12,
  long: 4.5,
  rim: 4,
  // How far one row of small caps keeps from the window's sides, and how far apart two targets are, in pixels.
  edge: 5,
  apart: 1.6,
  // An Arabic letter that stands alone is small in its line, so it is drawn larger.
  arabic: 1.25,
};

// A tool's cap where a unit is `u` pixels: as large as usual, or larger if its word needs it, and at the `most` so wide.
function toolSize(tool, u, most = tool.most) {
  const { legible, long, rim } = PADS;
  const beside = 2 * CAP.inset.side * CAP.unit + rim;
  const word = Math.min(Math.max(tool.word, legible / u), (most - beside) / long);
  return { ...tool, word, w: Math.max(Math.min(tool.w, most), word * long + beside) };
}

// The caps of a phone's one row: a language's takes the place a finger needs, and a tool's what is left for its word.
function rowSizes({ u, wide }) {
  const { smallTongue, smallTool, edge, apart } = PADS;
  const tongue = { ...smallTongue, w: Math.max(smallTongue.w, (TARGET + apart) / u - smallTongue.gap) };
  const left = wide - 2 * (edge + PLATE.edge) - 3 * (tongue.w + tongue.gap) - 2 * smallTool.gap;
  return { tongue, tool: toolSize(smallTool, u, left / 3) };
}

// The sizes of the caps of each pad in the window `room`.
const padSizes = (room) => ({
  wide: () => ({ system: PADS.big, tongue: PADS.tongue, tool: toolSize(PADS.tool, room.u) }),
  upright: () => ({ system: PADS.wide, ...rowSizes(room) }),
  low: () => ({ system: PADS.low, tongue: PADS.lowTongue, tool: toolSize(PADS.lowTool, room.u) }),
})[room.shape]();

// A cap's colours: pale ones for the systems, grey ones for the tools.
function capTones(look, evening) {
  const tones = look.dolch[evening ? "dark" : "light"];
  const skirt = (side, face) => (evening ? hexOf(light(side).map((v, c) => mix(v, light(face)[c], CAP.shine))) : side);
  return {
    pale: { face: tones.key, skirt: skirt(tones.skirtKey, tones.key), ink: tones.legend },
    grey: { face: tones.keyMod, skirt: skirt(tones.skirtKeyMod, tones.keyMod), ink: tones.legendMod },
    led: tones.ledOn,
  };
}

const hexOf = (rgb) => `#${rgb.map((v) => lights(v).toString(16).padStart(2, "0")).join("")}`;

// The caps of both pads as rows. `room` is the window's, `names` are the words on the caps, `on` the language that is
// chosen, `own` the reader's own system if it is known, and `rtl` whether its words are Arabic.
function padRows(look, { room, evening, on, sound, names, rtl, own = null }) {
  const { pale, grey, led } = capTones(look, evening);
  const { system: size, tongue: small, tool: key } = padSizes(room);
  const arabic = '"IBM Plex Sans Arabic"';
  const system = (id) => ({
    id, ...pale, w: size.w, h: size.h, gap: size.gap, beside: room.shape !== "wide",
    sign: { id, size: size.sign },
    word: { text: names[id], size: size.word, font: "Rubik" },
    second: { id: "download", size: size.second, on: id === own ? look.native.light : null },
  });
  const tongue = (id) => {
    const word = id === "ar" ? { size: small.word * PADS.arabic, font: arabic } : { size: small.word, font: "Rubik" };
    return { id, ...grey, w: small.w, h: small.h, gap: small.gap, led: id === on ? led : null, word: { text: names[id], ...word } };
  };
  const tool = (id, sign) => ({
    id, ...grey, w: key.w, h: key.h, gap: key.gap,
    sign: { id: sign, size: key.sign },
    word: { text: names[id], size: key.word * (rtl ? LOOK.arabic : 1), font: rtl ? arabic : "Rubik" },
  });
  const tongues = ["en", "fr", "ar"].map(tongue);
  const tools = [tool("lamp", evening ? "day" : "evening"), tool("sound", sound ? "sound" : "quiet"), tool("plain", "plain")];
  const [windows, linux] = [system("windows"), system("linux")];
  if (room.shape === "upright") return { systems: [[windows, linux]], tools: [[...tongues, ...tools]] };
  return { systems: [[windows], [linux]], tools: tongues.map((one, n) => [one, tools[n]]) };
}
