// A small plate with caps on it. The plate and its caps are pictures of their own, so a pressed cap can sink.

const PLATE = { edge: 9, high: 7, corner: 10, gap: 8 };

// Where each cap of `rows` stands on its plate, and the plate's size.
function padPlaces(rows) {
  const { edge, gap: usual } = PLATE;
  let y = edge;
  let wide = 0;
  const places = [];
  for (const row of rows) {
    let x = edge;
    for (const key of row) {
      places.push({ key, x, y });
      wide = Math.max(wide, x + key.w + edge);
      x += key.w + (key.gap ?? usual);
    }
    y += row[0].h + usual;
  }
  return { places, wide, high: y - usual + edge };
}

// The bare plate as a relief.
function plateRelief(wide, high, colour, s) {
  const { around } = LOOK;
  const f = relief(wide + around.left + around.right, high + around.top + around.low, s);
  const metal = light(colour);
  for (let j = 0, i = 0; j < f.h; j += 1) {
    const y = (j + 0.5) / s - around.top;
    for (let n = 0; n < f.w; n += 1, i += 1) {
      const x = (n + 0.5) / s - around.left;
      if (x < 0 || y < 0 || x > wide || y > high) continue;
      const there = insideBox(x, y, wide, high, PLATE.corner);
      if (there <= 0) continue;
      f.a[i] = Math.min(1, there * s) * 255;
      f.z[i] = PLATE.high - 1.6 * (1 - step(0, 2.4, there)) + (noise(x * 1.6, y * 1.6) - 0.5) * 0.12;
      [f.r[i], f.g[i], f.b[i]] = metal;
      f.shine[i] = 0.05;
    }
  }
  return f;
}

// Stands the cap `c` on the relief `f`, its box's corner at x, y.
function standOn(f, c, x, y) {
  const left = Math.round(x * f.s);
  const top = Math.round(y * f.s);
  for (let j = 0, i = 0; j < c.h; j += 1) {
    for (let n = 0; n < c.w; n += 1, i += 1) {
      if (c.a[i] > 127) f.z[(top + j) * f.w + left + n] = PLATE.high + 3 + c.z[i];
    }
  }
}

// Draws a pad: the plate with the shadows its caps throw on it, each cap, and the whole pad's shadow on the desk.
function* padOf(rows, plate, look, s, { evening, glow }) {
  const lamp = evening ? LOOK.evening : LOOK.day;
  const { places, wide, high } = padPlaces(rows);
  const { around } = LOOK;
  const { room } = CAP;
  const f = plateRelief(wide, high, plate, s);
  yield;
  const caps = [];
  for (const { key } of places) {
    caps.push(capRelief(key, s, room));
    yield;
  }
  const bare = f.z.slice();
  places.forEach(({ x, y }, n) => standOn(f, caps[n], around.left + x - room, around.top + y - room));
  const shade = yield* shadow(f, lamp);
  const by = Math.max(2, Math.round(s * 2));
  const grid = yield* lightGrid(f, lamp, { reaches: [[4, 0.5], [12, 0.4]], samples: 16, soft: 0.4, by, glow });
  f.z = bare;
  const front = light(plate).map((v, c) => v * lamp.sky[c] * 0.42 * glow(around.left + wide / 2, around.top + high));
  const top = yield* lightUp(f, lamp, { grid });
  const side = inked(...front);
  const made = { plate: yield* draw(f, top, { rise: PLATE.high * LOOK.lean, wall: () => side }), shade, wide, high, caps: [] };
  for (const [n, { key, x, y }] of places.entries()) {
    const here = (px, py) => glow(px + around.left + x, py + around.top + y);
    const picture = yield* capPicture(caps[n], lamp, here);
    printCap(picture, look, key, s, { x: room, y: room + capRise() }, lamp, here(key.w / 2, key.h / 2));
    made.caps.push({ key, x, y, picture });
  }
  return made;
}
