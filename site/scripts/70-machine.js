// Where the book is: closed, opening, open at a spread, turning leaves, or closing. It knows no page and no clock: whoever
// asks gives the time, so it can be tested alone.

class Machine {
  // A book of `count` spreads. `times` says how long each move takes, and how many leaves a far jump turns at most.
  constructor(count, times) {
    this.times = times;
    this.lies(() => ({ count, at: 0 }));
    this.closed = true;
    // The moves under way, one after the other, each with its start and its time.
    this.moves = [];
    // The reader wants less motion.
    this.still = false;
  }

  // Lays another book there: `where` gives its `count` of spreads and the one `at` which it lies open, or opens at again;
  // 0 are the endpapers. It is asked once somebody wants to know, as that may take a while.
  lies(where) {
    this.where = where;
    this.known = null;
  }

  get book() {
    this.known ??= this.where();
    return this.known;
  }

  get count() {
    return this.book.count;
  }

  get at() {
    return this.book.at;
  }

  set at(n) {
    this.book.at = n;
  }

  // Asks for "open", "close", "next", "back", "first", "last" or `{ to }`, and says whether there is anything to do. What
  // moves is finished at once first.
  ask(move, now) {
    this.finish();
    const to = this.aim(move);
    if (to === null) return false;
    if (move === "close" || to < 0) this.close(now);
    else if (this.closed) this.open(to, now);
    else this.turn(to, now);
    if (this.still) this.finish();
    return true;
  }

  // The spread `move` leads to, -1 before the first, or null when it leads nowhere.
  aim(move) {
    const last = this.count - 1;
    if (move === "close") return this.closed ? null : this.at;
    if (this.closed && typeof move === "string") return this.at;
    if (move === "open") return null;
    const to = { next: this.at + 1, back: this.at - 1, first: Math.min(1, last), last }[move] ?? clamp(move.to, 0, last);
    return to > last || (to === this.at && !this.closed) ? null : to;
  }

  // Opens at `to`; at the endpapers it turns their leaf too.
  open(to, now) {
    this.moves = [{ kind: "opening", to, start: now, time: this.times.open }];
    this.closed = false;
    this.at = to;
    if (to === 0 && this.count > 1) this.turn(1, now + this.times.open);
  }

  close(now) {
    this.moves = [{ kind: "closing", from: this.at, start: now, time: this.times.close }];
    this.closed = true;
  }

  // Turns the leaves from here to `to`.
  turn(to, now) {
    const from = this.at;
    const sheets = leavesOf(from, to, this.times.leaves);
    const time = Math.min(this.times.turn, this.times.jump / sheets.length);
    const forward = to > from;
    sheets.forEach((sheet, n) => {
      const last = n === sheets.length - 1;
      // Behind the leaf lies the back of the leaf before it, and before it the front of the one that follows.
      const [before, after] = [n === 0 ? null : sheets[n - 1], last ? null : sheets[n + 1]];
      const left = forward ? (before === null ? from : before + 1) : last ? to : after + 1;
      const right = forward ? (last ? to : after) : before === null ? from : before;
      this.moves.push({ kind: "turning", from, to, sheet, forward, left, right, last, start: now + n * time, time });
    });
    this.at = to;
  }

  finish() {
    this.moves = [];
  }

  // Begins all moves `ms` later, for the time it took to make them ready.
  shift(ms) {
    for (const move of this.moves) move.start += ms;
  }

  // Lets go of the moves that are over at `now`, and gives what is seen then.
  tick(now) {
    this.moves = this.moves.filter((move) => now < move.start + move.time);
    return this.view(now);
  }

  // What is seen at `now`: the kind of move with its share done, or where the book rests.
  view(now) {
    const move = this.moves.find((one) => now < one.start + one.time);
    if (!move) return this.closed ? { kind: "closed" } : { kind: "open", at: this.at };
    const { kind, start, time, ...rest } = move;
    const t = Math.max(0, now - start) / time;
    if (kind !== "turning") return { kind, ...rest, t };
    const { from, to, ...leaf } = rest;
    return { kind, from, to, t, ...leaf };
  }
}

// The sheets that turn on the way from spread `from` to `to`, `most` at most: the first and the last are the true ones, so
// the way starts at the page the reader sees and ends at the one they asked for. Sheet n lies between spreads n and n + 1.
function leavesOf(from, to, most) {
  const count = Math.min(Math.abs(to - from), most);
  const [first, last] = to > from ? [from, to - 1] : [from - 1, to];
  return Array.from({ length: count }, (_, n) => Math.round(first + ((last - first) * n) / Math.max(1, count - 1)));
}
