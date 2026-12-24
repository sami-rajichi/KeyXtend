// The pictures of the book at each place, made once and kept while they are of use: the closed book, the open one, each
// page as a sheet that can bend, and the cover with what lies on its inside.

const SHELF = {
  // What is needed at once and is not there is made this much rougher: the open book, the cover, and the leaf an early
  // click turns; and so are the leaves in the middle of a far jump, which nobody can read.
  rough: { bed: 0.25, cover: 0.5, early: 0.7, leaf: 0.5 },
  // How far below its head, in units, a page's paper is whole at the fold too.
  seam: 2.5,
};

class Shelf {
  // `scene` says for whom: the colours, the room, the pages and their places, the lamp and the way the book opens.
  constructor(scene) {
    this.scene = scene;
    const { room, rtl, evening } = scene;
    this.mark = `${room.shape} ${room.s.toFixed(4)} ${rtl} ${evening}`;
    this.setPace(scene.pace);
  }

  // Sets the points a unit has in a sheet that moves: fewer the higher the `pace`. Says whether that is possible.
  setPace(pace) {
    if (pace >= LEAF.most.length) return false;
    this.pace = pace;
    this.fine = Math.min(this.scene.room.s, LEAF.most[pace]);
    return true;
  }

  // The leaf `sheet` as two pages: the one that looks up before it turns to the end side's back.
  leaf(sheet, by) {
    return [this.page(sheet, "end", by), this.page(sheet + 1, "start", by)];
  }

  // The share of the points a leaf should have on its way: in a far jump only the first and the last can be read.
  aim({ sheet, from, to }) {
    return [sheet, sheet + 1].some((n) => n === from || n === to) ? 1 : SHELF.rough.leaf;
  }

  // The share it has when it is needed now: less for one that is not even begun.
  sharp(view) {
    const { sheet } = view;
    if (this.aim(view) < 1) return this.aim(view);
    const begun = [[sheet, "end"], [sheet + 1, "start"]].every(([n, side]) => {
      const bed = this.bedHere(n, 1);
      const name = bed && this.pageName(bed, n, side, 1);
      return STOCK.has(name) || BEGUN.has(name);
    });
    return begun ? 1 : SHELF.rough.early;
  }

  // The room's light on what starts so far from the fold and the page's head.
  glow(left, top) {
    const { layout, evening } = this.scene;
    return glowAt(layout.fold - left, layout.top - top, evening);
  }

  // The closed book.
  closed() {
    const { look, words, room, layout, evening, lang } = this.scene;
    const { around } = LOOK;
    const glow = glowAt(layout.closed.x - around.left, layout.closed.y - around.top, evening);
    return kept(`closed ${lang} ${this.mark}`, () => closedBook(words, look, room.s, { evening, glow }));
  }

  // The share of the leaves that are turned at place `n`.
  share(n) {
    return n / (this.scene.places.length - 1);
  }

  bedName(n) {
    return `bed ${n} ${this.mark}`;
  }

  // The open book at place `n`, `rough` or in full.
  *bedWork(name, n, by) {
    const { look, room, rtl, evening, places } = this.scene;
    const s = room.s * by;
    const { half } = bedSize();
    const left = room.single && !rtl ? BED.beside : half;
    const prints = n > 0 ? null : { start: yield* endpaper(look, s, rtl), end: yield* endpaper(look, s, !rtl) };
    const cuts = cutsAt(places, n, look, evening);
    const glow = this.glow(left + LOOK.around.left, LOOK.around.top + LOOK.square);
    const made = yield* openBook(look, s, { turned: this.share(n), rtl, evening, single: room.single, cuts, prints, glow });
    return { ...made, name };
  }

  bed(n) {
    return kept(this.bedName(n), () => this.bedWork(this.bedName(n), n, 1));
  }

  // The picture of place `n` or of the nearest one at most `far` leaves away, if there is any; `name` names them.
  bedHere(n, far, name = (k) => this.bedName(k)) {
    for (let off = 0; off <= far; off += 1) {
      for (const k of [n - off, n + off]) {
        const bed = k > 0 === n > 0 ? again(name(k)) : undefined;
        if (bed) return bed;
      }
    }
    return undefined;
  }

  // The best picture of place `n` there is at once: its own, else that of a place at most `far` leaves away, which
  // differs only by those leaves and a notch, else a rough one.
  bedNow(n, far = 1) {
    return whole(this.bedNear(n, far));
  }

  *bedNear(n, far) {
    const rough = (k) => `rough ${this.bedName(k)}`;
    const bed = this.bedHere(n, far) ?? this.bedHere(n, far, rough);
    if (bed) return bed;
    const name = rough(n);
    return yield* kept(name, () => this.bedWork(name, n, SHELF.rough.bed));
  }

