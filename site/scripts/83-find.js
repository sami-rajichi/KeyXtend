// Finds words in the text of the book, whatever their capitals, their accents and their Arabic marks.

// Letters that are often written one for the other.
const TWINS = { "ٱ": "ا", "ى": "ي", "ة": "ه", "œ": "oe", "æ": "ae", "’": "'", "‘": "'" };
// What nobody types: the marks over and under a letter, the Arabic stretch, and signs that only lead a line.
const UNTYPED = /[\p{M}\u0640\u00ad\u200b-\u200f\u2066-\u2069]/gu;
const TYPED = new Map();
// The marks around a word, which ask, end or quote. One right after a plus is a key, as in Shift+?, and stays.
const MARK = String.raw`[\p{Ps}\p{Pe}\p{Pi}\p{Pf}?!.,;:…؟،؛"']`;
const EDGES = new RegExp(String.raw`^${MARK}+|(\+${MARK})?${MARK}*$`, "gu");
// The code of the Arabic zero; the other digits follow it.
const ZERO = 0x660;

// What one types for `letter`: small, without its marks, any space as the usual one, and an Arabic digit as 0 to 9.
function typed(letter) {
  if (!TYPED.has(letter)) {
    const bare = letter.normalize("NFD").replace(UNTYPED, "").toLowerCase().replace(/\s/g, " ").replace(/[\u0660-\u0669]/g, (digit) => digit.charCodeAt(0) - ZERO);
    TYPED.set(letter, [...bare].map((one) => TWINS[one] ?? one).join(""));
  }
  return TYPED.get(letter);
}

// `text` as one types it, and for each letter of that where it comes `from`.
function asTyped(text) {
  let letters = "";
  const from = [];
  for (let at = 0; at < text.length; at += 1) {
    for (const letter of typed(text[at])) {
      letters += letter;
      from.push(at);
    }
  }
  return { letters, from };
}

// The words of `text` that one looks for, without the marks around them; marks alone count if there is nothing else.
function typedWords(text) {
  const all = asTyped(text).letters.split(" ").filter((word) => word !== "");
  const bare = all.map((word) => word.replace(EDGES, "$1")).filter((word) => word !== "");
  return bare.length > 0 ? bare : all;
}

// The cards of `article`: each chapter's head and its lessons, where the second page of a lesson belongs to the first.
// `list` says that a card only names the others of its chapter.
function cardsOf(article) {
  const pages = new Map([...article.querySelectorAll("[data-page]")].map((page) => [page.dataset.page, page]));
  const all = new Map();
  for (const names of BOOK.chapters) {
    for (const name of names) {
      const page = pages.get(name);
      const first = all.get(page.dataset.with);
      if (first) first.parts.push(page);
      else all.set(name, { name, chapter: names[0], parts: [page], title: page.querySelector("h2").textContent, list: page.querySelector(".ways") !== null });
    }
  }
  return [...all.values()];
}

// The texts on `page` that one reads there, each with its letters as one types them. Those for the book or for another system
// alone are not seen there.
function textsOf(page) {
  const walk = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
  const texts = [];
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    if (node.data.trim() !== "" && !node.parentElement.closest("[aria-hidden], button, [data-for=book], [data-own][hidden]")) texts.push({ node, ...asTyped(node.data) });
  }
  return texts;
}

class Finder {
  constructor(cards) {
    this.cards = cards.filter(({ list }) => !list).map((card) => {
      const texts = card.parts.flatMap(textsOf);
      return { card, texts, title: asTyped(card.title).letters, letters: texts.map(({ letters }) => letters).join(" ") };
    });
  }

  // The words of `text`, the cards that hold them all in whatever order, and the `best` one: the first with all of them in
  // its name, else the first.
  find(text) {
    const words = typedWords(text);
    const all = (letters) => words.every((word) => letters.includes(word));
    const found = words.length === 0 ? [] : this.cards.filter(({ letters }) => all(letters));
    return { words, found, best: (found.find(({ title }) => all(title)) ?? found[0])?.card };
  }

  // Marks the `words` in the cards that were `found`.
  mark({ words, found }) {
    paint("found", found.flatMap(({ texts }) => texts), words);
  }
}

// Marks `words` in `texts` as the style says for `name`, without a change to the page. A browser that cannot do it shows
// what was found all the same.
function paint(name, texts, words) {
  if (!globalThis.Highlight) return;
  const marks = new Highlight();
  for (const text of texts) for (const range of rangesOf(text, words)) marks.add(range);
  CSS.highlights.set(name, marks);
}

// Where each of `words` stands in one text; the marks of its last letter belong to it. The browser need not keep these
// places in step with the page, as it would with usual ranges, which costs it time at every change.
function* rangesOf({ node, letters, from }, words) {
  for (const word of words) {
    for (let at = letters.indexOf(word); at >= 0; at = letters.indexOf(word, at + word.length)) {
      yield new StaticRange({ startContainer: node, startOffset: from[at], endContainer: node, endOffset: from[at + word.length] ?? node.data.length });
    }
  }
}
