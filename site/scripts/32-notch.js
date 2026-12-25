// The thumb index: a notch cut into the open edge for each section, through all the sheets that lie before its page.

// Where section `n`'s notch stands on the page.
const notchY = (n) => LOOK.notch.first + LOOK.notch.high / 2 + (n % LOOK.notch.row) * LOOK.notch.apart;

// A notch's shape for the right side: for each point how deep it is cut, 0 outside and 1 on its floor. A thumb's shape:
// round inside, straight to the open edge.
const notchShape = (s) => kept(`notch ${s}`, function* () {
  const { deep, high, slope } = LOOK.notch;
  const [wide, tall] = [deep + slope + 9, high * 1.24];
  const [w, h] = [Math.round(wide * s), Math.round(tall * s)];
  const part = new Float32Array(w * h);
  for (let j = 0, i = 0; j < h; j += 1) {
    const down = Math.abs((j + 0.5) / s - tall / 2) / (high / 2);
    for (let n = 0; n < w; n += 1, i += 1) {
      const inward = Math.max(0, deep + 5 - ((n + 0.5) / s - slope)) / (deep + 5);
      const inside = (1 - (inward ** 2.4 + down ** 2.6) ** (1 / 2.5)) * deep;
      part[i] = step(-slope * 0.5, slope * 0.5, inside);
    }
  }
  yield;
  return { w, h, part, wide, tall };
});

// A section's sign on the floor of its notch: how much ink each point of the notch's shape holds. `right` is the side.
const thumbPrint = (id, look, shape, s, right) => kept(`thumb ${id} ${s} ${right}`, function* () {
  const { deep, slope } = LOOK.notch;
  const size = 23;
  const from = slope + deep - size - 5;
  return printed(shape.w, shape.h, (pen) => {
    const x = right ? from : shape.wide - from - size;
    pen.drawImage(look.pictures[id], x * s, ((shape.tall - size) / 2 + 3) * s, size * s, size * s);
  });
});

// Cuts one notch into the open book's relief. `edge` is the page's outer edge and `head` its top in the relief, in
// units, `right` the side, and `paper` the sheets' light.
function* cutNotch(f, look, cut, { edge, head, right, thick, fan, paper }) {
  const { s } = f;
  const shape = yield* notchShape(s);
  const { deep, slope } = LOOK.notch;
  const from = Math.round((right ? edge - deep - slope : edge + deep + slope - shape.wide) * s);
  const top = Math.round((head + cut.y - shape.tall / 2) * s);
  const ink = yield* thumbPrint(cut.id, look, shape, s, right);
  const far = Math.round(edge * s) - from;
  // Beyond the sheets' fanned edges there is nothing to cut.
  const end = far + (right ? 1 : -1) * Math.round(fan * s);
  for (let j = 0; j < shape.h; j += 1) {
    for (let n = 0; n < shape.w; n += 1) {
      const part = shape.part[j * shape.w + (right ? n : shape.w - 1 - n)];
      const i = (top + j) * f.w + from + n;
      if (part <= 0 || (right ? n >= end : n < end)) continue;
      const on = right ? n < far : n >= far;
      const high = f.z[i];
      f.z[i] = mix(high, high - Math.min(high - LOOK.board - 2, 5 + thick * cut.depth), part);
      const lines = sheets(1 - part, (j + n) * (3 / s), 16) * 0.97;
      const cutEdge = part <= 0.01 ? 0 : part >= 0.1 ? 1 : (part - 0.01) / 0.09;
      const floor = on ? step(0.88, 0.99, part) : 0;
      const print = ink[j * shape.w + n];
      const at = (c, old) => mix(mix(old, paper[c] * lines, cutEdge), mix(cut.colour[c], cut.ink[c], print), floor);
      f.r[i] = at(0, f.r[i]);
      f.g[i] = at(1, f.g[i]);
      f.b[i] = at(2, f.b[i]);
    }
  }
}

// Adds the outline of the thumb notches `cuts` to a pen that draws in units, with the page's far edge at `edge`; `way`
// is 1 when the page's outside is on the right.
function cutOut(pen, cuts, edge, way) {
  const { deep, high } = LOOK.notch;
  pen.globalCompositeOperation = "destination-out";
  pen.beginPath();
  for (const { y } of cuts) {
    for (let k = 0; k <= 24; k += 1) {
      const down = Math.cos((k / 24) * Math.PI);
      const across = Math.max(0, 1 - Math.abs(down) ** 2.6) ** (1 / 2.4);
      pen.lineTo(edge + way * (5 - across * (deep + 5)), y - (down * high) / 2);
    }
    pen.closePath();
  }
  pen.fill();
  pen.globalCompositeOperation = "source-over";
}
