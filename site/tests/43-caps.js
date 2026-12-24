// The keys of the small pad say what they are.

// The least size of a word on a key, in pixels of the window; the smallest phone has no room for more.
const LEGIBLE = innerWidth > 360 ? 12 : 11;
// The least of a cap's top that is left beside its word, in units.
const RIM = 4;

test("the lamp's, the sound's and the search's keys have a sign and a word, whole and legible", ownRooms("desk", SIZES), async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}` });
    const { keys, room } = Book.reader.scene;
    const pen = canvasOf(1, 1).getContext("2d");
    const named = keys.rows().tools.flat().filter(({ id }) => ["lamp", "sound", "plain"].includes(id));
    same(named.length, 3, "the keys");
    const { back, side, front } = CAP.inset;
    for (const { id, w, h, sign, word } of named) {
      const where = `${lang}, ${id}`;
      const element = document.querySelector(`#${lang} [data-key=${id}]`);
      same([word.text, sign !== undefined], [element.dataset.word, true], where);
      pen.font = `500 ${word.size}px ${word.font}`;
      const { width, actualBoundingBoxAscent: up, actualBoundingBoxDescent: down } = pen.measureText(word.text);
      const top = w - 2 * side * CAP.unit;
      holds(width <= top - RIM, `${where}: the word is ${width.toFixed(1)} on a top of ${top.toFixed(1)}`);
      holds(word.size * room.u >= LEGIBLE - 0.01, `${where}: the letters are ${(word.size * room.u).toFixed(1)} px`);
      const { sign: over, word: foot } = capRows({ w, h, sign, word });
      holds(over >= back * CAP.unit && over + sign.size <= foot - up, `${where}: the sign from ${over.toFixed(1)} and the word at ${foot.toFixed(1)} touch`);
      holds(foot + down <= h - front * CAP.unit + 1, `${where}: the word hangs over the front, ${(foot + down).toFixed(1)} of ${h}`);
    }
  }
});

test("each key's name holds the word one sees on it", ["wide-desk"], () => {
  same(document.querySelectorAll("[data-word]").length, 3 * Book.langs.length, "the count of keys with a word");
  for (const key of document.querySelectorAll("[data-word]")) {
    const { lang } = key.closest("article");
    // An Arabic name may have the word with or without its article.
    const small = (text) => text.toLocaleLowerCase(lang).replace(/^ال/, "");
    holds(small(key.textContent).includes(small(key.dataset.word)), `${lang}: “${key.textContent}” does not say “${key.dataset.word}”`);
  }
});

test("the search's sign is a sheet with a magnifier over it", ["wide-desk"], async () => {
  const look = await given();
  const solid = (id) => {
    const canvas = signOf(look, id, 48, "#000");
    return canvas.getContext("2d").getImageData(0, 0, 48, 48).data.filter((_, i) => i % 4 === 3).map((a) => (a > 127 ? 1 : 0));
  };
  const [both, sheet] = ["plain", "sheet"].map(solid);
  const count = (from, to) => both.reduce((sum, on, i) => sum + (on !== sheet[i] && i % 48 >= from && i % 48 < to ? 1 : 0), 0);
  holds(count(20, 48) > 60, "there is no magnifier");
  same(count(0, 16), 0, "what else differs from the sheet");
});
