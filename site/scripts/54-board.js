// The front cover while it opens: a stiff board that swings on a joint of cloth, with the pages before the reader's
// place lying on its inside.

const BOARD = {
  // The joint of cloth beside the board, and how many pieces its bend has.
  joint: 11,
  bends: 6,
  lens: 16000,
  lean: 0.012,
};

// How far the cover has swung, `t` of the way through the opening: it starts slowly and is set down softly.
const boardTurn = (t) => (Math.PI * (1 - Math.cos(Math.PI * t ** 0.86))) / 2;

// A face of the cover as lines from its head to its tail. `points` are its [x, z] across, with the way it looks at
// each, and `wide` how wide its picture is, in units.
function boardFace(points, wide) {
  const { square } = LOOK;
  const face = linesFor(points.length - 1);
  const far = points.reduce((sum, p, k) => (k === 0 ? 0 : sum + Math.hypot(p.x - points[k - 1].x, p.z - points[k - 1].z)), 0);
  let past = 0;
  points.forEach((p, k) => {
    if (k > 0) past += Math.hypot(p.x - points[k - 1].x, p.z - points[k - 1].z);
    face.x[k] = p.x;
    face.y[k] = -square;
    face.z[k] = p.z;
    face.dy[k] = 1;
    face.u[k] = (past / far) * wide;
    face.dv[k] = 1;
    face.nx[k] = p.nx;
    face.nz[k] = p.nz;
    face.to[k] = LOOK.page.high + square * 2;
  });
  return face;
}

// The cover's three faces seen on the way: its cloth, its edge and its inside. `wide` is its width, `thick` its own
// thickness with the pages on it; x goes away from the hinge and z up from the first page.
function boardBend(turn, { wide, thick }) {
  const { joint, bends } = BOARD;
  const inner = [{ x: 0, z: 0, turn: 0 }];
  for (let n = 1; n <= bends; n += 1) {
    const last = inner[n - 1];
    const here = turn * step(0, bends, n);
    const middle = (here + last.turn) / 2;
    inner.push({ x: last.x + (Math.cos(middle) * joint) / bends, z: last.z + (Math.sin(middle) * joint) / bends, turn: here });
  }
  const last = inner[bends];
  inner.push({ x: last.x + Math.cos(turn) * (wide - joint), z: last.z + Math.sin(turn) * (wide - joint), turn });
  const outer = inner.map((p) => ({ x: p.x - Math.sin(p.turn) * thick, z: p.z + Math.cos(p.turn) * thick, nx: -Math.sin(p.turn), nz: Math.cos(p.turn) }));
  const side = [Math.cos(turn), Math.sin(turn)];
  const edge = [outer[bends + 1], inner[bends + 1]].map(({ x, z }) => ({ x, z, nx: side[0], nz: side[1] }));
  const inside = [...inner].reverse().map((p) => ({ x: p.x, z: p.z, nx: Math.sin(p.turn), nz: -Math.cos(p.turn) }));
  return { outer, edge, inside };
}

// Draws the cover at the moment `t` into `image`. `pages` are the pictures of its cloth, its edge and its inside, `tail`
// how far their front sides reach under their feet when they lie flat.
function drawBoard(image, pages, t, { s, way, lamp, middle, top, wide, thick, tail }) {
  const turn = boardTurn(t);
  const flat = Math.abs(Math.cos(turn));
  const kit = { s, way, middle, top, high: LOOK.page.high, lens: BOARD.lens, lean: BOARD.lean };
  const seenBy = way < 0 ? mirrored(lamp) : lamp;
  const parts = boardBend(turn, { wide, thick });
  const forms = ["outer", "edge", "inside"].map((name) => {
    const page = pages[name];
    const bend = boardFace(parts[name], page.wide[0] / s);
    const [lit] = bendLight(bend, seenBy);
    const high = page.high - Math.round(tail * (1 - flat) * s * PAGE.tall);
    // A book that opens the other way has its pictures the other way round; the edge looks the same from both.
    const flip = way < 0 && name !== "edge";
    return { bend, faces: [{ page: { ...page, high }, lit, back: true, grows: way > 0, flip, holes: 0 }] };
  });
  const outer = forms[0].bend;
  const cast = castGrid(outer, seenBy, { left: -middle / s, top: -top / s, wide: image.width / s, high: image.height / s, way });
  drawBend(image, forms, cast, kit);
}
