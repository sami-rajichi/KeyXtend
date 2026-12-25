// The printed endpapers: the plan of a keyboard, as old books print a map there.

const PLAN = {
  // The rows of a keyboard in key widths, from the numbers to the space bar.
  rows: [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2],
    [1.5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1.5],
    [1.75, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2.25],
    [2.25, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2.75],
    [1.25, 1.25, 1.25, 6.25, 1.25, 1.25, 1.25, 1.25],
  ],
  // A row's length and a key's width with its gap, in key widths and in units.
  long: 15,
  unit: 46,
  gap: 3.5,
};

// Adds a box with round corners to `pen`; the pen's own word for it is too new for many phones.
function roundBox(pen, x, y, w, h, corner) {
  pen.moveTo(x + corner, y);
  for (const [one, two] of [[[x + w, y], [x + w, y + h]], [[x + w, y + h], [x, y + h]], [[x, y + h], [x, y]], [[x, y], [x + w, y]]]) pen.arcTo(...one, ...two, corner);
  pen.closePath();
}

// Draws one flat key as the app's icon draws its two: sides, front, top and the light on its edge.
function flatKey(pen, x, y, w, h, colours) {
  const u = h / 40;
  const box = (dx, dy, dw, dh, corner, fill) => {
    pen.beginPath();
    roundBox(pen, x + dx * u, y + dy * u, w - dw * u, h - dh * u, corner * u);
    pen.fillStyle = fill;
    pen.fill();
  };
  box(0, 0, 0, 0, 8, colours.front);
  box(0, 0, 0, 4, 8, colours.side);
  box(2.6, 2.4, 5.2, 8.4, 6, colours.lit);
  box(2.6, 3.5, 5.2, 9.5, 6, colours.top);
}

// The part `t` of the way from the colour `a` to `b`, by their light.
function blend(a, b, t) {
  const [from, to] = [light(a), light(b)];
  return `rgb(${from.map((v, c) => Math.round(toScreen(mix(v, to[c], t)) * 255)).join(" ")})`;
}

// One half of the endpaper as a printed sheet's points: the left one, or the right one that goes on where it ends.
const endpaper = (look, s, right) => kept(`endpaper ${LOOK.page.wide} ${s} ${right}`, function* () {
  const { wide, high } = LOOK.page;
  const canvas = canvasOf(Math.round(wide * s), Math.round(high * s));
  const pen = canvas.getContext("2d", { willReadFrequently: true });
  const { icon } = look;
  const { unit, gap, rows, long } = PLAN;
  pen.fillStyle = icon.xFront;
  pen.fillRect(0, 0, canvas.width, canvas.height);
  pen.scale(s, s);
  const tones = {
    front: blend(icon.xFront, "#000000", 0.3),
    side: blend(icon.xFront, icon.xSide, 0.35),
    lit: blend(icon.xSide, icon.xCatch, 0.3),
    top: icon.xSide,
  };
  const from = right ? wide : 0;
  for (let y = -unit * 0.4, n = 0; y < high; y += unit, n += 1) {
    const row = rows[n % rows.length];
    for (let x = -from - unit * 0.5 - long * unit; x < wide; ) {
      for (const key of row) {
        if (x + key * unit > 0 && x < wide) flatKey(pen, x, y, key * unit - gap, unit - gap, tones);
        x += key * unit;
      }
    }
    yield;
  }
  const { data } = pen.getImageData(0, 0, canvas.width, canvas.height);
  return { points: new Int32Array(data.buffer), w: canvas.width, h: canvas.height, picture: canvas };
});
