// The book's state, alone: no page, no picture, and a time the test gives.

const BRIEF = { open: 100, close: 80, turn: 70, jump: 120, leaves: 3 };

// A book of ten spreads at rest at `at`, or closed.
function bookAt(at) {
  const book = new Machine(10, BRIEF);
  if (at === null) return book;
  book.ask({ to: at }, 0);
  book.tick(1000);
  return book;
}

test("a closed book opens at the first spread, then turns to the second by itself", ["wide"], () => {
  const book = bookAt(null);
  same(book.view(0), { kind: "closed" });
  same(book.ask("open", 0), true);
  same(book.view(50), { kind: "opening", to: 0, t: 0.5 });
  same(book.view(100), { kind: "turning", from: 0, to: 1, t: 0, sheet: 0, forward: true, left: 0, right: 1, last: true });
  same(book.view(170), { kind: "open", at: 1 });
});

test("it opens at once where it was left or where a link leads", ["wide"], () => {
  const book = bookAt(null);
  book.at = 6;
  book.ask("open", 0);
  same(book.view(100), { kind: "open", at: 6 });
  const linked = bookAt(null);
  linked.ask({ to: 4 }, 0);
  same(linked.view(99).to, 4);
  same(linked.view(100), { kind: "open", at: 4 });
});

test("next and back turn one leaf, and its two sides are the pages of one sheet", ["wide"], () => {
  const book = bookAt(3);
  book.ask("next", 1000);
  same(book.view(1035), { kind: "turning", from: 3, to: 4, t: 0.5, sheet: 3, forward: true, left: 3, right: 4, last: true });
  same(book.view(1070), { kind: "open", at: 4 });
  book.ask("back", 2000);
  const back = { kind: "turning", from: 4, to: 3, t: 0.5, sheet: 3, forward: false, left: 3, right: 4, last: true };
  same(book.view(2035), back);
  same(book.view(2070), { kind: "open", at: 3 });
});

test("the last spread has no next, and before the first the book closes", ["wide"], () => {
  const last = bookAt(9);
  same(last.ask("next", 1000), false);
  same(last.view(1000), { kind: "open", at: 9 });
  // The endpapers are reached from the title page only: a book that opens there turns on by itself.
  const first = bookAt(1);
  first.ask("back", 1000);
  same(first.tick(2000), { kind: "open", at: 0 });
  same(first.ask("back", 2000), true);
  same(first.view(2040), { kind: "closing", from: 0, t: 0.5 });
  same(first.view(2080), { kind: "closed" });
});

test("home, end, close and the same place again", ["wide"], () => {
  const book = bookAt(5);
  same(book.ask({ to: 5 }, 1000), false);
  book.ask("last", 1000);
  same(book.tick(3000).at, 9);
  book.ask("first", 3000);
  same(book.tick(5000).at, 1);
  book.ask("close", 5000);
  same(book.tick(6000).kind, "closed");
  same(book.at, 1);
  same(book.ask("close", 6000), false);
});

test("a place outside the book is the nearest one in it", ["wide"], () => {
  const book = bookAt(5);
  book.ask({ to: 99 }, 1000);
  same(book.tick(3000).at, 9);
  book.ask({ to: -4 }, 3000);
  same(book.tick(5000).at, 0);
});

test("a second move while a leaf turns finishes it at once and turns again", ["wide"], () => {
  const book = bookAt(3);
  book.ask("next", 1000);
  book.ask("next", 1010);
  const { from, to, t } = book.view(1010);
  same([from, to, t], [4, 5, 0]);
  same(book.view(1080), { kind: "open", at: 5 });
});

test("a move while it opens or closes finishes that at once", ["wide"], () => {
  const book = bookAt(null);
  book.ask("open", 0);
  book.ask("next", 10);
  same([book.view(10).from, book.view(10).to], [1, 2]);
  book.ask("close", 20);
  same(book.view(20), { kind: "closing", from: 2, t: 0 });
  book.ask("open", 30);
  same(book.view(30), { kind: "opening", to: 2, t: 0 });
});

test("a far jump turns three leaves at most, in the time set for a jump", ["wide"], () => {
  const book = bookAt(1);
  book.ask({ to: 8 }, 0);
  const seen = [0, 41, 81].map((now) => book.view(now));
  same(seen.map((v) => v.sheet), [1, 4, 7]);
  // Each leaf lies on the back of the one before it, and shows the front of the one after it.
  same(seen.map((v) => [v.left, v.right]), [[1, 4], [2, 7], [5, 8]]);
  same(seen.map((v) => v.last), [false, false, true]);
  same(book.view(120), { kind: "open", at: 8 });
  book.ask({ to: 1 }, 200);
  const back = [200, 241, 281].map((now) => book.view(now));
  same(back.map((v) => v.sheet), [7, 4, 1]);
  same(back.map((v) => [v.left, v.right]), [[5, 8], [2, 7], [1, 4]]);
  same(back.every((v) => !v.forward), true);
});

test("a jump of two spreads turns two leaves", ["wide"], () => {
  const book = bookAt(1);
  book.ask({ to: 3 }, 0);
  same([book.view(0), book.view(61)].map((v) => v.sheet), [1, 2]);
});

test("the time to make a move ready is not taken from it", ["wide"], () => {
  const book = bookAt(1);
  book.ask({ to: 3 }, 0);
  const [first, second] = book.moves.map((move) => move.start);
  book.shift(30);
  same(book.moves.map((move) => move.start), [first + 30, second + 30]);
  same(book.view(10).t, 0);
});

test("with less motion every move is done at once", ["wide"], () => {
  const book = new Machine(10, BRIEF);
  book.still = true;
  book.ask("open", 0);
  same(book.view(0), { kind: "open", at: 1 });
  book.ask({ to: 7 }, 0);
  same(book.view(0), { kind: "open", at: 7 });
  book.ask("close", 0);
  same(book.view(0), { kind: "closed" });
});

test("any row of moves at any time leaves the book at a place it has", ["wide"], () => {
  const moves = ["open", "close", "next", "back", "first", "last", { to: 4 }, { to: 77 }];
  for (let seed = 1; seed <= 200; seed += 1) {
    const book = new Machine(10, BRIEF);
    let [now, n] = [0, seed];
    for (let k = 0; k < 30; k += 1) {
      n = (n * 48271) % 2147483647;
      book.ask(moves[n % moves.length], now);
      now += n % 90;
      const view = book.view(now);
      const places = [view.at, view.from, view.to, view.left, view.right, view.sheet].filter((v) => v !== undefined);
      holds(places.every((v) => v >= 0 && v < 10), `seed ${seed}: ${JSON.stringify(view)}`);
      holds(view.t === undefined || (view.t >= 0 && view.t < 1), `seed ${seed}: ${JSON.stringify(view)}`);
    }
    now += 1000;
    holds(["open", "closed"].includes(book.view(now).kind), `seed ${seed} never rests`);
  }
});

test("the machine asks where its book lies once somebody wants to know, and then no more", ["wide"], () => {
  const book = new Machine(10, BRIEF);
  let asked = 0;
  book.lies(() => ({ count: 3 + (asked += 1), at: 2 }));
  same([book.view(0), asked], [{ kind: "closed" }, 0], "a closed book");
  same([book.ask("open", 0), book.at, book.count, asked], [true, 2, 4, 1], "the opened one");
  book.at = 1;
  same([book.at, book.count, asked], [1, 4, 1], "after a move");
});
