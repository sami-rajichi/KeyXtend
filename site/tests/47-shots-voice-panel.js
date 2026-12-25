// The stand-ins of the chapter Dictation that show parts of the Voice panel. Two are drawn, and the others are grey.

// The panel's own width in the app, how far its buttons stand from its sides, and where a row's words end beside the arrows.
const [VOICE_WIDE, VOICE_SIDE, VOICE_END] = [600, 14, 538];

// The panel from edge to edge down to its foot at y, and the ground of the page under it.
function panelTo(kit, y) {
  const { tones, wide } = kit;
  ground(kit);
  plainBox(kit, [1, -20, wide - 2, y + 20], tones.key, 8);
}
const ofPanel = (high, draw) => ({ size: [368, high], by: 368 / VOICE_WIDE, each: true, draw });

// A grey part of the panel, close enough to be read: from its left end to `left`, then the rest up to its end `to`. In
// Arabic `right` is where the left part ends, as the words stand at the right there.
const panelGrey = (high, marks, { left = 0, right = 0, to = VOICE_WIDE } = {}) =>
  grey([368, high], CLOSE_BY, marks, (room, rtl) => partsSeen(room, to, 0, rtl ? right : left));
// The buttons of the panel's foot at y: `first` at the left, and the strongest at the right.
const voiceFoot = (kit, y, first, main) => [...buttonsFrom(kit, VOICE_SIDE, y, first), ...buttonsTo(kit, VOICE_WIDE - VOICE_SIDE, y, [main])];
const modelsFoot = (kit, y) => {
  const [gone, get, use] = [["voice-folder", 3], ["voice-other", 3], ["voice-other", 4]].map(([page, n]) => wordIn(kit.lang, page, n));
  return named(voiceFoot(kit, y, [gone, get], use), "delete", "download", "use");
};
// The free room of a row whose words are `long` units wide, beside `mark` units at its end.
const freeOf = ({ rtl }, y, long, { from = 50, end = VOICE_END, mark = 0, left = 0, right = 0 } = {}) => {
  const last = end - (mark ? mark + 8 : 0);
  return amidRoom(rtl ? [from, Math.min(right || VOICE_WIDE, last - long - 16)] : [from + long + 16, left || last], y);
};