  // The keys printed on a side's page, drawn on their canvases.
  *keys(n, side) {
    const { look, pages, evening, room } = this.scene;
    for (const { canvas, id, wide } of pages.keysAt(n, side)) {
      const name = `${id} ${this.mark}`;
      if (canvas.dataset.drawn === name) continue;
      yield* printKey(canvas, id, look, wide, room.s, evening);
      canvas.dataset.drawn = name;
    }
  }

  // Draws a side's page, its paper from the picture `bed` and its words, on a pen that draws in units.
  *layPage(pen, bed, n, side) {
    const { pages } = this.scene;
    const { wide, high } = LOOK.page;
    const x = bed.fold - (pages.left(side) ? wide : 0);
    pen.drawImage(bed.book, x * bed.s, bed.head * bed.s, wide * bed.s, high * bed.s, 0, 0, wide, high);
    this.straighten(pen, bed, x, n, side);
    if (this.scene.places[n][side].names.length === 0) return;
    yield* this.keys(n, side);
    layWords(pen, pages.wordsAt(n, side));
  }

  // At the fold the paper lies lower, so there one sees over its head. A sheet that moves is straight: there it takes
  // the paper of the row below.
  straighten(pen, bed, x, n, side) {
    const { wide } = LOOK.page;
    const form = sides(this.share(n))[side];
    const [far, way] = [form.rise * 3, this.scene.pages.left(side) ? -1 : 1];
    const edge = way > 0 ? 0 : wide;
    const top = sheetForm(far, form);
    pen.save();
    pen.beginPath();
    pen.moveTo(edge, 0);
    for (let out = 0; out <= far; out += 1) pen.lineTo(edge + way * out, (top - sheetForm(out, form)) * LOOK.lean + SHELF.seam);
    pen.lineTo(edge + way * far, 0);
    pen.clip();
    const low = top * LOOK.lean + SHELF.seam;
    pen.drawImage(bed.book, x * bed.s, (bed.head + low) * bed.s, wide * bed.s, 1, 0, 0, wide, low);
    pen.restore();
  }

  // Which words a picture shows: the language's, and whether their own pictures are still missing.
  words(n, side) {
    const { lang, pages } = this.scene;
    return pages.there(n, side) ? lang : `${lang} bare`;
  }

  // The name of a side's page with `by` of the points; a draft has less, and is let go of when the book rests.
  pageName(bed, n, side, by) {
    return `${by < 1 ? "draft" : "page"} ${n} ${side} ${this.fine * by} ${this.words(n, side)} ${bed.name}`;
  }

  // A side's page as a sheet that can bend, with the notches cut out that go through it; `by` is its share of the points.
  *page(n, side, by = 1) {
    const bed = yield* this.bedNear(n, by < 1 ? this.scene.places.length : 1);
    yield* this.scene.pages.pictures(n, side);
    return yield* kept(this.pageName(bed, n, side, by), () => this.pageWork(bed, n, side, this.fine * by));
  }

  *pageWork(bed, n, side, fine) {
    const { places, pages, look, evening, room } = this.scene;
    const { wide, high } = LOOK.page;
    const canvas = canvasOf(Math.round(wide * fine), Math.round(high * fine) * PAGE.tall);
    const pen = canvas.getContext("2d", { willReadFrequently: true });
    pen.scale(canvas.width / wide, canvas.height / high);
    // The back of a page that lies alone is empty, as its front is all one sees.
    if (room.single && side === "start") yield* this.layBare(pen, bed);
    else yield* this.layPage(pen, bed, n, side);
    yield;
    const cuts = cutsAt(places, n, look, evening)[side].filter((cut) => side === "start" || cut.after > n + 1);
    const left = pages.left(side);
    if (n > 0) cutOut(pen, cuts, left ? 0 : wide, left ? -1 : 1);
    return yield* leafPage(canvas);
  }

  // The empty back of a single page: plain paper in the lamp's light.
  *layBare(pen, bed) {
    pen.fillStyle = litPaper(this.scene.look, this.scene.evening);
    pen.fillRect(0, 0, bed.book.width, bed.book.height);
  }

  // What the reader may want next from place `n`: the leaf to the next and the one to the last, each with its book.
  *around(n) {
    const last = this.scene.places.length - 1;
    yield* this.bed(n);
    for (const [from, to, front, back] of [[n, n + 1, "end", "start"], [n, n - 1, "start", "end"]]) {
      if (to < 0 || to > last) continue;
      yield* this.bed(to);
      yield* this.page(from, front);
      yield* this.page(to, back);
    }
    yield* coverOf(this, n);
    yield* baseOf(this, n);
    this.scene.pages.free([n - 1, n, n + 1]);
  }
}
