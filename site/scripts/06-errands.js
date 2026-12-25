// Work in small steps. A long piece of drawing is a generator that rests between its steps, so it can be done at once or
// a little at a time while the reader reads.

// Calls `run(from, to)` for all of `count` rows, `step` at a time, resting in between.
function* inRows(count, run, step = 32) {
  for (let from = 0; from < count; from += step) {
    run(from, Math.min(count, from + step));
    yield;
  }
}

// Does all of a piece of work at once, and tells it so: what waits for something then goes on without it.
function whole(work) {
  for (;;) {
    const { done, value } = work.next(true);
    if (done) return value;
  }
}

// The errands to run while nothing else moves, in the order they were asked for. `clock` gives the time and calls back,
// so a test can stand still.
class Errands {
  constructor(clock, { slice, rest }) {
    this.clock = clock;
    this.slice = slice;
    this.rest = rest;
    this.list = [];
    this.waits = false;
  }

  // Asks for `work`; `done` gets what it makes.
  ask(work, done = () => {}) {
    this.list.push({ work, done });
    this.wake();
  }

  // Drops all that is not done yet.
  clear() {
    this.list = [];
  }

  wake() {
    if (this.waits || this.list.length === 0) return;
    this.waits = true;
    this.clock.after(this.rest, () => {
      this.waits = false;
      this.spend(this.slice);
      this.wake();
    });
  }

  // Works for about `ms`.
  spend(ms) {
    const end = this.clock.now() + ms;
    while (this.list.length > 0) {
      const [first] = this.list;
      const { done, value } = first.work.next();
      if (done) {
        this.list.splice(this.list.indexOf(first), 1);
        first.done(value);
      }
      if (this.clock.now() >= end) return;
    }
  }
}

// The reader's own clock.
const CLOCK = {
  now: () => performance.now(),
  after: (ms, run) => setTimeout(run, ms),
  frame: (run) => requestAnimationFrame(() => run(performance.now())),
};
