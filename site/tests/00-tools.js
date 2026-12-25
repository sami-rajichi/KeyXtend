"use strict";
// What the test page's tests are written with, and what `cargo xtask site test`, `stills`, `speed` and
// `stand-ins` ask it for.

const Tests = {
  all: { test: [], stills: [], speed: [], standIns: [] },

  // Every room there is something to do in for `kind`: the window's size, its sharpness and the reader's wishes.
  rooms(kind) {
    const names = new Set(Tests.all[kind].map((one) => one.room));
    return [...names].map((name) => ({ sharp: 1, dark: false, still: false, times: 1, ...ROOMS[kind](name), name }));
  },

  // Does all there is for `kind` in the room `name`, one after the other, and says how each went.
  async run(kind, name) {
    const told = [];
    for (const one of Tests.all[kind].filter((t) => t.room === name)) {
      try {
        Book.fault = null;
        const found = await one.run();
        if (Book.fault) throw Book.fault;
        told.push(...(Array.isArray(found) ? found : [{ name: one.name }]));
      } catch (why) {
        told.push({ name: one.name, fault: why.stack ?? String(why) });
      }
    }
    // What the last test left to do comes first, as a fault in it belongs to this room.
    await new Promise((done) => requestAnimationFrame(() => setTimeout(done)));
    return told.map((t) => ({ fault: null, value: null, most: null, ...t }));
  },
};

// What a copy of the page's would put on the clipboard, by either way: no test touches this computer's own. With `refuse`
// the browser lets none happen.
const CLIPS = {
  list: [],
  refuse: false,

  take(text) {
    if (CLIPS.refuse) throw new Error("no copy");
    CLIPS.list.push(text);
    return true;
  },

  taken: () => CLIPS.list.splice(0),

  // Waits until a copy that was asked for has gone its ways.
  settled: () => new Promise((done) => setTimeout(done)),
};
Object.defineProperty(Navigator.prototype, "clipboard", { configurable: true, value: { writeText: async (text) => void CLIPS.take(text) } });
Document.prototype.execCommand = () => CLIPS.take(document.activeElement.value.slice(document.activeElement.selectionStart, document.activeElement.selectionEnd));

// Adds the test `name`, to run in each of `rooms`.
function test(name, rooms, run) {
  for (const room of rooms) Tests.all.test.push({ name, room, run });
}

// Fails unless `got` and `want` hold the same.
function same(got, want, what = "it") {
  const [a, b] = [JSON.stringify(got), JSON.stringify(want)];
  if (a !== b) throw new Error(`${what} is ${a}, not ${b}`);
}

// Fails unless `right`.
function holds(right, what) {
  if (!right) throw new Error(what);
}

// A clock that stands until a test moves it. What waits for a frame or a time runs when its time comes.
class TestClock {
  constructor() {
    this.time = 0;
    this.waiting = [];
  }

  now() {
    return this.time;
  }

  after(ms, run) {
    this.waiting.push({ at: this.time + ms, run });
  }

  frame(run) {
    this.after(TestClock.FRAME, run);
  }

  // Moves on by `ms`, frame by frame, and runs what comes due.
  tick(ms) {
    const end = this.time + ms;
    for (;;) {
      const due = this.waiting.filter((one) => one.at <= end).sort((a, b) => a.at - b.at)[0];
      if (!due) break;
      this.waiting.splice(this.waiting.indexOf(due), 1);
      this.time = Math.max(this.time, due.at);
      due.run(this.time);
    }
    this.time = end;
  }
}
TestClock.FRAME = 16;
