// Work in small steps, and what is kept of it.

function* counted(steps, seen) {
  for (let n = 1; n <= steps; n += 1) {
    seen.push(n);
    yield;
  }
  return `${steps} done`;
}

// A clock whose time passes while work is done: each look at it is a millisecond later.
class BusyClock extends TestClock {
  now() {
    this.time += 1;
    return this.time;
  }
}

test("a piece of work is done at once when it is needed", ["wide"], () => {
  const seen = [];
  same(whole(counted(3, seen)), "3 done");
  same(seen, [1, 2, 3]);
});

test("errands run in their order, a little at a time, with a rest in between", ["wide"], () => {
  const clock = new BusyClock();
  const errands = new Errands(clock, { slice: 2, rest: 10 });
  const [seen, done] = [[], []];
  errands.ask(counted(3, seen), (what) => done.push(what));
  errands.ask(counted(1, seen), (what) => done.push(what));
  same(seen, [], "before the rest");
  const [first] = clock.waiting;
  clock.tick(10);
  holds(seen.length > 0 && seen.length < 4, `one slice did ${seen}`);
  holds(clock.waiting[0].at >= first.at + 10, "there is a rest");
  clock.tick(100);
  same([seen, done], [[1, 2, 3, 1], ["3 done", "1 done"]]);
  same(clock.waiting, [], "what waits");
});

test("dropped errands never run", ["wide"], () => {
  const clock = new BusyClock();
  const errands = new Errands(clock, { slice: 2, rest: 10 });
  const seen = [];
  errands.ask(counted(3, seen));
  errands.clear();
  clock.tick(100);
  same(seen, []);
});

test("what is kept is made once, and whoever needs it early goes on with it", ["wide"], () => {
  const seen = [];
  const make = () => kept("a test's thing", () => counted(3, seen));
  const first = make();
  first.next();
  same(whole(make()), "3 done");
  same(whole(first), "3 done");
  same(whole(make()), "3 done");
  same(seen, [1, 2, 3]);
  STOCK.delete("a test's thing");
});

test("work that waits for something goes on without it once somebody waits for the work", ["wide"], () => {
  function* waiting() {
    for (;;) if (yield) return "done without it";
  }
  const work = kept("a thing that waits", waiting);
  same([1, 2, 3].map(() => work.next().done), [false, false, false], "while nobody waits");
  same(whole(work), "done without it");
  STOCK.delete("a thing that waits");
});

test("only the newest of a kind are kept", ["wide"], () => {
  KEPT.tested = 2;
  const make = (n) => whole(kept(`tested ${n}`, () => counted(1, [])));
  const there = () => [...STOCK.keys()].filter((name) => name.startsWith("tested "));
  for (const n of [1, 2, 1, 3]) make(n);
  same(there(), ["tested 1", "tested 3"]);
  tidyStock("tested", 0);
  same(there(), []);
  delete KEPT.tested;
});

test("every kind of thing that is kept has its number", ["wide", "phone"], async () => {
  await opened({ at: "#en-contents", live: true });
  const kinds = [...STOCK.keys()].map((name) => name.split(" ")[0]);
  same([...new Set(kinds)].filter((kind) => !(kind in KEPT)), []);
});

test("work that was left is let go of, and made anew when it is needed", ["wide"], () => {
  const seen = [];
  const make = () => kept("a left thing", () => counted(3, seen));
  const first = make();
  first.next();
  dropBegun();
  same([BEGUN.size, whole(first), seen], [0, "3 done", [1, 1, 2, 3]]);
  STOCK.delete("a left thing");
});

test("a leaf that is not ready turns at once with fewer points, and a ready one with all", ["wide", "phone"], async () => {
  await opened({ at: "#en-start" });
  const { scene, machine } = Book.reader;
  const { shelf } = scene;
  const view = { kind: "turning", sheet: machine.at, from: machine.at, to: machine.at + 1 };
  same([shelf.sharp(view), shelf.aim(view)], [SHELF.rough.early, 1]);
  whole(scene.ahead({ kind: "open", at: machine.at }, machine));
  same(shelf.sharp(view), 1);
  // Nobody can read the leaves in the middle of a far jump, ready or not.
  same(shelf.sharp({ ...view, sheet: view.sheet + 3, to: view.sheet + 6 }), SHELF.rough.leaf);
});
