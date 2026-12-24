// The live pages: the plain page's own elements, laid on the book. What does not lie open is hidden for everyone, and
// nothing is done to a page before it is asked for, as the book has many.

class Pages {
  // `scene` says for whom: the article, the lamp, the room and the places.
  constructor(scene) {
    const { article, room, rtl } = scene;
    Object.assign(this, { scene, article, room, rtl });
    this.all = Object.fromEntries([...article.querySelectorAll("[data-page]")].map((page) => [page.dataset.page, page]));
    // The names of the pages that are not hidden.
    this.seen = Object.keys(this.all).filter((name) => !this.all[name].hidden);
    // The pieces of the pages made ready that take several places, and how each page is laid now.
    this.pieces = {};
    this.laid = new Map();
    this.words = new Map();
  }

  get places() {
    return this.scene.places;
  }

  // The page `name`, made ready for this window and this lamp when it is first asked for.
  page(name) {
    const page = this.all[name];
    if (this.laid.has(page)) return page;
    const { look, evening, parts } = this.scene;
    this.pieces[name] = [...(parts[name] ?? [])];
    dress(page, look, evening);
    this.number(page, name);
    this.lay(page, name === BOOK.pages[0] ? "start" : "end", null);
    if (page.matches(".opening")) this.settle(page);
    return page;
  }

  // The names of the pages at `places`.
  namesAt(places) {
    return places.flatMap((n) => ["start", "end"].flatMap((side) => this.places[n]?.[side].names ?? []));
  }

  // Makes the pages at `places` ready, as they may be seen next.
  near(places) {
    for (const name of this.namesAt(places)) this.page(name);
  }

  // Whether the pictures on a place's side are there: those for the lamp at hand, as the others are not seen.
  there(n, side) {
    const seen = `.shot > .${this.scene.evening ? "evening" : "day"}`;
    return this.places[n][side].names.every((name) => [...this.page(name).querySelectorAll(seen)].every((image) => image.complete));
  }

  // Waits for them, unless somebody waits for what is made with them.
  *pictures(n, side) {
    while (!this.there(n, side)) if (yield) return;
  }

  // Makes the pictures on all pages, for a reader who goes far.
  *shots() {
    for (const page of Object.values(this.all)) {
      shotsIn(page);
      yield;
    }
  }

  // Writes the page's numbers on it, and beside each way on it the number of the page it leads to. They are the book's
  // own, so the plain page has none, and a screen reader need not say them.
  number(page, name) {
    const add = (to, kind, type, text) => {
      const note = to.appendChild(make(kind, type));
      note.textContent = text;
      note.setAttribute("aria-hidden", "true");
      return note;
    };
    this.places.forEach((place, n) => ["start", "end"].forEach((side) => {
      const { names, part } = place[side];
      const at = numberAt(this.places, n, side);
      // The title page has none.
      if (names[names.length - 1] !== name || at < 2) return;
      const folio = add(page, "folio", "p", at);
      if (part !== null) this.pieces[name].push([folio, part]);
    }));
    for (const way of page.querySelectorAll(":is(.contents, .ways) a")) {
      add(way, "no", "span", numberOf(this.places, readAddress(way.getAttribute("href"), Book.langs).name));
    }
  }

  // Whether a side of the book is on the window's left.
  left(side) {
    return (side === "start") !== this.rtl;
  }

  // Lays `page` on the start or the end side; of one that takes several places only the `part`, or "both".
  lay(page, side, part) {
    const { page: name } = page.dataset;
    const spread = name === "contents" && !this.room.single;
    page.classList.toggle("spread", spread);
    page.classList.toggle("start", side === "start");
    page.classList.toggle("left", spread || this.left(side));
    const pieces = this.pieces[name] ?? [];
    const cut = part !== null && part !== "both";
    // The one that begins this part of the page needs no room above it.
    const first = pieces.find(([, at]) => at === (cut ? part : 0));
    for (const one of pieces) {
      const [piece, at] = one;
      piece.classList.toggle("off", cut && at !== part);
      piece.classList.toggle("first", one === first);
    }
    this.laid.set(page, [side, part]);
  }

  // Sets what depends on how many lines the heading of a section's page took: the words under it follow it.
  settle(page) {
    const head = page.querySelector("h2");
    const at = laidOut([page], () => (head.offsetTop + head.offsetHeight) / this.room.u + LOOK.lead);
    page.style.setProperty("--lead-at", at);
  }

  // Shows the sides `list` of places and hides all else: each is a place's number and "start" or "end".
  show(list) {
    const seen = new Map();
    for (const [n, side] of list) {
      const { names, part } = this.places[n][side];
      for (const name of names) seen.set(name, [side, seen.has(name) ? "both" : part]);
    }
    for (const name of this.seen) if (!seen.has(name)) this.all[name].hidden = true;
    for (const [name, at] of seen) {
      const page = this.page(name);
      this.lay(page, ...at);
      if (page.hidden) page.hidden = false;
    }
    this.seen = [...seen.keys()];
  }

  // Lets go of the pictures of keys on all pages but those of `places`; they are drawn again when their page comes near.
  free(places) {
    const near = this.namesAt(places);
    for (const page of this.laid.keys()) {
      if (near.includes(page.dataset.page)) continue;
      for (const canvas of page.querySelectorAll(".key canvas")) {
        Object.assign(canvas, { width: 0, height: 0 });
        delete canvas.dataset.drawn;
      }
    }
  }

  // Takes off the pages what holds for this window only, so that the next one measures and shows them as they came.
  remove() {
    this.free([]);
    for (const [piece] of Object.values(this.pieces).flat()) piece.classList.remove("off", "first");
    for (const page of this.laid.keys()) for (const number of page.querySelectorAll(".folio, .no")) number.remove();
  }

  // Gives the focus to the page `name`, so that its name is said and reading goes on there.
  focus(name) {
    const page = this.all[name];
    if (!page) return;
    page.tabIndex = -1;
    page.focus({ preventScroll: true });
  }

  // The words of a place's side with their places, in units from the page's corner.
  wordsAt(n, side) {
    const name = `${n} ${side}`;
    if (!this.words.has(name)) this.words.set(name, this.read(n, side));
    return this.words.get(name);
  }

  // Reads them from the live pages, which are laid out for it without being seen.
  read(n, side) {
    const { names, part } = this.places[n][side];
    const wide = LOOK.page.wide;
    return names.flatMap((name) => {
      const page = this.page(name);
      const was = this.laid.get(page);
      this.lay(page, side, part);
      const words = laidOut([page], () => wordsOf(page, this.room.u));
      this.lay(page, ...was);
      const off = page.dataset.page === "contents" && !this.room.single && !this.left(side) ? wide : 0;
      return words.map((one) => ({ ...one, x: one.x - off }));
    });
  }

  // The keys printed on a place's side: their canvases, their sections and their size.
  keysAt(n, side) {
    const { names, part } = this.places[n][side];
    return names.flatMap((name) => {
      const page = this.page(name);
      const from = name === "contents" ? page.querySelectorAll("ol")[part] : page;
      const wide = name in BOOK.sections ? LOOK.key : BOOK.key.small;
      return [...from.querySelectorAll(".key")].map((key) => {
        const canvas = key.querySelector("canvas") ?? key.appendChild(seenOnly(canvasOf(0, 0)));
        return { canvas, id: key.dataset.section, wide };
      });
    });
  }
}
