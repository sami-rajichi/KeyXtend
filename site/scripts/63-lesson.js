// What a lesson's page shows beside its words: the steps' numbers, the same numbers on the pictures, and the names over
// a picture's things. Where they stand on a picture its own marks say, in hundredths of it.

// Where a number stands on the box of its thing: two shares of the box, then a move from there in units, to the right and
// down. The page does not know of the move: a number whose place lay far above its picture would be torn at a column's end.
const PUT = {
  // At the corner where a line begins, over the middle, clear above it, or almost clear.
  start: [0, 0], over: [0.5, 0], above: [0.5, 0, 0, -11.5], touch: [0.5, 0, 0, -9],
  // Above the line around a row. It lies alike by both lamps, so the evening's button counts, the lower one.
  higher: [0.5, -0.17, 0, -10.7, "evening"],
  // In the middle, at the end of a row, past that end, a little lower there and clear of a frame's corner, or on a ring's line.
  inside: [0.5, 0.5], row: [1, 0.5], past: [1, 0.5, 11.5, 0], aside: [0.96, 0.75, 0, 2.5], ring: [0.85, 0.15],
};
// The same where the app looks alike in every language.
const ALIKE = {
  // At a key's corner without its light, clear above a corner, or at the end of what a menu says.
  key: [0, 0], corner: [0, 0, 0, -11.5], entry: [1, 0.5],
  // Above a row's switch, above the keys on the empty part of the keyboard's bar, or at a card's foot, under its words.
  switch: [0.81, 0, 0, -11.5], head: [0.25, 0, 0, -11.5], foot: [0.5, 1, 0, -11.5],
  // At the left or right part of a key, where no sign of the keyboard stands above it.
  early: [0.25, 0], late: [0.7, 0],
  // Outside a block of keys or before a button. A block of letters begins close to its picture's edge, so there it moves less.
  left: [0, 0.5, -8.4, 0], right: [1, 0.5, 11.5, 0], before: [0, 0.5, -11.5, 0],
  // Clear below a button, or just clear of it where the picture ends soon.
  below: [0.5, 1, 0, 11.5], under: [0.5, 1, 0, 11],
};

// The box a mark names, for the evening's picture where that differs.
function markBox({ dataset: { at } }, evening) {
  const all = (at ?? "").split(" ").filter((part) => part !== "").map(Number);
  return evening && all.length > 4 ? all.slice(4) : all.slice(0, 4);
}

const putAt = ({ style }, box) => Object.assign(style, Object.fromEntries(Object.entries(box).map(([side, share]) => [side, `${share}%`])));

// Makes `page` ready to be seen by the lamp at hand: its pictures, the marks on them, and its chapter's colour.
function dress(page, look, evening) {
  shotsIn(page);
  markLesson(page, evening);
  const { page: name } = page.dataset;
  const [first] = BOOK.chapters.find((names) => names.includes(name)) ?? [name];
  if (!(first in BOOK.sections)) return;
  const [tone, ink] = keyTone(BOOK.sections[first], look, evening);
  page.style.setProperty("--chapter", tone);
  page.style.setProperty("--chapter-ink", ink);
}

// Sets the numbers and names on `page`. Numbers are seen only: those who listen hear the list's own.
function markLesson(page, evening) {
  for (const old of page.querySelectorAll(".step, .line")) old.remove();
  const seen = (name, type) => {
    const one = make(name, type);
    one.setAttribute("aria-hidden", "true");
    return one;
  };
  for (const list of page.querySelectorAll(".steps ol")) {
    [...list.children].forEach((line, n) => {
      const number = seen("step", "b");
      number.textContent = list.start + n;
      line.prepend(number);
    });
  }
  const rtl = page.closest("article").dir === "rtl";
  for (const spot of page.querySelectorAll(".spot")) {
    const put = spot.dataset.put ?? "start";
    const [across, down, right = 0, lower = 0, look] = ALIKE[put] ?? PUT[put];
    const [x, y, w, h] = markBox(spot, evening || look === "evening");
    if (h === undefined) continue;
    const turned = rtl && !(put in ALIKE);
    spot.textContent = spot.dataset.step;
    spot.setAttribute("aria-hidden", "true");
    putAt(spot, { left: x + w * (turned ? 1 - across : across), top: y + h * down });
    spot.style.transform = right || lower ? `translate(calc(${turned ? -right : right} * var(--u)), calc(${lower} * var(--u)))` : "";
  }
  for (const picture of page.querySelectorAll(".tagged")) nameThings(picture, evening, seen);
}

// Names the things on a picture above it, each with a line down to it. Of two that stand close, the first name lies in
// the box of the last one, so that it makes room where that one needs it.
function nameThings(picture, evening, seen) {
  const tags = [...picture.querySelectorAll(".tag")].map((tag) => ({ tag, box: markBox(tag, evening) })).filter(({ box }) => box.length === 4);
  tags.sort((a, b) => a.box[0] - b.box[0]).forEach(({ tag, box: [x, y, w] }, n) => {
    const left = x + w * (ALIKE[tag.dataset.put] ?? PUT.over)[0];
    const next = tags[n + 1]?.tag;
    if (next && tag.parentElement !== next) next.prepend(tag);
    tag.style.setProperty("--room", (1 - left / 100) * columnWide());
    const line = seen("line", "i");
    putAt(line, { left, height: y });
    picture.append(line);
  });
}
