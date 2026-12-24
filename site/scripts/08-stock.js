// Pictures that take long to draw are kept while they are of use: the wood, the cloth, a blank cap of each colour, the
// book at the places near the reader.

// How many of each kind are kept, by the first word of their names; the open book and its pages are large. Whatever the
// book's length, it takes no more memory than this.
const KEPT = {
  wood: 1, desk: 2, grain: 3, cloth: 3, stamp: 2, notch: 4, thumb: 60, endpaper: 4, key: 8, closed: 2, bed: 4, rough: 2, page: 6, draft: 10, board: 1, base: 2, parts: 3,
};
// How many are left when the book rests and its neighbours are ready.
const RESTING = { closed: 1, endpaper: 2, key: 4, bed: 3, rough: 0, page: 4 };

const STOCK = new Map();
// The pieces of work begun and not yet done.
const BEGUN = new Map();

// What is kept as `name`, made by `work` when it is not there. Whoever needs it before it is done goes on with the work
// where it stands.
function* kept(name, work) {
  let now;
  while (!STOCK.has(name)) {
    if (!BEGUN.has(name)) BEGUN.set(name, work());
    const { done, value } = BEGUN.get(name).next(now);
    if (done) {
      BEGUN.delete(name);
      STOCK.set(name, value);
      tidyStock(name.split(" ")[0]);
    } else now = yield;
  }
  return again(name);
}

// Lets go of all that is kept and begun, as the window has another size.
function emptyStock() {
  STOCK.clear();
  BEGUN.clear();
}

// Lets go of work that was left, but for the one named `still`: half a picture takes more room than a whole one.
function dropBegun(still = null) {
  for (const name of [...BEGUN.keys()]) if (name !== still) BEGUN.delete(name);
}

// Lets go of all but the `most` newest things of `kind`.
function tidyStock(kind, most = KEPT[kind]) {
  const names = [...STOCK.keys()].filter((name) => name.startsWith(`${kind} `));
  for (const name of names.slice(0, Math.max(0, names.length - most))) STOCK.delete(name);
}

// Lets go of what only a reader on the way needs.
function restStock() {
  for (const [kind, most] of Object.entries(RESTING)) tidyStock(kind, most);
}

// Asks for `name` again, so that it counts as the newest of its kind; undefined if it is not there.
function again(name) {
  const found = STOCK.get(name);
  if (found === undefined) return undefined;
  STOCK.delete(name);
  STOCK.set(name, found);
  return found;
}
