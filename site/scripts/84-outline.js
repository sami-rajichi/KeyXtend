// The outline of the reading page: the book's list of chapters, with the pages of a chapter under its name, and the
// place one reads at marked. While words are looked for it has only what was found.

// Whether there is a pointer that can rest on a thing; a finger only leaves the last thing it touched marked as such.
const RESTS = matchMedia("(hover: hover)");

class Outline {
  constructor(article, cards) {
    this.article = article;
    this.nav = article.querySelector(".contents");
    this.cards = cards;
    this.chapters = [...this.nav.querySelectorAll("li > a")].map((link) => ({ link, row: link.parentElement, name: readAddress(link.getAttribute("href"), Book.langs).name }));
    // The chapters whose pages are shown, the card one reads, and the cards that were found, while one looks for words.
    this.open = new Set();
    this.here = null;
    this.found = null;
    this.words = [];
  }

  // The chapter's cards that stand under its name.
  under(name) {
    return (this.found ?? this.cards).filter(({ chapter, name: own, list }) => chapter === name && own !== name && !list);
  }

  // Marks `card` as the one that is read. Its chapter opens, and the one before closes, unless one looks for words. The
  // list never moves under the reader's pointer.
  at(card) {
    if (card === this.here) return;
    const moved = card?.chapter !== this.here?.chapter;
    this.here = card;
    if (moved && !this.found) this.open = new Set(card ? [card.chapter] : []);
    this.draw();
    if (RESTS.matches && this.nav.matches(":hover")) return;
    if (moved && !this.found) this.reveal();
    this.keep();
  }

  // Shows only the cards `found` for `words`, or all for null. All chapters with one are open if there is room, else that
  // of the `best`.
  only(found, best, words = []) {
    Object.assign(this, { found, words });
    this.nav.scrollTop = 0;
    const names = new Set((found ?? [this.here]).filter((card) => card).map(({ chapter }) => chapter));
    this.open = names;
    this.draw();
    if (names.size > 1 && this.nav.scrollHeight > this.nav.clientHeight + 1) {
      this.open = new Set([best.chapter]);
      this.draw();
    }
    this.reveal();
    if (!found) this.keep();
  }

  // Opens the chapter `name` alone, or folds it if it is open; says whether it is open now.
  turn(name) {
    const opens = !this.open.has(name);
    if (opens) this.open = new Set([name]);
    else this.open.delete(name);
    this.draw();
    if (opens) this.reveal();
    return opens;
  }

  draw() {
    for (const { link, row, name } of this.chapters) {
      const pages = this.under(name);
      const open = this.open.has(name) && pages.length > 0;
      const count = this.found?.filter(({ chapter }) => chapter === name).length;
      row.hidden = count === 0;
      link.setAttribute("aria-expanded", open);
      this.mark(link, this.here?.chapter === name);
      this.count(link, count);
      this.list(row, open ? pages : []);
    }
    this.name();
  }

  // Marks the words one looks for in each name that holds them all.
  name() {
    const names = [...this.nav.querySelectorAll("li:not([hidden]) > a")].flatMap((link) => textsOf(link.querySelector("span") ?? link));
    const right = names.filter(({ letters }) => this.words.length > 0 && this.words.every((word) => letters.includes(word)));
    paint("named", right, this.words);
  }

  mark(link, here) {
    if (here) link.setAttribute("aria-current", "true");
    else link.removeAttribute("aria-current");
  }

  // Writes how many pages of a chapter were found beside its name. Those who listen hear it as the field tells it.
  count(link, count) {
    link.querySelector(".many")?.remove();
    link.removeAttribute("aria-description");
    if (!count) return;
    const many = link.appendChild(make("many", "span"));
    many.textContent = count;
    many.setAttribute("aria-hidden", "true");
    link.setAttribute("aria-description", `${this.article.querySelector(".find").dataset.count} ${count}`);
  }

  // Writes the names of `cards` under a chapter's row, each a way to its card.
  list(row, cards) {
    let list = row.querySelector(".pages");
    if (cards.length === 0) return list?.remove();
    list ??= row.appendChild(make("pages", "ol"));
    const names = cards.map(({ name }) => name).join(" ");
    if (list.dataset.names !== names) {
      list.dataset.names = names;
      list.replaceChildren(...cards.map((card) => this.way(card)));
    }
    cards.forEach((card, n) => this.mark(list.children[n].firstChild, card === this.here));
    return undefined;
  }

  way({ name, title }) {
    const line = make("", "li");
    const link = line.appendChild(make("", "a"));
    link.href = addressOf(this.article.lang, name);
    link.textContent = title;
    return line;
  }

  // Moves the outline alone so that the open chapter is seen with its pages, or with as many as there is room for.
  reveal() {
    const row = this.chapters.find(({ name }) => this.open.has(name))?.row;
    if (!row) return;
    const [box, seen] = [row, this.nav].map((one) => one.getBoundingClientRect());
    const over = box.bottom - seen.bottom;
    if (box.top < seen.top || over > 0) this.nav.scrollTop += box.top < seen.top ? box.top - seen.top : Math.min(over, box.top - seen.top);
  }

  // Moves the outline alone, no more than it takes, so that the mark of the place one reads at is seen.
  keep() {
    const mark = [...this.nav.querySelectorAll("[aria-current]")].pop();
    if (!mark?.getClientRects().length) return;
    const [box, seen] = [mark, this.nav].map((one) => one.getBoundingClientRect());
    this.nav.scrollTop += Math.min(0, box.top - seen.top) + Math.max(0, box.bottom - seen.bottom);
  }

  // The way to `card`, whose chapter opens for it.
  wayTo({ name, chapter }) {
    if (name !== chapter && !this.open.has(chapter)) this.turn(chapter);
    return this.ways().find((link) => link.getAttribute("href") === addressOf(this.article.lang, name));
  }

  // All ways one can take now, from the top.
  ways() {
    return [...this.nav.querySelectorAll("a")].filter((link) => link.getClientRects().length > 0);
  }

  // Leaves the list as it came: it is a page of the book too.
  remove() {
    for (const { link, row } of this.chapters) {
      row.hidden = false;
      link.querySelector(".many")?.remove();
      row.querySelector(".pages")?.remove();
      for (const name of ["aria-expanded", "aria-current", "aria-description"]) link.removeAttribute(name);
    }
  }
}
