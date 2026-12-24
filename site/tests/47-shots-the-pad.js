// The stand-ins of the chapter Scroll: the round pad at work, a page with the frame that shows what moves, and the rows of
// Settings that set the pad.

// The square of the button that stops the pad.
SIGNS.stop = "M9 8h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1z";
const PAD = 39;
// Each arrow of the pad: the way it points, as a turn from the right.
const ARROWS = { right: 0, down: 90, left: 180, up: 270 };

// The pad around x, y with the arrow `lit` lit and as many dots under its square as the speed `pace` has. Gives the boxes of
// its arrows, of the button in its middle, and of the lower arrow's part at the pad's edge.
function padAtWork(kit, x, y, lit, pace, round = PAD) {
  const { pen, tones } = kit;
  scrollPad(kit, x, y, round);
  const marks = {};
  for (const [name, turn] of Object.entries(ARROWS)) {
    const [from, to] = [turn - 45, turn + 45].map((degrees) => (degrees * Math.PI) / 180);
    if (name === lit) {
      Object.assign(pen, { fillStyle: tones.lit });
      pen.beginPath();
      pen.moveTo(x, y);
      pen.arc(x, y, round, from, to);
      pen.fill();
    }
    const [dx, dy] = [Math.cos((turn * Math.PI) / 180), Math.sin((turn * Math.PI) / 180)];
    const [cx, cy, half] = [x + dx * round * 0.74, y + dy * round * 0.74, round * 0.19];
    pen.save();
    pen.translate(cx, cy);
    pen.rotate((turn * Math.PI) / 180);
    signAt(kit, "next", 0, 0, round * 0.4, name === lit ? tones.litInk : tones.ink);
    pen.restore();
    marks[name] = [cx - half, cy - half, half * 2, half * 2];
  }
  const middle = round * 0.44;
  dot(kit, x, y, middle, tones.lit);
  signAt(kit, "stop", x, y - round * 0.05, round * 0.5, tones.litInk);
  for (const n of [0, 1]) {
    pen.globalAlpha = n < pace ? 1 : 0.4;
    dot(kit, x + (n - 0.5) * round * 0.16, y + round * 0.25, round * 0.045, tones.litInk);
  }
  pen.globalAlpha = 1;
  marks.stop = [x - middle, y - middle, middle * 2, middle * 2];
  // A little wider, so that a number beside it hides nothing of its light.
  const far = round * Math.SQRT1_2;
  marks.foot = [x - far - 2, y + far, far * 2 + 4, round - far];
  return marks;
}

// The lower half of the pad, or its middle, from near, with the pointer on the part `on`.
const padFrom = (y, lit, pace, on, ...named) => ({ size: [176, 104], by: 1.692, draw: (kit) => {
  ground(kit);
  const marks = padAtWork(kit, kit.wide / 2, y, lit, pace);
  const [x, top, w, h] = marks[on];
  arrow(kit, x + w * 0.8, top + h * 0.6);
  return only(marks, ...named);
} });

// The names of the app that the page `page` says in its steps and notes, in order.
const saidOn = (lang, page) => [...document.querySelectorAll(`#${lang}-${page} :is(.steps li, .notes p) :is(b:not(.step), strong, .way)`)].map((one) => one.textContent);

// Rows of a page of Settings, one under the other, each with its name, or a bar for it, and what its control draws at its end. Gives their
// marks, each with the box of its whole row.
function rowsAt(kit, rows) {
  const { wide, tones, rtl } = kit;
  ground(kit);
  return rows.map(([name, control], n) => {
    const y = 5 + n * 80;
    const card = [1, y, wide - 2, 74];
    plainBox(kit, card, tones.key);
    const { marks, from } = control(kit, wide - 13, y + 37);
    if (name) sayAt(kit, name, rtl ? from - 14 : 17, y + 28, rtl ? "right" : "left");
    else bar(kit, rtl ? from - 104 : 17, y + 28, 90);
    bar(kit, rtl ? from - 134 : 17, y + 48, 120);
    return { ...marks, card };
  });
}

Object.assign(PICTURES, {
  "scroll-keyboard": { size: [368, 117], by: 1, each: true, draw: (kit) => {
    const { side } = PICTURES["mouse-keyboard"].draw(kit);
    padAtWork(kit, 312.5, 63, "down", 1, 20.5);
    return { pad: [292, 42.5, 41, 41], side };
  } },
  // A page of an app that is longer than its window.
  "scroll-page": { size: [368, 98], by: 1, each: true, draw: (kit) => {
    const { pen, tones, wide, high, rtl } = kit;
    const page = [34, 12, wide - 68, high - 24];
    plainBox(kit, page, tones.key, 4);
    const [from, broad] = [54, wide - 108];
    const line = (y, share) => bar(kit, rtl ? wide - from - broad * share : from, y, broad * share);
    // A short heading, with room for a number at the end of its line.
    line(25, 0.4);
    [0.96, 1, 0.92, 0.6].forEach((share, n) => line(42.5 + n * 10.5, share));
    const frame = page.map((v, n) => v + (n < 2 ? -4 : 8));
    boxPath(pen, ...frame, 6);
    Object.assign(pen, { strokeStyle: tones.on, lineWidth: 2 });
    pen.stroke();
    // Around the frame lies a little of the ground.
    return { heading: [from, 20, broad, 10], frame: frame.map((v, n) => v + (n < 2 ? -6 : 12)) };
  } },
  "scroll-pad-slow": padFrom(21, "down", 1, "down", "foot", "stop"),
  "scroll-pad-fast": padFrom(21, "down", 2, "down", "foot", "stop"),
  "scroll-pad-stop": padFrom(21, "down", 1, "stop", "foot", "stop"),
  "scroll-pad-right": padFrom(30.7, "right", 1, "right", "left", "right", "stop"),
  "scroll-settings-scroll": lineOf("scroll-set"),
  "scroll-settings-speeds": { size: [368, 136], by: 0.836, each: true, draw: (kit) => {
    const [, , ...names] = saidOn(kit.lang, "scroll-set");
    const [slow, fast] = rowsAt(kit, [[names[0], stepper], [names[1], stepper]]);
    return { slow: slow.time, fast: fast.time };
  } },
  "scroll-settings-stops": { size: [368, 203], by: 0.836, each: true, draw: (kit) => {
    const names = saidOn(kit.lang, "scroll-set-2");
    const [after, end, click] = rowsAt(kit, [[names[0], stepper], [names[1], toggle], [names.at(-1), toggle]]);
    return { after: after.time, end: end.switch, click: click.switch };
  } },
});
