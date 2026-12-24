// What moves over the desk: a turning leaf, or the front cover with the book under it. Each is one picture a frame.

const STAGE = {
  // The room around the pages in the leaf's picture, and beside and under the book in the cover's. Shadows fall to the
  // right, and further from a cover that comes down there.
  leaf: { side: 4, foot: 12 },
  cover: { side: 34, right: LOOK.around.right, over: 62, foot: 60 },
  // From when to when, in shares of the half turn, the book's back goes under the cover, and the cover comes down.
  back: [0.5, 0.75],
  down: [0.82, 1],
  // The ribbon fades within this share of a turn at its start, and comes back within the same at its end.
  ribbon: 0.2,
  // The part of a turn that shows a leaf over a page that lies alone.
  alone: { next: [0, 0.68], back: [0.3, 1] },
  // How many strips are drawn before the first turn, and how high each is, in points.
  warm: { times: 12, high: 40 },
};

class Stage {
  constructor(scene) {
    this.scene = scene;
    this.canvas = seenOnly(canvasOf(0, 0), "stage");
    this.pen = this.canvas.getContext("2d");
    this.canvas.hidden = true;
    this.box = null;
  }

  clear() {
    this.canvas.hidden = true;
  }

  // Makes the canvas ready for the picture `name` with that place, in units of the room, and `s` points a unit.
  set(name, { from, to, low }, s) {
    this.canvas.hidden = false;
    if (this.box?.name === name && this.box.s === s) return this.box;
    const { u } = this.scene.room;
    const left = Math.floor(from * s);
    const [w, h] = [Math.ceil(to * s) - left, Math.ceil(low * s)];
    Object.assign(this.canvas, { width: w, height: h });
    const { style } = this.canvas;
    [style.left, style.width, style.height] = [left, w, h].map((v) => `${(v / s) * u}px`);
    this.box = { name, left, s, image: new ImageData(w, h) };
    return this.box;
  }

  // The leaf `sheet` at the moment `t` of its turn, forward or back. A leaf that turns back is a leaf that turns forward
  // in a mirror: it is pulled over by the corner of the side it leaves.
  leaf(view) {
    const { sheet, forward } = view;
    const { scene } = this;
    const { shelf, layout, room, rtl } = scene;
    const { wide, high } = LOOK.page;
    const { side, foot } = STAGE.leaf;
    const by = shelf.sharp(view);
    const s = shelf.fine * by;
    const box = this.set("leaf", {
      from: Math.max(0, layout.fold - wide - side), to: Math.min(room.wide, layout.fold + wide + side), low: Math.min(room.high, layout.top + high + foot),
    }, s);
    const sides = shelf.leaf(sheet, by).map(whole);
    // Beside a page that lies alone one sees no other side, so a turn is only as long as the leaf is in the window.
    const [first, last] = room.single ? STAGE.alone[forward ? "next" : "back"] : [0, 1];
    drawLeaf(box.image, forward ? sides : sides.reverse(), mix(first, last, view.t), {
      s, way: forward === rtl ? -1 : 1, lamp: scene.lamp, middle: layout.fold * s - box.left, top: layout.top * s,
      holes: sheet > 0,
    });
    this.pen.putImageData(box.image, 0, 0);
    this.ribbon(view, box);
  }

  // Draws a few strips of a leaf that nobody sees, so that the browser has made its quick code before a reader turns one.
  *warm(sheet) {
    const { shelf, room } = this.scene;
    const s = shelf.fine;
    const pages = shelf.leaf(sheet, 1).map(whole);
    const image = new ImageData(Math.ceil(Math.min(room.wide, LOOK.page.wide * 2) * s), STAGE.warm.high);
    for (let n = 1; n <= STAGE.warm.times; n += 1) {
      drawLeaf(image, pages, n / (STAGE.warm.times + 1), { s, way: 1, lamp: this.scene.lamp, middle: image.width / 2, top: (-LOOK.page.high * s) / 2, holes: true });
      yield;
    }
  }

  // The ribbon leaves the place the reader leaves, and lies at the new one again.
  ribbon({ sheet, forward, t, from, to }, { left, s }) {
    const { shelf, layout } = this.scene;
    const first = forward ? sheet === from : sheet + 1 === from;
    const last = forward ? sheet + 1 === to : sheet === to;
    const there = Math.max(first ? 1 - t / STAGE.ribbon : 0, last ? 1 - (1 - t) / STAGE.ribbon : 0);
    if (there <= 0) return;
    const bed = shelf.bedNow(t < 0.5 ? from : to);
    const { picture, x } = bed.ribbon;
    const by = s / bed.s;
    this.pen.globalAlpha = there;
    this.pen.drawImage(picture, Math.round((layout.fold + x) * s) - left, Math.round(layout.top * s), picture.width * by, picture.height * by);
    this.pen.globalAlpha = 1;
  }

