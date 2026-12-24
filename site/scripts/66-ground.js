// The desk with all that lies still on it, as one picture over the whole window. Over it lie only the live words, and
// what moves.

class Ground {
  constructor(scene) {
    this.scene = scene;
    const { room } = scene;
    this.canvas = seenOnly(canvasOf(Math.round(room.wide * room.s), Math.round(room.high * room.s)), "ground");
    this.pen = this.canvas.getContext("2d", { alpha: false });
    // What lies on it now, so that nothing is drawn twice.
    this.shown = "";
  }

  // The desk in the lamp's light, made once.
  desk() {
    const { room, evening } = this.scene;
    const { width, height } = this.canvas;
    return whole(kept(`desk ${width} ${height} ${evening}`, function* () {
      const bare = yield* kept(`wood ${width} ${height}`, () => wood(room.wide, room.high, room.s));
      const canvas = canvasOf(width, height);
      layDesk(canvas.getContext("2d", { alpha: false }), bare, room.s, { ...room, evening });
      return canvas;
    }));
  }

  // Lays down `name` by `draw`, on the bare desk, unless it lies there already.
  lay(name, draw) {
    if (this.shown === name) return;
    this.shown = name;
    this.pen.drawImage(this.desk(), 0, 0);
    draw();
  }

  // Draws a picture that has `s` points a unit with its corner at x, y of the room.
  put(picture, s, x, y) {
    const by = this.scene.room.s / s;
    const { s: fine } = this.scene.room;
    this.pen.imageSmoothingQuality = "medium";
    this.pen.drawImage(picture, Math.round(x * fine), Math.round(y * fine), picture.width * by, picture.height * by);
  }

  // The bare desk, while the cover moves over it.
  bare() {
    this.lay("bare", () => {});
  }

  closed() {
    this.lay("closed", () => {
      const { shelf, layout, room } = this.scene;
      const { around } = LOOK;
      const { book, shade, rise, start } = whole(shelf.closed());
      const [x, y] = [layout.closed.x - start, layout.closed.y - around.top];
      this.put(shade.picture, room.s / shade.by, x, y);
      this.put(book, room.s, x, y - rise);
    });
  }

  // The open book: the side on the window's left as it is at place `left`, the other as at place `right`. The ribbon
  // lies on it only while no leaf turns.
  open(left, right, ribbon) {
    const { shelf, layout } = this.scene;
    const beds = [left, right].map((n) => shelf.bedNow(n));
    // A picture may stand in for the one of its place that is not ready, so it is named by its own name.
    const name = `open ${ribbon} ${beds.map((bed) => bed.name).join(" and ")}`;
    this.lay(name, () => {
      if (left === right) this.half(beds[0], null);
      else beds.forEach((bed, n) => this.half(bed, n));
      if (ribbon) this.put(beds[1].ribbon.picture, beds[1].s, layout.fold + beds[1].ribbon.x, layout.top);
    });
  }

  // Draws the open book `bed`, all of it or only its left or right half.
  half(bed, side) {
    const { layout, room } = this.scene;
    const fold = Math.round(layout.fold * room.s);
    const { width, height } = this.canvas;
    this.pen.save();
    if (side !== null) {
      this.pen.beginPath();
      this.pen.rect(side === 0 ? 0 : fold, 0, side === 0 ? fold : width - fold, height);
      this.pen.clip();
    }
    this.put(bed.book, bed.s, layout.fold - bed.fold, layout.top - bed.head);
    this.pen.restore();
  }
}
