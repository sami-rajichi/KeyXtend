// The turning leaf's form. A hand pulls it over by its lower outer corner, so the paper bends as a part of a cone whose
// tip is on the fold's line, below the page: every line from that tip stays straight, and the bend runs across them.

const LEAF = {
  // Between how many lines the bend is worked out; between two of them all changes evenly.
  lines: 26,
  // The tip's distance below the page in page heights, at the start and later in the turn: the further, the more the
  // whole edge comes over at once. And how much later the bend comes to the head at first.
  tip: [0.42, 2.6],
  late: [1.9, 1.05],
  // The lens is this far away, and a lifted leaf moves up by this share of its height.
  lens: 7500,
  lean: 0.025,
  // The most points a unit of the picture has while it moves, so that a large sharp window stays smooth; the next ones
  // are for a computer that is too slow for the first.
  most: [1.45, 1.1, 0.8],
};

// The leaf's direction at its fold and at its free corner, `t` of the way through the turn: 0 lies flat on the side it
// leaves, half a turn on the other. The corner is pulled over first and settles last, on the air under it.
function leafEnds(t) {
  const fold = step(0.14, 0.97, t) ** 1.15;
  const pulled = Math.sin((Math.PI / 2) * clamp(t / 0.72)) ** 1.5;
  const float = 0.12 * Math.sin(Math.PI * step(0.62, 1, t));
  return [fold * Math.PI, (pulled - float) * Math.PI];
}

// The lines a form is made of: for each a point, its way, the same on the paper, and the way its front side looks.
function linesFor(last) {
  const names = ["x", "y", "z", "dx", "dy", "dz", "u", "v", "du", "dv", "nx", "ny", "nz", "from", "to"];
  return { last, ...Object.fromEntries(names.map((name) => [name, new Float64Array(last + 1)])) };
}

// Turns the vectors `a` and `b` towards each other by `angle`.
function swing(a, b, angle) {
  const [c, s] = [Math.cos(angle), Math.sin(angle)];
  for (let n = 0; n < 3; n += 1) [a[n], b[n]] = [a[n] * c + b[n] * s, b[n] * c - a[n] * s];
}

// The leaf `t` of the way through its turn, a page of `wide`×`high` units: x goes away from the fold, y down the page and
// z up from the desk. A place on line k is its point and so many units of its way; `from` and `to` are the page's ends.
function leafBend(t, { wide, high }) {
  const last = LEAF.lines;
  const bend = linesFor(last);
  const [fold, corner] = leafEnds(t);
  const below = high * mix(LEAF.tip[0], LEAF.tip[1], step(0.05, 0.8, t));
  const late = mix(LEAF.late[0], LEAF.late[1], step(0, 0.6, t));
  const all = Math.atan(wide / below);
  const turn = (k) => (corner - fold) * (k / last) ** late;
  // The line's own way, the way across it along the paper, and the way the front side looks.
  const line = [0, -1, 0];
  const across = [Math.cos(fold), 0, Math.sin(fold)];
  const front = [-Math.sin(fold), 0, Math.cos(fold)];
  for (let k = 0; k <= last; k += 1) {
    if (k > 0) {
      const more = (turn(k) - turn(k - 1)) / 2;
      swing(across, front, more);
      swing(line, across, all / last);
      swing(across, front, more);
    }
    const angle = (all * k) / last;
    const [sin, cos] = [Math.sin(angle), Math.cos(angle)];
    [bend.dx[k], bend.dy[k], bend.dz[k]] = line;
    [bend.nx[k], bend.ny[k], bend.nz[k]] = front;
    bend.y[k] = bend.v[k] = high + below;
    bend.du[k] = sin;
    bend.dv[k] = -cos;
    bend.from[k] = below / cos;
    bend.to[k] = Math.min((high + below) / cos, sin > 1e-9 ? wide / sin : Infinity);
  }
  return bend;
}
