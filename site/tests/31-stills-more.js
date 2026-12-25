// The stills of the chapters after Mouse, in fewer windows. Each names the pages that lie at the left of an open book, all of
// its pages, and those that a phone cuts, for each language.
const CHAPTERS = {
  scroll: {
    open: ["scroll", "scroll-list", "scroll-stop", "scroll-set", "scroll-works"],
    alone: ["scroll", "scroll-how", "scroll-list", "scroll-read", "scroll-stop", "scroll-side", "scroll-set", "scroll-set-2", "scroll-works", "scroll-asks"],
    goesOn: {
      en: ["scroll-read"],
      fr: ["scroll-read", "scroll-set"],
      ar: ["scroll-read", "scroll-asks"],
    },
  },
  shortcuts: {
    open: ["shortcuts", "shortcuts-list", "shortcuts-one", "shortcuts-three", "shortcuts-switch", "shortcuts-order", "shortcuts-works"],
    alone: [
      "shortcuts", "shortcuts-how", "shortcuts-list", "shortcuts-open", "shortcuts-one", "shortcuts-two", "shortcuts-three", "shortcuts-copy",
      "shortcuts-switch", "shortcuts-power", "shortcuts-order", "shortcuts-order-2", "shortcuts-works", "shortcuts-asks",
    ],
    goesOn: {
      en: ["shortcuts-power", "shortcuts-asks"],
      fr: ["shortcuts-how", "shortcuts-open", "shortcuts-copy", "shortcuts-switch", "shortcuts-power", "shortcuts-asks"],
      ar: ["shortcuts-how", "shortcuts-open", "shortcuts-two", "shortcuts-copy", "shortcuts-asks"],
    },
  },
  words: {
    open: ["words", "words-list", "words-emails", "words-pause", "words-ending", "words-learns", "words-works"],
    alone: [
      "words", "words-how", "words-list", "words-finish", "words-emails", "words-forget", "words-pause", "words-password", "words-ending",
      "words-ending-2", "words-learns", "words-empty", "words-works", "words-asks",
    ],
    goesOn: { en: ["words-emails"], fr: ["words-emails", "words-forget", "words-ending"], ar: ["words-emails", "words-empty"] },
  },
  snip: {
    open: ["snip", "snip-list", "snip-window", "snip-draw", "snip-cover", "snip-video", "snip-play", "snip-works"],
    alone: [
      "snip", "snip-how", "snip-list", "snip-part", "snip-window", "snip-save", "snip-draw", "snip-tools", "snip-cover", "snip-close",
      "snip-video", "snip-video-2", "snip-play", "snip-panel", "snip-works", "snip-asks",
    ],
    goesOn: {
      en: ["snip-how", "snip-list", "snip-part", "snip-tools", "snip-cover", "snip-panel"],
      fr: [
        "snip-how", "snip-list", "snip-part", "snip-save", "snip-draw", "snip-tools", "snip-cover", "snip-video-2", "snip-panel",
        "snip-works", "snip-asks",
      ],
      ar: ["snip-how", "snip-list", "snip-part", "snip-save", "snip-tools", "snip-cover", "snip-video-2"],
    },
  },
  voice: {
    open: ["voice", "voice-list", "voice-say", "voice-panel", "voice-folder", "voice-options", "voice-cloud", "voice-leave", "voice-works"],
    alone: [
      "voice", "voice-how", "voice-list", "voice-first", "voice-say", "voice-mend", "voice-panel", "voice-other", "voice-folder", "voice-history",
      "voice-options", "voice-compare", "voice-cloud", "voice-cloud-2", "voice-leave", "voice-card", "voice-works", "voice-asks",
    ],
    goesOn: {
      en: ["voice-list", "voice-first", "voice-folder", "voice-history", "voice-cloud-2", "voice-leave", "voice-works", "voice-asks"],
      fr: [
        "voice-list", "voice-first", "voice-mend", "voice-panel", "voice-folder", "voice-history", "voice-cloud", "voice-cloud-2",
        "voice-leave", "voice-works", "voice-asks",
      ],
      ar: [
        "voice-list", "voice-first", "voice-mend", "voice-panel", "voice-folder", "voice-history", "voice-cloud-2", "voice-works",
        "voice-asks",
      ],
    },
  },
};
for (const [chapter, { open, alone, goesOn }] of Object.entries(CHAPTERS)) {
  test(`the stills show the second part of each page of ${chapter} that a phone cuts`, ["phone"], async () => {
    for (const lang of Book.langs) {
      await opened({ at: `#${lang}-title` });
      const parts = countParts(Book.reader.scene.parts);
      same(goesOn[lang], alone.filter((name) => parts[name] > 1), lang);
    }
  });
  for (const lang of ["en", "fr", "ar"]) {
    for (const [size, lamp, pages] of [["wide", "day", both(open, [])], ["wide", "evening", both(open, [])], ["phone", "day", both(alone, goesOn[lang])]]) {
      const named = ([page, part]) => [`${size}-${page}${part > 0 ? "-goes-on" : ""}-${lang}-${lamp}`, [size, lang, LAMPS[lamp], openAt(page, part)]];
      addStills(Object.fromEntries(pages.map(named)));
    }
  }
}