  // The cover at the moment `t` of its opening at place `n`: the book moves aside under it, so that the open book lies
  // in the middle.
  cover(n, t) {
    const { scene } = this;
    const { shelf, layout, room, rtl } = scene;
    const way = rtl ? -1 : 1;
    const { half } = bedSize();
    const board = whole(coverNow(shelf, n));
    const { s } = board;
    const [wide] = closedSize();
    const { side, right, over, foot } = STAGE.cover;
    const low = Math.min(room.high, layout.closed.y + closedSize()[1] + foot);
    const box = this.set("cover", { from: Math.max(0, layout.fold - half - side), to: Math.min(room.wide, layout.fold + half + right + (rtl ? over : 0)), low }, s);
    const on = boardTurn(t) / Math.PI;
    // The closed cover is a little narrower than half of the open book.
    const fold = mix(rtl ? layout.closed.x + half : layout.closed.x + wide - half, layout.fold, on);
    const hinge = fold + way * (board.wide[1] - board.wide[0]) * (1 - on);
    const rise = (LOOK.lean * board.thick * (1 + Math.cos(boardTurn(t)))) / 2;
    drawBoard(box.image, board.pages, t, {
      s, way, lamp: scene.lamp, middle: hinge * s - box.left, top: (layout.top - rise) * s, wide: mix(...board.wide, on), thick: board.thick, tail: board.tail,
    });
    const { pen } = this;
    pen.putImageData(box.image, 0, 0);
    pen.globalCompositeOperation = "destination-over";
    this.spine(hinge, way, 1 - step(...STAGE.back, on), box);
    const base = whole(baseOf(shelf, n));
    this.under(base.picture, base.s, fold + base.x, layout.top + base.y, box);
    this.shades(n, fold, on, box);
    pen.globalCompositeOperation = "source-over";
  }

  // Lays a picture with `s` points a unit at x, y, on whole points: between them each point costs four times as much.
  under(picture, s, x, y, box) {
    const by = box.s / s;
    this.pen.drawImage(picture, Math.round(x * box.s - box.left), Math.round(y * box.s), picture.width * by, picture.height * by);
  }

  // The closed book's back, which goes under the cover once that is over: so much of it is `there`.
  spine(hinge, way, there, box) {
    if (there === 0) return;
    const { shelf, layout, room } = this.scene;
    const { book, rise, start } = whole(shelf.closed());
    const { pen } = this;
    pen.save();
    pen.beginPath();
    const at = hinge * box.s - box.left;
    pen.rect(way > 0 ? 0 : at, 0, way > 0 ? at : this.canvas.width - at, this.canvas.height);
    pen.clip();
    pen.globalAlpha = there;
    const x = hinge - start - (way > 0 ? hingeAt() : closedSize()[0] - hingeAt());
    const y = layout.closed.y - LOOK.around.top;
    this.under(book, room.s, x, y - rise, box);
    pen.restore();
  }

  // The shadows on the desk: the closed book's turns into the open one's, `on` of the way. They are soft, so they are put
  // together small and laid down in one go, where the book does not hide them.
  shades(n, fold, on, { left, s }) {
    const { canvas, pen } = this;
    const { layout, rtl, shelf } = this.scene;
    const { by } = whole(shelf.closed()).shade;
    const small = this.shadesSmall(n, fold, on, canvasOf(Math.ceil(canvas.width / by), Math.ceil(canvas.height / by)), left / by, s / by);
    const { page, notch } = LOOK;
    const wide = page.wide - notch.deep - notch.slope;
    const [from, to] = this.shadeSpan(fold, on).map((x) => clamp(Math.round(x * s - left), 0, canvas.width));
    pen.save();
    pen.beginPath();
    pen.rect(from, 0, to - from, canvas.height);
    pen.rect(...[(rtl ? fold - wide : fold) * s - left, layout.top * s, wide * s, page.high * s].map(Math.round));
    pen.clip("evenodd");
    pen.drawImage(small, 0, 0, small.width * by, small.height * by);
    pen.restore();
  }

  // From where to where those shadows reach. Until the cover comes down, its side has none but the closed book's.
  shadeSpan(fold, on) {
    const { shelf, room, rtl } = this.scene;
    const { shade } = whole(shelf.closed());
    const from = this.shadeAt(fold);
    if (on > STAGE.down[0]) return [0, room.wide];
    return rtl ? [0, from + (shade.picture.width * shade.by) / room.s] : [from, room.wide];
  }

  // Where the closed book's shadow begins when the fold lies at `fold`.
  shadeAt(fold) {
    const { half } = bedSize();
    return (this.scene.rtl ? fold - half : fold + half - closedSize()[0]) - whole(this.scene.shelf.closed()).start;
  }

  // The same shadows in the picture `small`, which begins at the column `left` and has `s` points a unit.
  shadesSmall(n, fold, on, small, left, s) {
    const { shelf, layout, room, rtl } = this.scene;
    const { shade } = whole(shelf.closed());
    const bed = shelf.bedNow(n);
    const pen = small.getContext("2d");
    const lay = ({ picture, by }, fine, x, y) => {
      pen.drawImage(picture, x * s - left, y * s, (picture.width * by * s) / fine, (picture.height * by * s) / fine);
    };
    pen.globalAlpha = 1 - on;
    lay(shade, room.s, this.shadeAt(fold), layout.closed.y - LOOK.around.top);
    // The start side's own comes last, as the cover comes down on the desk.
    const at = fold * s - left;
    for (const [part, there] of [["end", on], ["start", step(...STAGE.down, on)]]) {
      if (there === 0) continue;
      pen.save();
      pen.globalAlpha = there;
      pen.beginPath();
      if ((part === "end") === rtl) pen.rect(0, 0, at, small.height);
      else pen.rect(at, 0, small.width - at, small.height);
      pen.clip();
      lay(bed.shade, bed.s, fold - bed.fold, layout.top - bed.head);
      pen.restore();
    }
    return small;
  }
}
