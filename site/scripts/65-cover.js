// The pictures for the opening cover at a place: its cloth, its edge and its inside with the pages that go over with it,
// and the rest of the book, which stays.

const JACKET = {
  // How bright the edge of the cover and of the pages on it is beside a page that lies flat, and its cloth beside that.
  edge: 0.8,
  cloth: 0.9,
  // The rest of the book shows this much of what is over its board's head.
  above: 3,
};

// The edge of the cover with the pages on it: the board's cloth, then their sheets, `thick` units together.
function edgePicture(look, thick, high, fine, lamp, evening) {
  const [w, h] = [Math.max(4, Math.round(thick * fine)), Math.round(high * fine) * PAGE.tall];
  const image = new ImageData(w, h);
  const out = new Int32Array(image.data.buffer);
  const tint = flatLight(lamp).map((v) => v * JACKET.edge);
  const cloth = clothSide(dyeOf(look), JACKET.cloth, tint);
  const white = paperOf(look, evening);
  for (let j = 0, i = 0; j < h; j += 1) {
    for (let n = 0; n < w; n += 1, i += 1) {
      const from = (n + 0.5) / fine;
      const by = sheets(from / thick, (j / h) * high, thick);
      out[i] = from < LOOK.board ? cloth : inked(white[0] * by * tint[0], white[1] * by * tint[1], white[2] * by * tint[2]);
    }
  }
  const canvas = canvasOf(w, h);
  canvas.getContext("2d", { willReadFrequently: true }).putImageData(image, 0, 0);
  return canvas;
}

// A piece of `picture`, which has `s` points a unit, as a picture for a sheet: `wide`×`high` units from x, y.
function pieceOf(picture, s, fine, [x, y, wide, high], after = () => {}) {
  const canvas = canvasOf(Math.round(wide * fine), Math.round(high * fine) * PAGE.tall);
  const pen = canvas.getContext("2d", { willReadFrequently: true });
  pen.scale(canvas.width / wide, canvas.height / high);
  pen.drawImage(picture, x * s, y * s, wide * s, high * s, 0, 0, wide, high);
  after(pen);
  return canvas;
}

// The cover for an opening at place `n`, with `by` of the points: its three pictures, its widths while closed and while
// open, its thickness with the pages on it, and how far its own front side reaches under its foot.
const coverName = (shelf, n, by, bed) => `board ${n} ${shelf.fine * by} ${shelf.words(n, "start")} ${bed.name}`;
function* coverOf(shelf, n, by = 1) {
  const bed = yield* shelf.bedNear(n, 1);
  yield* shelf.scene.pages.pictures(n, "start");
  return yield* kept(coverName(shelf, n, by, bed), () => coverWork(shelf, n, by, bed));
}

function* coverWork(shelf, n, by, bed) {
  const { room, rtl, look, evening, pages, places } = shelf.scene;
  const fine = shelf.fine * by;
  const { half, high } = bedSize();
  const lamp = evening ? LOOK.evening : LOOK.day;
  const closed = yield* shelf.closed();
  const thick = LOOK.board + sides(shelf.share(n)).start.thick;
  const tail = thick * LOOK.lean;
  const [wide] = closedSize();
  const hinge = hingeAt();
  const outer = pieceOf(closed.book, room.s, fine, [closed.start + (rtl ? 0 : hinge), LOOK.around.top, wide - hinge, high + tail]);
  yield;
  const left = pages.left("start");
  const words = places[n].start.names.length > 0 && !room.single;
  if (words) yield* shelf.keys(n, "start");
  // A page that lies alone shows no more than the rim of what is beside it, so its own side serves for that.
  const at = left !== room.single ? bed.fold - half : bed.fold;
  const inside = pieceOf(bed.book, bed.s, fine, [at, bed.head - LOOK.square, half, high + tail], (pen) => {
    if (!words) return;
    pen.translate(left ? half - LOOK.page.wide : 0, LOOK.square);
    layWords(pen, pages.wordsAt(n, "start"));
  });
  yield;
  const edge = edgePicture(look, thick, high, fine, lamp, evening);
  const made = { outer: yield* leafPage(outer), edge: yield* leafPage(edge), inside: yield* leafPage(inside) };
  return { pages: made, s: fine, wide: [wide - hinge, half], thick, tail };
}

// The best cover there is at once: the true one, else a rough one, so that a click never waits.
function* coverNow(shelf, n) {
  return again(coverName(shelf, n, 1, yield* shelf.bedNear(n, 1))) ?? (yield* coverOf(shelf, n, SHELF.rough.cover));
}

// The rest of the book at place `n`: its end side with its words and its ribbon, as one picture with as many points as the
// cover has, so that no frame scales it. Its corner is given in units from the fold and the page's head.
function* baseOf(shelf, n) {
  const bed = yield* shelf.bedNear(n, 1);
  yield* shelf.scene.pages.pictures(n, "end");
  return yield* kept(`base ${n} ${shelf.fine} ${shelf.words(n, "end")} ${bed.name}`, () => baseWork(shelf, n, bed));
}

function* baseWork(shelf, n, bed) {
  const { rtl, pages, places } = shelf.scene;
  const s = shelf.fine;
  const { half } = bedSize();
  // Its shadow stays away, as it changes on the way.
  const above = LOOK.square + JACKET.above;
  const [wide, high] = [half, above + LOOK.page.high + LOOK.square + liftOf(sides(shelf.share(n)).end)];
  const picture = canvasOf(Math.round(wide * s), Math.round(high * s));
  const pen = picture.getContext("2d");
  pen.scale(s, s);
  const x = rtl ? bed.fold - half : bed.fold;
  pen.drawImage(bed.book, x * bed.s, (bed.head - above) * bed.s, wide * bed.s, high * bed.s, 0, 0, wide, high);
  yield;
  const fold = rtl ? wide : 0;
  pen.drawImage(bed.ribbon.picture, fold + bed.ribbon.x, above, bed.ribbon.picture.width / bed.s, bed.ribbon.picture.height / bed.s);
  if (places[n].end.names.length > 0) {
    yield* shelf.keys(n, "end");
    pen.translate(fold - (rtl ? LOOK.page.wide : 0), above);
    layWords(pen, pages.wordsAt(n, "end"));
  }
  return { picture, s, x: -fold, y: -above };
}
