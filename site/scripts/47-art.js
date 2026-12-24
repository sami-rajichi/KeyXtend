// The small drawing on the note: the book from above, the pointer on one half, and the way its page goes.

const ART = {
  // The drawing's own size; all below is in its units. The fold is in its middle.
  wide: 104,
  high: 66,
  // The cover with its round corners, and one page from the fold to its outer edge as the curves of its head and its foot.
  cover: { from: [3, 14], to: [101, 64], round: 3.5 },
  page: "M52 19C46 14.5 30 13.5 7 16V58.5C30 56 46 57 52 61.5Z",
  // A page that lies alone, as a phone shows it, with its middle marked.
  alone: { from: [17, 14], to: [91, 64], page: "M20 17.5C40 15.5 66 15.5 88 17V60.5C66 59.5 40 59.5 20 61Z", middle: "M52 19V59" },
  lines: ["M15 26C26 25 36 25.4 44 27.4", "M15 33C26 32 36 32.4 44 34.4", "M15 40C26 39 36 39.4 44 41.4", "M15 47C22 46.4 28 46.4 33 47"],
  // The way of the page over the book, and its head.
  way: "M94 11C84 1.5 58 0 43 8.5",
  tip: "M49.6 1.6 42.6 8.7 52.4 11",
  // The pointer from its tip, where that is, and the rays of its click.
  hand: "M0 0V17.4L4.3 13.5 7.4 20.3 10.6 18.9 7.6 12.2 13.4 11.8Z",
  at: [73, 33],
  // How far that place moves in the mirrored drawing, as the pointer itself never turns.
  aside: 6,
  rays: "M-3.4 -3.4-6.4-6.4M1.4-5V-9M-5 1.4H-9",
};

// Draws it into the box of `form`; a book that opens to the right is drawn in a mirror, but for the pointer.
function noteDrawing(pen, { art: { x, y, wide }, rtl, alone }, tones) {
  const stroke = (path, colour, width) => {
    Object.assign(pen, { strokeStyle: colour, lineWidth: width, lineCap: "round", lineJoin: "round" });
    pen.stroke(new Path2D(path));
  };
  const share = wide / ART.wide;
  pen.save();
  pen.translate(x, y);
  pen.scale(share, share);
  pen.save();
  if (rtl) pen.transform(-1, 0, 0, 1, ART.wide, 0);
  if (alone) drawAlone(pen, stroke, tones);
  else drawOpen(pen, stroke, tones);
  for (const path of [ART.way, ART.tip]) stroke(path, tones.cloth, 2.6);
  pen.restore();
  const [left, top] = ART.at;
  pen.translate(rtl ? ART.wide - left - ART.aside : left, top);
  stroke(ART.rays, tones.cloth, 1.8);
  pen.fillStyle = tones.page;
  pen.fill(new Path2D(ART.hand));
  stroke(ART.hand, tones.ink, 1.3);
  pen.restore();
}

// Fills the cover from corner to corner.
function drawCover(pen, { from, to, round = ART.cover.round }, colour) {
  boxPath(pen, ...from, to[0] - from[0], to[1] - from[1], round);
  pen.fillStyle = colour;
  pen.fill();
}

// The open book, the half under the pointer in the cloth's colour.
function drawOpen(pen, stroke, tones) {
  drawCover(pen, ART.cover, tones.cloth);
  for (const turned of [false, true]) {
    pen.save();
    if (turned) pen.transform(-1, 0, 0, 1, ART.wide, 0);
    drawPage(pen, ART.page, tones, turned);
    if (!turned) for (const line of ART.lines) stroke(line, tones.line, 1.1);
    pen.restore();
  }
  stroke("M52 19V61", tones.line, 0.8);
}

// One page alone, its middle marked, the half under the pointer in the cloth's colour.
function drawAlone(pen, stroke, tones) {
  const { page, middle } = ART.alone;
  drawCover(pen, ART.alone, tones.cloth);
  drawPage(pen, page, tones, false);
  pen.save();
  pen.clip(new Path2D(`${middle}H${ART.wide}V0H52Z`));
  drawPage(pen, page, tones, true);
  pen.restore();
  pen.setLineDash([2.5, 3]);
  stroke(middle, tones.line, 1.2);
  pen.setLineDash([]);
}

function drawPage(pen, path, { page, cloth }, chosen) {
  pen.fillStyle = page;
  pen.fill(new Path2D(path));
  if (!chosen) return;
  pen.save();
  pen.globalAlpha *= 0.16;
  pen.fillStyle = cloth;
  pen.fill(new Path2D(path));
  pen.restore();
}
