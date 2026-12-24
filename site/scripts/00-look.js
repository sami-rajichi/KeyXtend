"use strict";
// The book's sizes, light and materials, in one place. A unit is a pixel of a 1366×768 window; about 29 make a centimetre.
const LOOK = {
  // Per window: the page, its margins at the fold and at the outer edge, its columns with the room between them, a
  // section's key, what stands on the cover, and the thumb notches with how many make a row. An upright window shows one
  // page, and a low one a page in two columns.
  shapes: {
    wide: {
      page: { wide: 484, high: 678 }, margins: [50, 66], columns: [1, 0], key: 178,
      cover: { margin: 74, stamp: 292, top: 108, name: { y: 536, size: 58 }, line: { y: 578, size: 19.5 } },
      notch: { deep: 37, high: 62, row: 8, first: 26, apart: 72, slope: 7 },
    },
    upright: {
      page: { wide: 398, high: 676 }, margins: [34, 54], columns: [1, 0], key: 178,
      cover: { margin: 38, stamp: 262, top: 108, name: { y: 536, size: 58 }, line: { y: 578, size: 19.5 } },
      notch: { deep: 37, high: 62, row: 8, first: 26, apart: 72, slope: 7 },
    },
    low: {
      page: { wide: 636, high: 334 }, margins: [40, 56], columns: [2, 28], key: 150,
      cover: { margin: 26, stamp: 196, top: 74, beside: 226, name: { y: 186, size: 58 }, line: { y: 224, size: 19.5 } },
      notch: { deep: 37, high: 45, row: 5, first: 10, apart: 52, slope: 6 },
    },
  },
  // The room each shape needs, how far the page's head is from its top, and how far the plates are from the book and from
  // each other. The spread is taken as long as a unit is at least `least` pixels there; below that one page reads better.
  rooms: {
    wide: { wide: 1366, high: 768, top: 28, beside: 30, foot: 38 },
    upright: { wide: 440, high: 922, top: 16, fold: 7, below: 20, apart: 12 },
    low: { wide: 844, high: 390, top: 18, fold: 7, beside: 10, apart: 14 },
  },
  least: 0.7,
  // Below this many pixels to a unit a spread's rows are higher for the finger than for their words, and a long list of
  // them stands in two columns.
  tight: 0.9,
  // The most points a picture of the desk may have; a sharper window shows it a little enlarged.
  points: 2.8e6,
  // The cover stands past the pages by `square`; a board is `board` thick and the pages together `block`.
  square: 5,
  board: 7,
  block: 84,
  // The desk is seen a little from the front: each unit of height shows this much of a front side.
  lean: 0.27,
  // The hollow spine of the closed book and the groove its cover folds at.
  spine: 17,
  groove: { at: 15, wide: 5, deep: 5 },
  // The room a drawn thing keeps around it for its shadow and its ribbon.
  around: { left: 26, top: 14, right: 104, low: 74 },
  ribbon: { wide: 11, thick: 1.1 },
  // How far the words under a heading are from its foot.
  lead: 14,
  // How far the edges of a picture on a page fade into the paper.
  fade: 7,
  // The size of the text on a page and on a card.
  text: 17,
  // Arabic letters are drawn this much larger, so that both scripts look as large.
  arabic: 1.1,
  // Where the light comes from (left, back, up), how wide its source is, and its share against the room's own light.
  day: { from: [-0.6, -0.48, 0.96], wide: 0.3, key: 0.68, tint: [1, 0.985, 0.955], sky: [0.97, 0.99, 1.05] },
  evening: { from: [-0.64, -0.46, 0.8], wide: 0.16, key: 0.68, tint: [1, 0.8, 0.55], sky: [0.92, 0.84, 0.86] },
};

const clamp = (v, low = 0, high = 1) => Math.min(high, Math.max(low, v));
const mix = (a, b, t) => a + (b - a) * t;
const step = (from, to, v) => {
  const t = clamp((v - from) / (to - from));
  return t * t * (3 - 2 * t);
};

// Colours are worked on as light, not as screen values.
const toLight = (v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const toScreen = (v) => (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);
const light = (hex) => [1, 3, 5].map((at) => toLight(parseInt(hex.slice(at, at + 2), 16) / 255));
const SCREEN = Uint8ClampedArray.from({ length: 4097 }, (_, n) => Math.round(toScreen(n / 4096) * 255));
