// The reading page: the whole book as one page that scrolls, with an outline, a field that finds words, and a way from
// each card to its page of the book.

// How far under the bar a card may begin and still be the one that is read, in pixels.
const UNDER = 24;
// How far from the window a card gets its pictures, as a share of the window's height.
const AHEAD = "150%";

class Reading {
  // `back` says whether there is a book to go back to.
  constructor(article, { look, evening, back }) {
    Object.assign(this, { look, evening, back });
    this.heard = [];
    const on = (target, kind, run) => {
      const safe = safely(run);
      target.addEventListener(kind, safe, { passive: kind === "scroll" });
      this.heard.push(() => target.removeEventListener(kind, safe));
    };
    on(window, "scroll", () => this.moved());
    on(document, "click", (event) => this.click(event));
    on(document, "input", ({ target }) => target.closest(".find") && this.ask(target.value));
    on(document, "keydown", (event) => this.key(event));
    on(window, "beforeprint", () => this.dress(this.article.querySelectorAll("[data-page]")));
    const come = (seen) => this.dress(seen.filter(({ isIntersecting }) => isIntersecting).map(({ target }) => target));
    this.near = new IntersectionObserver(safely(come), { rootMargin: `${AHEAD} 0px` });
    this.take(article);
  }

  // Shows the book in the language of `article`.
  take(article) {
    this.put();
    this.article = article;
    takeUp(article);
    this.dressed = new Set();
    for (const page of article.querySelectorAll("[data-page]")) this.near.observe(page);
    const { documentElement: root } = document;
    Object.assign(root, { lang: article.lang, dir: article.dir });
    document.title = article.dataset.title;
    this.find = article.querySelector(".find");
    [this.input, this.empty, this.told] = ["input", "button", "output"].map((part) => this.find.querySelector(part));
    this.find.hidden = false;
    greet(article);
    for (const key of article.querySelectorAll(".bar > button")) key.hidden = key.dataset.do === "book" && !this.back;
    this.cards = cardsOf(article);
    this.outline = new Outline(article, this.cards);
    this.finder = null;
    if (this.back) for (const card of this.cards) card.parts[card.parts.length - 1].append(this.way(card));
    this.follow();
  }

  // The way from a card to its page in the book. Those who listen hear the card's name with it.
  way({ name, parts }) {
    const way = make("here", "button");
    way.dataset.do = "here";
    way.setAttribute("aria-describedby", parts[0].getAttribute("aria-labelledby"));
    return Object.assign(way, { type: "button", value: name, textContent: this.find.dataset.here });
  }

  // Makes the pictures of `pages`, which have come near, and puts the numbers on them, by the lamp at hand. After a fault at
  // the start there may be nothing to dress a page with but its pictures.
  dress(pages) {
    for (const page of pages) {
      this.near.unobserve(page);
      this.dressed.add(page);
      if (this.look) dress(page, this.look, this.evening);
      else shotsIn(page);
    }
  }

  light(evening) {
    this.evening = evening;
    lampOn(evening);
    this.dress([...this.dressed]);
  }

  // Brings the page `name` before the reader's eyes, or the beginning.
  go(name) {
    const page = name ? this.article.querySelector(`[data-page="${name}"]`) : this.article;
    if (name) this.dress([page]);
    page.tabIndex = -1;
    page.scrollIntoView();
    page.focus({ preventScroll: true });
    this.follow();
  }

  // The address names another place. In the same language the browser is there already; another one shows the page that
  // was read, unless it is asked for one, and the address says so for the way back to the book.
  turnTo({ lang, name }) {
    if (lang === this.article.lang) return;
    const to = name ?? this.outline.here?.name;
    this.take(document.getElementById(lang));
    this.go(to);
    Book.address.set(addressOf(lang, to));
  }

  moved() {
    if (this.waits) return;
    this.waits = true;
    requestAnimationFrame(safely(() => {
      this.waits = false;
      if (this.article) this.follow();
    }));
  }

