// The windows the tests, the stills and the times are taken in.

const WINDOWS = {
  wide: { wide: 1366, high: 768 },
  big: { wide: 1920, high: 1080 },
  phone: { wide: 390, high: 844, sharp: 2 },
  low: { wide: 844, high: 390, sharp: 2 },
  // Common screens at a browser's or a system's larger size, and a small phone.
  small: { wide: 1024, high: 768, sharp: 1.25 },
  zoomed: { wide: 1093, high: 614, sharp: 1.25 },
  laptop: { wide: 1536, high: 864, sharp: 1.25 },
  tiny: { wide: 360, high: 640, sharp: 2 },
};

// Other common windows, for what each page must hold in all of them: wide and high.
const MORE_SIZES = [[1280, 720], [1600, 900]];

const ROOMS = {
  test: (name) => ({ ...WINDOWS[name.split("-")[0]], dark: name.endsWith("-dark"), still: name.endsWith("-still") }),
  stills: (name) => STILLS[name],
  speed: (name) => ({ ...WINDOWS[name], times: 10 }),
  standIns: (name) => STAND_INS[name],
};

// One window of each kind, and every one.
const EVERY = ["wide", "big", "phone", "low"];
const SIZES = Object.keys(WINDOWS);
// The windows `names` for the long tests `what`: a page of their own, which another browser can take.
const ownRooms = (what, names) => names.map((name) => `${name}-${what}`);
