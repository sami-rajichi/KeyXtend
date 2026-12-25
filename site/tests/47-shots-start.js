// The stand-ins of the chapter Start: the keyboard and its parts, the first words, the bubble, the icon's menu, a row of
// Settings and two banners.

const HELLO = { en: "Hello, how are you?", fr: "Bonjour, ça va ?", ar: "مرحبًا، كيف حالك؟" };

// A banner of the app, `high` on the page: its icon, `lines` bars for its text, and its two buttons `names` at the right end,
// alike in every language. Their words are the first that the lesson `page` names, or those `said` gives for a language.
const bannerOf = (page, names, high, lines, said = (lang) => namesIn(lang, page)) => ({ size: [368, high], by: 1, each: true, draw: (kit) => {
  const { tones, wide, lang, pen } = kit;
  const middle = high / 2 + 2;
  pen.font = pen.font.replace(/\d+px/, "9px");
  plainBox(kit, [7, 8, wide - 14, high - 12], tones.key, 6);
  plainBox(kit, [16, middle - 8, 16, 16], tones.on, 3);
  sayAt(kit, "X", 24, middle + 0.5, "center", tones.onInk);
  const words = said(lang);
  let end = wide - 17;
  const marks = names.toReversed().map((name, n) => {
    const word = words[names.length - 1 - n];
    const long = pen.measureText(word).width + 18;
    end -= long;
    const box = flatCap(kit, [end, middle - 10, long, 20]);
    sayAt(kit, word, end + long / 2, middle + 0.5, "center");
    end -= 4;
    return [name, box];
  });
  for (let n = 0; n < lines; n += 1) bar(kit, 37, middle + (n - (lines - 1) / 2) * 11.5, end - 41);
  return Object.fromEntries(marks);
} });

// The menu of the icon beside the clock, which stands alike in every language, with the pointer on its row `row`. That row
// says what `said` gives for a language. Gives the box of the menu and that of the row.
const MENU_ROWS = 5;
const menuOf = (row, name, said) => ({ size: [176, 154], by: 0.85, each: true, draw: (kit) => {
  const { pen, tones, wide, high, lang } = kit;
  // The menu is drawn small, so the paper under it is larger than the one there is.
  pen.fillStyle = tones.paper;
  pen.fillRect(0, 0, wide, high);
  const menu = [8, 12, wide - 16, 160];
  plainBox(kit, menu, tones.key, 8);
  for (let n = 0; n < MENU_ROWS; n += 1) if (n !== row) bar(kit, 38, 30 + n * 31, 78);
  const box = [12, 16 + row * 31, wide - 24, 28];
  plainBox(kit, box, tones.soft, 5);
  sayAt(kit, said(lang), 38, 31 + row * 31);
  arrow(kit, wide - 30, 30 + row * 31);
  return { menu, [name]: box };
} });

Object.assign(PICTURES, {
  "start-keyboard": { size: [368, 117], by: 1, each: true, draw: (kit) => marksOf(boardIn(kit), "bar", "main", "side", "space", "rclick", "grab") },
  "start-bar": { size: [368, 72], by: 2.6, each: true, draw: (kit) => {
    return marksOf(boardIn(kit, { at: [220.5, 1.2] }), "mode", "smaller", "s", "m", "l", "bigger", "minimise", "close");
  } },
  "start-side": { size: [176, 170], by: 1.93, draw: (kit) => {
    const marks = boardIn(kit, { at: [277.5, 19.5] });
    return { first: around(marks.rclick, marks.shortcuts), middle: around(marks.pad, marks.mic, marks.snip), last: around(marks.fill, marks.power) };
  } },
  "start-grip": partOf([1.5, 2], "grip", ["grip"]),
  "start-corner": partOf([311, 82], "corner", ["corner"], { off: [1, 1], each: false }),
  "type-shift": partOf([4.5, 67], "shift", ["shift"], { lit: "shift", off: [5, -1] }),
  "start-text": { size: [368, 80], by: 1.9, each: true, draw: (kit) => {
    const { pen, tones, wide, rtl, lang } = kit;
    const long = pen.measureText(HELLO[lang]).width;
    const [from, y] = [24, 21];
    plainBox(kit, [8, 6, wide - 16, 30], tones.key, 2);
    sayAt(kit, HELLO[lang], rtl ? wide - from : from, y, rtl ? "right" : "left");
    const end = rtl ? wide - from - long - 2 : from + long + 1;
    pen.fillStyle = tones.ink;
    pen.fillRect(end, y - 8, 1, 16);
    return { text: [rtl ? end + 2 : from, y - 8, long, 16], end: [end, y - 8, 1, 16] };
  } },
  "start-bubble": { size: [176, 104], by: 1.4, draw: (kit) => {
    const { tones, wide, high } = kit;
    const bubble = [wide - 74, high - 62, 48, 48];
    plainBox(kit, bubble, tones.key, 24);
    plainBox(kit, [wide - 62, high - 50, 24, 24], tones.on, 5);
    sayAt(kit, "X", wide - 50, high - 37, "center", tones.onInk);
    arrow(kit, wide - 40, high - 30);
    return { bubble };
  } },
  "start-tray-menu": menuOf(0, "show", (lang) => namesIn(lang, "start-away-2").at(-1)),
  "start-settings-signin": rowOf("start-auto", -1, toggle),
  "start-ask": bannerOf("start-update", ["yes", "no"], 72, 4),
  "start-simple": bannerOf("start-powers", ["got", "never"], 90, 5),
});