  // Finds the card that is read: the last one that begins at the bar or above it.
  follow() {
    const line = this.article.querySelector(".bar").getBoundingClientRect().height + UNDER;
    let [from, to] = [0, this.cards.length];
    while (from < to) {
      const middle = (from + to) >> 1;
      if (this.cards[middle].parts[0].getBoundingClientRect().top <= line) from = middle + 1;
      else to = middle;
    }
    this.outline.at(this.cards[from - 1] ?? null);
  }

  // Shows only what holds the words of `text`, and marks them.
  ask(text) {
    this.finder ??= new Finder(this.cards);
    const got = this.finder.find(text);
    const asked = got.words.length > 0;
    const { count, none } = this.find.dataset;
    if (this.input.value !== text) this.input.value = text;
    this.empty.hidden = text === "";
    this.article.classList.toggle("asked", asked);
    this.told.textContent = !asked ? "" : got.found.length > 0 ? `${count} ${got.found.length}` : none;
    this.finder.mark(got);
    this.best = got.best;
    this.outline.only(asked ? got.found.map(({ card }) => card) : null, got.best, got.words);
  }

  // Lays the outline over the text of a narrow window, or puts it away.
  list(on) {
    this.article.classList.toggle("listed", on);
    this.article.querySelector("[data-do=outline]").setAttribute("aria-expanded", on);
    if (!on) return;
    this.outline.reveal();
    this.outline.keep();
  }

  click(event) {
    const what = event.target.closest?.("a, button");
    if (!what || event.ctrlKey || event.metaKey || event.shiftKey) return;
    const deed = what.dataset.do;
    if (deed === "outline") this.list(!this.article.classList.contains("listed"));
    else if (deed === "empty") {
      this.ask("");
      this.input.focus();
    } else if (what.closest(".contents")) this.choose(what, event);
  }

  // A way of the outline: a chapter's name shows its pages too, or folds them if one is there.
  choose(link, event) {
    const { outline } = this;
    const { name } = outline.chapters.find((one) => one.link === link) ?? {};
    if (!name) return this.list(false);
    if (outline.found) return this.chooseFound(name);
    if (!outline.turn(name) && outline.here?.chapter === name) event.preventDefault();
    return undefined;
  }

  // While one looks for words the name of the chapter `name` never folds it. The list stays only to show the pages found
  // under a chapter that was not found itself.
  chooseFound(name) {
    const { outline } = this;
    const open = outline.open.has(name);
    if (!open) outline.turn(name);
    if (open || outline.found.some((card) => card.name === name)) this.list(false);
  }

  key(event) {
    const { key, target } = event;
    const inField = target === this.input;
    if (key === "Enter" && inField && this.best) return this.outline.wayTo(this.best).click();
    const step = { ArrowDown: 1, ArrowUp: -1 }[key];
    if (!step || !(inField || target.closest?.(".contents"))) return undefined;
    const all = [this.input, ...this.outline.ways()];
    event.preventDefault();
    all[clamp(all.indexOf(target) + step, 0, all.length - 1)].focus();
    return undefined;
  }

  // Puts away what lies open over the text, or the words one looked for; says whether there was any.
  away() {
    if (this.article.classList.contains("listed")) this.list(false);
    else if (this.input.value !== "") this.ask("");
    else return false;
    return true;
  }

  // Takes off the article what only this page needs.
  put() {
    if (!this.article) return;
    this.near.disconnect();
    this.near.takeRecords();
    if (this.finder) this.ask("");
    this.list(false);
    this.outline.remove();
    this.find.hidden = true;
    for (const key of this.article.querySelectorAll(".bar > button")) key.hidden = true;
    for (const way of this.article.querySelectorAll(".here")) way.remove();
    greet(this.article, null);
    this.article = null;
  }

  leave() {
    this.put();
    for (const end of this.heard) end();
  }
}
