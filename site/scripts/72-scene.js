// All that is seen, for one window, one language and one lamp: it draws what the book's machine says.

class Scene {
  constructor(look, { lang, evening, sound, pace, note }) {
    this.look = look;
    this.pace = pace;
    this.lang = lang;
    this.evening = evening;
    this.sound = sound;
    this.article = document.getElementById(lang);
    this.rtl = this.article.dir === "rtl";
    this.lamp = evening ? LOOK.evening : LOOK.day;
    this.room = roomFor(innerWidth, innerHeight, devicePixelRatio);
    this.words = this.coverWords();
    this.keys = new Keys(this);
    const rows = this.keys.rows();
    const [systems, tools] = [padPlaces(rows.systems), padPlaces(rows.tools)];
    this.keys.sizes = { systems, tools };
    const layout = layoutOf(this.room, systems, tools);
    this.layout = this.rtl ? mirrorLayout(layout, this.room, systems, tools) : layout;
    this.style();
    this.pages = new Pages(this);
    this.shelf = new Shelf(this);
    this.ground = new Ground(this);
    this.stage = new Stage(this);
    this.areas = new Areas(this);
    this.cards = new Cards(this);
    document.body.append(this.ground.canvas, this.stage.canvas);
    this.keys.draw(rows);
    this.note = new Note(this, note);
  }

  // The pieces of the pages that take several places. In a small window each page is cut for it, which takes the longer
  // the more there are; so it is done once somebody asks, and before that while nothing happens.
  get parts() {
    this.cut ??= whole(partsOf(this.article, this));
    return this.cut;
  }

  // The places the book can lie open at.
  get places() {
    this.found ??= placesOf(this.room.single, countParts(this.parts));
    return this.found;
  }

  // What the cover says.
  coverWords() {
    const { article, rtl } = this;
    return {
      dir: article.dir,
      name: article.querySelector("h1").textContent,
      line: article.querySelector(".title .lead").textContent,
      scale: rtl ? LOOK.arabic : 1,
      font: rtl ? '"IBM Plex Sans Arabic"' : '"IBM Plex Sans"',
    };
  }

  // Gives the style its sizes and colours, each from its one place.
  style() {
    const { look, evening, room, layout, article } = this;
    const theme = evening ? look.et66.dark : look.native.light;
    const reach = capRise() / CAP.unit;
    const [columns, between] = LOOK.columns;
    const values = {
      columns, between,
      paper: litPaper(look, evening), u: `${room.u}px`, "page-w": LOOK.page.wide, "page-h": LOOK.page.high, in: LOOK.margins[0], out: LOOK.margins[1],
      fold: layout.fold, top: layout.top, key: LOOK.key, arabic: LOOK.arabic, ink: theme.legend, soft: theme.legend2, hair: `${theme.legend2}59`,
      "soft-edge": LOOK.fade, text: LOOK.text, small: BOOK.key.small, sign: CARD.sign, rows: Math.ceil(BOOK.rows / (room.shape === "low" ? 2 : 1)),
      "key-over": -BOOK.key.room / CAP.unit, "key-over-top": -BOOK.key.room / CAP.unit - reach,
    };
    for (const [name, value] of Object.entries(values)) document.documentElement.style.setProperty(`--${name}`, value);
    const { body } = document;
    document.title = article.dataset.title;
    document.documentElement.lang = article.lang;
    body.className = `book ${room.shape} ${evening ? "evening" : "day"}`;
    body.classList.toggle("tight", !room.single && room.u < LOOK.tight);
    takeUp(article);
  }

  // What must be there before the move `view` can be seen, as pieces of work; `now` when somebody waits for it.
  needs(view, now = true) {
    const { shelf, pages } = this;
    if (view.kind === "open" || view.kind === "closed") return [];
    if (view.kind === "turning") {
      pages.near([view.sheet, view.sheet + 1]);
      return shelf.leaf(view.sheet, now ? shelf.sharp(view) : shelf.aim(view));
    }
    const n = view.to ?? view.from;
    pages.near([n]);
    return [shelf.closed(), shelf.bedNear(n, 1), coverNow(shelf, n), baseOf(shelf, n)];
  }

  // Draws what `view` of the machine says, at once.
  show(view) {
    const { ground, stage, pages, keys, note } = this;
    this.shut = view.kind === "closed";
    if (view.kind === "closed" || view.kind === "open") note.show(view);
    else note.wait();
    if (view.kind === "opening" || view.kind === "closing") {
      const t = view.kind === "opening" ? view.t : 1 - view.t;
      stage.cover(view.kind === "opening" ? view.to : view.from, t);
      ground.bare();
      pages.show([]);
      this.aside(boardTurn(t) / Math.PI);
      return;
    }
    this.aside(view.kind === "closed" ? 0 : 1);
    if (view.kind === "turning") {
      ground.open(...this.sides(view.left, view.right), false);
      this.live(view.left, view.right);
      stage.leaf(view);
      return;
    }
    if (view.kind === "closed") {
      ground.closed();
      pages.show([]);
    } else {
      ground.open(view.at, view.at, true);
      this.live(view.at, view.at);
    }
    stage.clear();
  }

  // Moves what lies beside the book, `share` of the way from the closed one to beside the open one.
  aside(share) {
    this.keys.at(share);
    this.note.at(share);
  }

  // The places on the window's left and right when the start side is at `start` and the end side at `end`.
  sides(start, end) {
    return this.rtl ? [end, start] : [start, end];
  }

  // Lets the words of the start side at place `start` and of the end side at place `end` be read.
  live(start, end) {
    const { pages, shelf } = this;
    const list = [[start, "start"], [end, "end"]];
    for (const [n, side] of list) whole(shelf.keys(n, side));
    pages.show(list);
  }

  // The errands for a book that rests as `view` says: what the reader may want next. The `machine` knows where that is.
  *ahead(view, machine) {
    const { shelf, pages } = this;
    // Where the pages lie, before anybody asks.
    yield* partsOf(this.article, this);
    const { at } = machine;
    for (const n of [at, at + 1, at - 1]) {
      pages.near([n]);
      yield;
    }
    if (view.kind === "closed") {
      // The rough ones first, for a reader who clicks at once.
      for (const work of this.needs({ kind: "opening", to: at })) yield* work;
      yield* shelf.bed(at);
      yield* coverOf(shelf, at);
      yield* baseOf(shelf, at);
    } else yield* shelf.around(at);
    // For a reader who goes far, and for one who changes to another language: a click on the way drops what follows.
    yield* pages.shots();
    for (const lang of Book.langs) yield* partsOf(document.getElementById(lang), this);
    restStock();
    if (this.warm) return;
    this.warm = true;
    yield* this.stage.warm(Math.min(at, this.places.length - 2));
    // Warming up made pages of its own.
    restStock();
  }

  // Takes all that was drawn off the page.
  remove() {
    this.cards.away(false);
    this.pages.remove();
    for (const part of [this.ground.canvas, this.stage.canvas, this.keys, this.areas, this.note]) part.remove();
  }
}
