// The turning leaf's form, alone: what a sheet of paper must do at every moment of its turn.

const SHEET = { wide: 480, high: 680 };

// The place in space of the sheet's point `u` from the fold and `v` from the head, on the line of the bend `k`.
function onSheet(bend, k, reach) {
  const at = (from, way) => from[k] + reach * way[k];
  return { x: at(bend.x, bend.dx), y: at(bend.y, bend.dy), z: at(bend.z, bend.dz), u: at(bend.u, bend.du), v: at(bend.v, bend.dv) };
}

test("a leaf lies flat on one side before its turn and flat on the other after it", ["wide"], () => {
  for (const [t, way] of [[0, 1], [1, -1]]) {
    const bend = leafBend(t, SHEET);
    for (let k = 0; k <= bend.last; k += 1) {
      const p = onSheet(bend, k, 500);
      holds(Math.abs(p.x - way * p.u) < 1e-6 && Math.abs(p.y - p.v) < 1e-6 && Math.abs(p.z) < 1e-6, `at ${t}: ${JSON.stringify(p)}`);
    }
  }
});

test("paper bends and never stretches", ["wide"], () => {
  for (let t = 0; t <= 1; t += 0.05) {
    const bend = leafBend(t, SHEET);
    for (let k = 1; k <= bend.last; k += 1) {
      const [a, b, c] = [onSheet(bend, k - 1, 600), onSheet(bend, k, 600), onSheet(bend, k, 700)];
      const inSpace = Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
      const onPaper = Math.hypot(a.u - b.u, a.v - b.v);
      holds(Math.abs(inSpace - onPaper) < 0.02 * onPaper + 1e-6, `at ${t}, line ${k}: ${inSpace} for ${onPaper}`);
      holds(Math.abs(Math.hypot(b.x - c.x, b.y - c.y, b.z - c.z) - 100) < 1e-6, `at ${t}, line ${k} is no line`);
    }
  }
});

test("the lower outer corner rises first, and no point goes under the desk", ["wide"], () => {
  const high = (t, share) => {
    const bend = leafBend(t, SHEET);
    const { wide, high: tall } = SHEET;
    // The line of the bend that passes the outer edge at this share of its height.
    let best = null;
    for (let k = 0; k <= bend.last; k += 1) {
      const reach = bend.du[k] > 1e-9 ? wide / bend.du[k] : Infinity;
      const p = reach < Infinity ? onSheet(bend, k, reach) : null;
      if (p && (!best || Math.abs(p.v - share * tall) < Math.abs(best.v - share * tall))) best = p;
    }
    return best.z;
  };
  holds(high(0.12, 0.98) > 25 && high(0.12, 0.02) < 0.4 * high(0.12, 0.98), `${high(0.12, 0.98)} and ${high(0.12, 0.02)}`);
  for (let t = 0; t <= 1; t += 0.02) for (const share of [0, 0.5, 1]) holds(high(t, share) > -3, `under at ${t}, ${share}: ${high(t, share)}`);
});

test("the leaf moves evenly, with no jump from one frame to the next", ["wide"], () => {
  let last = null;
  for (let n = 0; n <= 100; n += 1) {
    const bend = leafBend(n / 100, SHEET);
    const p = onSheet(bend, bend.last, SHEET.wide / bend.du[bend.last]);
    if (last) holds(Math.hypot(p.x - last.x, p.y - last.y, p.z - last.z) < 45, `a jump at ${n}`);
    last = p;
  }
});

test("the cover swings over from flat to flat and is never lower than the book", ["wide"], () => {
  const size = { wide: 482, thick: 20 };
  same([boardTurn(0), boardTurn(1)], [0, Math.PI]);
  const [shut, open] = [0, Math.PI].map((turn) => boardBend(turn, size));
  same([shut.outer.at(-1).x, shut.outer.at(-1).z].map(Math.round), [482, 20]);
  // Its joint of cloth goes round, so the board reaches less far on the other side.
  holds(Math.abs(open.inside[0].x + 482 - BOARD.joint) < 1, `it reaches to ${open.inside[0].x}`);
  for (let t = 0; t <= 1; t += 0.05) {
    const { outer, inside } = boardBend(boardTurn(t), size);
    holds(inside.every((p) => p.z > -0.5) && outer.every((p) => p.z > -0.5 - size.thick), `at ${t} it is in the book`);
  }
});
