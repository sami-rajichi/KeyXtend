// The named moments `cargo xtask site stills` saves as pictures: the window, the language, the lamp, and what is shown. A
// place is named by its page, and in a small window by the part of it.

const turning = (sheet, t) => ({ kind: "turning", from: sheet, to: sheet + 1, sheet, forward: true, left: sheet, right: sheet + 1, last: true, t });
const closed = { kind: "closed" };
const openAt = (page, part = 0) => ({ kind: "open", page, part });
const MOMENTS = {
  "01-closed-desk": ["big", "en", false, closed],
  "02-half-open": ["big", "en", false, { kind: "opening", to: 1, t: 0.33 }],
  "03-cover-coming-down": ["big", "en", false, { kind: "opening", to: 1, t: 0.62 }],
  "04-contents": ["big", "en", false, openAt("contents")],
  "05-open-spread": ["big", "en", false, openAt("words")],
  "06-page-turning": ["big", "en", false, turning(5, 0.4)],
  "07-evening-closed": ["big", "en", true, closed],
  "08-evening-open": ["big", "en", true, openAt("words")],
  "09-arabic": ["big", "ar", false, openAt("contents")],
  "10-card": ["wide", "en", false, closed, () => Book.reader.scene.cards.turn("windows")],
  "11-closed-desk-1366": ["wide", "en", false, closed],
  "12-open-spread-1366": ["wide", "fr", false, openAt("start")],
  "13-phone-closed": ["phone", "en", false, closed],
  "14-phone": ["phone", "en", false, openAt("words")],
  "15-phone-contents-arabic": ["phone", "ar", true, openAt("contents")],
  "16-low-phone": ["low", "en", false, openAt("words")],
  "17-low-phone-contents": ["low", "en", false, openAt("contents")],
  "18-plain-text": ["wide", "en", false, openAt("mouse-menu"), () => Book.read()],
  "19-title-page": ["wide", "en", false, openAt("title")],
  "20-title-page-evening-arabic": ["wide", "ar", true, openAt("title")],
  "21-title-page-phone": ["phone", "fr", false, openAt("title")],
  "22-plain-text-lesson": ["wide", "fr", true, openAt("mouse-grab"), () => {
    Book.read();
    document.querySelector("#fr-mouse-grab").scrollIntoView();
  }],
  "23-paper": ["wide", "en", false, openAt("title"), () => void toPaper()],
  "24-paper-lesson": ["wide", "ar", false, openAt("mouse-grab"), () => {
    toPaper();
    document.querySelector("#ar-mouse-grab").scrollIntoView();
  }],
};

// The chapter Mouse: its pages in the windows, languages and lamps one looks at. In a wide window two lie side by side, and
// the first stands for both. In a small one a page may go on, and those named here have a second part.
const OPEN = ["mouse", "mouse-list", "mouse-menu", "mouse-grab", "mouse-text", "mouse-several", "mouse-hold", "mouse-sounds", "mouse-works"];
const ALONE = [
  "mouse", "mouse-how", "mouse-list", "mouse-before", "mouse-menu", "mouse-menu-2", "mouse-grab", "mouse-grab-2", "mouse-text", "mouse-text-2",
  "mouse-several", "mouse-several-2", "mouse-hold", "mouse-off", "mouse-sounds", "mouse-sounds-2", "mouse-works", "mouse-asks",
];
const GOES_ON = {
  en: ["mouse-how", "mouse-before", "mouse-menu-2", "mouse-sounds", "mouse-asks"],
  fr: ["mouse-how", "mouse-before", "mouse-menu", "mouse-menu-2", "mouse-hold", "mouse-off", "mouse-sounds", "mouse-sounds-2", "mouse-works", "mouse-asks"],
  ar: ["mouse-before", "mouse-hold", "mouse-off", "mouse-sounds", "mouse-sounds-2", "mouse-asks"],
};
test("the stills show the second part of each page of the chapter that a phone cuts", ["phone"], async () => {
  for (const [lang, named] of Object.entries(GOES_ON)) {
    await opened({ at: `#${lang}-title` });
    const parts = countParts(Book.reader.scene.parts);
    same(named, ALONE.filter((name) => parts[name] > 1), lang);
  }
});

const both = (pages, more) => [...pages.map((page) => [page, 0]), ...more.map((page) => [page, 1])];
const LESSON = {
  wide: () => both(OPEN, []),
  big: () => both(OPEN, []),
  phone: (lang) => both(ALONE, GOES_ON[lang]),
  low: () => both(["mouse-menu", "mouse-menu-2"], ["mouse-menu", "mouse-menu-2"]),
};
const LAMPS = { day: false, evening: true };
for (const [size, lamp, langs] of [
  ["wide", "day", ["en", "fr", "ar"]], ["wide", "evening", ["en", "fr", "ar"]], ["big", "day", ["en", "fr", "ar"]], ["big", "evening", ["en"]],
  ["phone", "day", ["en", "fr", "ar"]], ["phone", "evening", ["ar"]], ["low", "day", ["fr"]], ["low", "evening", ["fr"]],
]) {
  for (const lang of langs) {
    for (const [page, part] of LESSON[size](lang)) {
      MOMENTS[`${size}-${page}${part > 0 ? "-goes-on" : ""}-${lang}-${lamp}`] = [size, lang, LAMPS[lamp], openAt(page, part)];
    }
  }
}

// Lays the book open as `view` says.
function layOpen({ page, part }) {
  const { reader } = Book;
  const at = placeOf(reader.scene.places, page, part);
  // One asked for that is not there would show the part before it once more.
  same(partAt(reader.scene.places, at), part, `the part of ${page}`);
  whole(reader.scene.shelf.bed(at));
  Object.assign(reader.machine, { closed: false, at });
  reader.rest({ kind: "open", at });
}

const STILLS = {};
// Adds the named moments `moments` to those that are saved.
function addStills(moments) {
  for (const [room, [size, lang, evening, view, then = () => {}]] of Object.entries(moments)) {
    STILLS[room] = { ...WINDOWS[size], dark: evening };
    const run = async () => {
      await opened({ lang, evening });
      const { scene } = Book.reader;
      if (view.kind === "opening") {
        whole(scene.shelf.bed(view.to));
        whole(coverOf(scene.shelf, view.to));
      }
      if (view.kind === "turning") scene.needs(view, false).forEach(whole);
      if (view.kind === "open") layOpen(view);
      else scene.show(view);
      await then();
      const seen = [...document.querySelectorAll(".now .shot img")].filter((img) => img.getClientRects().length > 0);
      await Promise.all(seen.map((img) => img.decode()));
      await painted();
    };
    Tests.all.stills.push({ name: room, room, run });
  }
}
addStills(MOMENTS);
