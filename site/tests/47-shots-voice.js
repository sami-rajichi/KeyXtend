// The stand-ins of the chapter Dictation: its key, and its bar over the keyboard. Only the bar that listens is drawn, and
// the others are grey.

Object.assign(SIGNS, {
  cloud: "M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z",
});

// The bar with a text or a note is as wide as this; at its end stand the round button for its choices and the cross.
const [BAR_WIDE, BAR_GAP] = [650, 6];
// The made-up words that it has typed. They stand larger than what a picture is drawn with.
const DICTATED = { en: "Lunch is at noon on Friday.", fr: "Le repas est vendredi à midi.", ar: "الغداء ظهر يوم الجمعة." };
const barButtons = (kit, y) => buttonsTo(kit, BAR_WIDE - 3, y, [...[2, 1].map((n) => wordIn(kit.lang, "voice-mend", n)), "", ""], BAR_GAP);

Object.assign(PICTURES, {
  "voice-key": { size: [176, 104], by: 1.692, draw: (kit) => {
    ground(kit);
    const at = (col, row) => keyAt([-18.3, -12], col, row);
    scrollPad(kit, 20, 62, 39);
    flatCap(kit, at(0, 0), "rclick");
    flatCap(kit, at(1, 0), "grab");
    flatCap(kit, at(2, 0), "shortcuts");
    flatCap(kit, at(2, 2), "clip");
    const mic = flatCap(kit, at(2, 1), "mic");
    arrow(kit, mic[0] + 24, mic[1] + 18);
    return { mic };
  } },
  "voice-bar": { size: [368, 48], by: 0.7, each: true, draw: (kit) => {
    const { pen, tones, wide, high } = kit;
    ground(kit);
    const [long, y] = [500, (high - 38) / 2 + 4];
    const [x, middle] = [(wide - long) / 2, y + 19];
    plainBox(kit, [x, y, long, 38], tones.key, 19);
    const round = (left, sign, fill, ink) => {
      const box = [left, y + 3, BUTTON, BUTTON];
      plainBox(kit, box, fill, BUTTON / 2);
      signAt(kit, sign, left + BUTTON / 2, middle, 14, ink);
      return box;
    };
    const cancel = round(x + 3, "close-tab", tones.soft, tones.ink);
    const settings = round(x + long - 3 - 2 * BUTTON - BAR_GAP, "settings", tones.soft, tones.ink);
    const stop = round(x + long - 3 - BUTTON, "box", tones.ink, tones.key);
    dot(kit, x + 52, middle, 4, RED);
    bar(kit, x + 64, middle, 56);
    plainBox(kit, [x + 134, y + 8, 54, 22], tones.soft, 11);
    bar(kit, x + 144, middle, 34);
    pen.fillStyle = tones.on;
    const wave = [x + 204, y + 6, 168, 26];
    for (let n = 0; n < 24; n += 1) {
      const tall = 4 + 20 * Math.abs(Math.sin(n * 0.9) * Math.sin(n * 0.31 + 0.6));
      pen.fillRect(wave[0] + n * 7, middle - tall / 2, 4, tall);
    }
    sayAt(kit, "0:07", settings[0] - 36, middle + 1);
    return { cancel, dot: grown([x + 48, middle - 4, 8, 8], 3), wave, settings, stop };
  } },
  // The bar's line and its button Download, which its size follows. In Arabic the line stands beside the button already.
  "voice-bar-none": grey([368, 48], CLOSE_BY, (kit) => {
    const [download] = buttonsTo(kit, BAR_WIDE - 3 - 2 * (BUTTON + BAR_GAP), 17, [`${wordIn(kit.lang, "voice-first", 2)} · 528 MB`]);
    return { download };
  }, (room, rtl) => partsSeen(room, BAR_WIDE - 71, -8, rtl ? -8 : 188)),
  "voice-bar-words": grey([176, 48], 0.75, (kit) => {
    const long = (wideAs(kit, DICTATED[kit.lang]) * 7) / 6;
    return { words: [kit.rtl ? barButtons(kit, 0)[0][0] - BAR_GAP - long : 12, 19, long, BUTTON] };
  }, (room, rtl, kit) => {
    const end = rtl ? barButtons(kit, 0)[0][0] : room - 8;
    return [[end - room, end]];
  }),
  "voice-bar-text": grey([368, 48], CLOSE_BY, (kit) => named(barButtons(kit, 17), "copy", "undo"),
    (room) => partsSeen(room, BAR_WIDE + 8, 0, 0)),
});
