// Paper: its white, its grain, and the edges of many sheets lying on each other.

const PAPER = {
  // The share of white the paper sends back by day; there is room above it for the light on a bend.
  white: 0.925,
  // The grain is worked out for a square of this many points and laid side by side.
  tile: 512,
};

// The paper's light by day and in the evening, from the themes' own colours.
function paperOf(look, evening) {
  const theme = evening ? look.et66.dark : look.native.light;
  return light(theme.key).map((v) => v * (evening ? 1.06 : PAPER.white));
}

// The same in the lamp's light, as a colour of the page.
const litPaper = (look, evening) => hexOf(paperOf(look, evening).map((v, c) => v * flatLight(evening ? LOOK.evening : LOOK.day)[c]));

// How light the paper is over a square of points, about 1: a fine tooth, clouds and a few long fibres.
const grainOf = (s) => kept(`grain ${s}`, function* () {
  const { tile } = PAPER;
  const out = new Float32Array(tile * tile).fill(1);
  const fibre = new Float32Array(tile);
  yield* inRows(tile, (from, to) => {
    for (let j = from; j < to; j += 1) {
      const y = j / s;
      const row = out.subarray(j * tile, (j + 1) * tile);
      addNoise(row, tile, 0, 1.1 / s, y * 1.1, 0.02);
      addNoise(row, tile, 40, 0.05 / s, y * 0.05, 0.012);
      addNoise(row, tile, 90, 0.11 / s, y * 0.1, 0.006);
      fibre.fill(0);
      addNoise(fibre, tile, y * 0.04, 0.09 / s, y * 0.6, 1);
      for (let n = 0; n < tile; n += 1) if (fibre[n] > 0.34) row[n] -= (fibre[n] - 0.34) * 0.07;
    }
  });
  return out;
});

// The edges of the sheets where `part` of the block, 0 to 1, is under this point; `along` runs beside them.
function sheets(part, along, thick) {
  const lines = noise(part * thick * 0.62, along * 0.006) - 0.5;
  const hair = noise(part * thick * 1.7, along * 0.02) - 0.5;
  const folds = Math.abs((((part * thick) / 13) % 1) - 0.5);
  return 0.9 + lines * 0.34 + hair * 0.2 - 0.16 * step(0.4, 0.5, folds);
}

// The striped band sewn at the end of the spine, with `at` along it.
function band(look, at) {
  const odd = Math.floor(at / 4.2) & 1;
  return light(odd ? look.et66.light.enter : look.native.light.key).map((v) => v * 0.8);
}
