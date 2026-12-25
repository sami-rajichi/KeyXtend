// What the drawing promises of every picture.

test("what is solid lets nothing through, at whatever height it lies", ["wide"], () => {
  const [w, h] = [6, 40];
  for (const z of [0, 0.3, 1, 2.77, 9.5]) {
    const relief = { w, h, s: 1, z: new Float32Array(w * h).fill(z), a: new Uint8Array(w * h).fill(255) };
    const picture = whole(draw(relief, new Int32Array(w * h).fill(inked(0.5, 0.5, 0.5)), { rise: 1 }));
    const points = new Int32Array(picture.getContext("2d").getImageData(0, 0, w, picture.height).data.buffer);
    const inside = points.slice(w * 6, w * (h - 6));
    same([z, ...new Set(inside.map((point) => point >>> 24))], [z, 255]);
  }
});

test("while the cover moves, no shadow on the desk is cut off", ["wide", "phone"], async () => {
  for (const lang of ["en", "ar"]) {
    await opened({ lang });
    const { stage, room, layout } = Book.reader.scene;
    for (const on of [0, 0.3, 0.6, 0.8]) {
      const small = stage.shadesSmall(1, layout.fold, on, canvasOf(Math.ceil(room.wide / 4), Math.ceil(room.high / 4)), 0, 1 / 4);
      const [from, to] = stage.shadeSpan(layout.fold, on);
      const pen = small.getContext("2d");
      const dark = (x, wide) => wide < 1 ? 0 : Math.max(...new Int32Array(pen.getImageData(x, 0, wide, small.height).data.buffer).map((point) => point >>> 24));
      const left = Math.max(0, Math.floor(from / 4));
      const right = Math.min(small.width, Math.ceil(to / 4));
      const lost = Math.max(dark(0, left), dark(right, small.width - right));
      holds(lost < 4, `${lang}, ${on} of the way: ${lost} of 255 lies outside ${from} to ${to}`);
    }
  }
});

test("the picture of a book has room for all of its shadow", ["wide", "phone"], async () => {
  for (const lang of ["en", "ar"]) {
    await opened({ lang });
    const { shelf } = Book.reader.scene;
    for (const { points, w, h } of [whole(shelf.closed()).shade, whole(shelf.bed(1)).shade]) {
      const right = Array.from({ length: h }, (_, y) => points[y * w + w - 1] >>> 24);
      const foot = Array.from({ length: w }, (_, x) => points[(h - 1) * w + x] >>> 24);
      holds(Math.max(...right, ...foot) < 8, `${lang}: ${Math.max(...right)} on the right, ${Math.max(...foot)} at the foot`);
    }
  }
});

test("the moving cover's picture has room for its shadow on the desk", ["wide", "phone"], async () => {
  for (const lang of ["en", "ar"]) {
    await opened({ lang });
    const { stage, room } = Book.reader.scene;
    for (let t = 0.05; t < 1; t += 0.15) {
      stage.cover(1, t);
      const { image, left, s } = stage.box;
      // The window's own edge may cut it.
      if (left + image.width >= Math.floor(room.wide * s)) continue;
      const out = new Int32Array(image.data.buffer);
      const right = Array.from({ length: image.height }, (_, y) => out[y * image.width + image.width - 1] >>> 24);
      holds(Math.max(...right) < 8, `${lang} at ${t.toFixed(2)}: ${Math.max(...right)} of 255`);
    }
  }
});