Object.assign(PICTURES, {
  "voice-ask": grey([368, 48], CLOSE_BY, (kit) => ({ yes: buttonsTo(kit, VOICE_WIDE - VOICE_SIDE, 17, ["", wordIn(kit.lang, "voice-first", 3)])[1] }),
    (room, _, { lang }) => partsSeen(room, VOICE_WIDE, ...{ en: [0, 335], fr: [160, 393], ar: [0, 0] }[lang])),
  "voice-home": panelGrey(176, (kit) => {
    const row = freeOf(kit, 2, wideAs(kit, wordIn(kit.lang, "voice-cloud", 1, 1)), { from: kit.rtl ? 170 : 78, left: 300 });
    return { row, next: [554, 90, 38, 46] };
  }, { left: 300 }),
  "voice-models": panelGrey(96, (kit) => ({ row: freeOf(kit, 51, 90, { from: kit.rtl ? 170 : 50, mark: 70, left: 250 }) }), { left: 250, right: 44, to: VOICE_END + 8 }),
  "voice-models-use": grey([368, 48], CLOSE_BY, (kit) => {
    const { download, use } = modelsFoot(kit, 4);
    return { download, use };
  }, (room, _, kit) => {
    const [x, , w] = modelsFoot(kit, 4).download;
    return partsSeen(room, VOICE_WIDE, x - 8, x + w + 8);
  }),
  "voice-models-delete": grey([272, 48], CLOSE_BY, (kit) => ({ delete: modelsFoot(kit, 4).delete })),
  // The line's words are smaller than those on the buttons, so it is shown larger.
  "voice-models-folder": grey([368, 48], 0.92, (kit) => {
    const [change, open] = [[4, 1], [2, 0]].map(([n, at]) => wordIn(kit.lang, "voice-folder", n, at));
    const [first, opens] = buttonsTo(kit, VOICE_WIDE - VOICE_SIDE, 15, [change, open]);
    return { folder: kit.rtl ? [first[0] - 243, 17, 235, 28] : [VOICE_SIDE, 17, 210, 28], open: opens };
  }, (room, _, { lang }) => partsSeen(room, VOICE_WIDE, 0, { en: 235, fr: 275, ar: 0 }[lang])),
  "voice-history": panelGrey(88, (kit) => {
    const { lang } = kit;
    const [, pin, insert] = voiceFoot(kit, 64, [wordIn(lang, "voice-mend", 2), wordIn(lang, "voice-history", 4)], wordIn(lang, "voice-history", 3));
    return { row: freeOf(kit, 2, wideAs(kit, DICTATED[lang]), { end: 584, left: 300, right: 250 }), pin, insert };
  }, { left: 300, right: 250 }),
  "voice-options": ofPanel(96, (kit) => {
    const { pen, tones, lang, rtl } = kit;
    panelTo(kit, 200);
    // The row's name, and the free room between it and its controls that begin at `end`.
    const row = (y, name, end) => {
      const long = name ? pen.measureText(name).width : 130;
      const x = rtl ? end - 9 - long : 20;
      if (name) sayAt(kit, name, rtl ? end - 9 : 20, y + 23, rtl ? "right" : "left");
      else bar(kit, x, y + 23, long);
      return amidRoom(rtl ? [16, x - 16] : [x + long + 16, end], y);
    };
    const [silence, stays] = [2, 3].map((n) => wordIn(lang, "voice-options", n));
    plainBox(kit, [498, 17, 40, 22], tones.on, 11);
    dot(kit, 527, 28, 6, tones.onInk);
    bar(kit, 466, 28, 24);
    const steps = (y) => {
      for (const [x, sign] of [[374, "less"], [506, "more"]]) {
        plainBox(kit, [x, y + 9, 30, 28], tones.soft, 6);
        signAt(kit, sign, x + 15, y + 23, 14, tones.ink);
      }
      bar(kit, 440, y + 23, 30);
    };
    steps(53);
    steps(101);
    row(53, "", 374);
    return { switch: row(5, silence, 458), time: row(101, stays, 374) };
  }),
  "voice-read": panelGrey(112, (kit) => {
    const [start] = buttonsTo(kit, VOICE_WIDE - VOICE_SIDE, 75, [wordIn(kit.lang, "voice-compare", 3)]);
    return { models: grown([kit.rtl ? 242 : 12, 28, 170, 28], 2), start };
  }, { left: 240 }),
  "voice-cloud-top": ofPanel(60, (kit) => {
    const { tones, lang, rtl } = kit;
    panelTo(kit, 200);
    plainBox(kit, [8, 5, VOICE_WIDE - 16, 34], tones.soft, 8);
    signAt(kit, "cloud", 24, 22, 14, tones.ink);
    const name = wordIn(lang, "voice-cloud", 1, 2);
    sayAt(kit, name, rtl ? 490 : 40, 23, rtl ? "right" : "left");
    bar(kit, 500, 22, 24);
    plainBox(kit, [534, 11, 40, 22], tones.on, 11);
    dot(kit, 563, 22, 6, tones.onInk);
    plainBox(kit, [16, 57, 22, 22], tones.key, 6);
    for (const [n, long] of [150, 90].entries()) bar(kit, rtl ? 468 - long : 50, 61 + n * 18, long);
    plainBox(kit, [478, 57, 60, 22], tones.soft, 11);
    bar(kit, 488, 68, 40);
    return { switch: rtl ? [220, 5, 40, 34] : [420, 5, 40, 34] };
  }),
  "voice-cloud-foot": panelGrey(84, (kit) => ({ on: voiceFoot(kit, 50, [], wordIn(kit.lang, "voice-cloud", 2, -1))[0] }), { left: 300, right: 250 }),
  "voice-cloud-card": grey([200, 64], CLOSE_BY, (kit) => ({ confirm: buttonsTo(kit, kit.wide - VOICE_SIDE, 17, [wordIn(kit.lang, "voice-cloud", 3)])[0] })),
  "voice-cloud-key": panelGrey(47, (kit) => ({ paste: buttonsTo(kit, 584, 9, [0, 1].map((n) => wordIn(kit.lang, "voice-cloud-2", 1, n)))[0] })),
  "voice-card": panelGrey(80, (kit) => {
    const { lang } = kit;
    const [check, use] = voiceFoot(kit, 50, [wordIn(lang, "voice-card", 3)], wordIn(lang, "voice-card", 4));
    return { row: freeOf(kit, 2, 125, { end: 584, mark: 100, left: 256, right: 176 }), check, use };
  }, { left: 256, right: 176 }),
});
