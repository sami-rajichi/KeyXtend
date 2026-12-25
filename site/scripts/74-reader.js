// The book as its reader has it: the machine says where it is, the scene draws it, and this keeps both together.

// How long the moves take, in milliseconds: opening and closing, one leaf, and a far jump, which turns at most `leaves`.
const TIMES = {
  open: 900,
  close: 800,
  turn: 700,
  jump: 1200,
  leaves: 5,
  // How much of the work for a move may be taken from its own time, so that it is under way at its first picture.
  early: 48,
  // The errands between moves: how long one piece may take, and the rest after it.
  slice: 7,
  rest: 5,
  // A turn of at least so many pictures that take longer than this asks for less points in the next one.
  slow: 24,
  least: 10,
};

class Reader {
  // `wishes` are the language, the lamp, the sound, less motion and the note about turning; `at` names the page the book
  // lies open at, if any, and `last` the one it was left at.
  constructor(look, wishes, { clock, ribbon, address, sound }, { at = null, last = null } = {}) {
    Object.assign(this, { look, wishes, clock, ribbon, address, sound });
    this.errands = new Errands(clock, TIMES);
    this.turns = false;
    this.scene = new Scene(look, wishes);
    this.machine = new Machine(0, TIMES);
    this.machine.still = wishes.still;
    this.machine.closed = at === null;
    this.place(at ?? last);
    // The page the reader is on, the one the next focus goes to, and whether the next address is a step of its own.
    this.page = at ?? last;
    this.wants = null;
    this.step = false;
    // Where the reader followed a name to its lesson, the last one last: each is a page and its part.
    this.trail = [];
    this.rest(this.machine.view(clock.now()));
    if (at !== null) this.scene.pages.focus(at);
  }

  // Tells the machine where the scene's book lies: at the page `name`, or its `part`.
  place(name, part = 0) {
    const { scene } = this;
    this.put = { name, part };
    this.machine.lies(() => ({ count: scene.places.length, at: placeOf(scene.places, name, part) }));
  }

  // The page the reader is on and which part of it: the one last asked for if it lies open, else the first that does.
  here() {
    // As long as nobody asked where that is, it is where the book was put.
    if (!this.machine.known) return this.put;
    const { places } = this.scene;
    const { at } = this.machine;
    const asked = [places[at].start, places[at].end].some(({ names }) => names.includes(this.page));
    return { name: asked ? this.page : nameAt(places, at), part: partAt(places, at) };
  }

  // The reader has turned a page by hand, or read the note about it: so it goes, and stays away until the next visit.
  learnt() {
    if (!this.wishes.note) return;
    this.wishes.note = false;
    this.scene.note.away();
  }

  // Follows a name in the text of the page `from` to its lesson, and remembers the place, unless the lesson lies open too.
  follow(name, from = this.here().name) {
    const there = !this.machine.closed && placeOf(this.scene.places, name, 0) === this.machine.at;
    this.go(name, true, { trail: there ? this.trail : [...this.trail, { ...this.here(), name: from }] });
  }

  // Goes back to where the reader followed the last one.
  back() {
    const [{ name, part }] = this.trail.slice(-1);
    this.go(name, false, { part, trail: this.trail.slice(0, -1) });
  }

  // Goes to the page `name`, or to its `part`; as a `step` of its own the browser's way back undoes it. Any other way than
  // a name in a text ends the `trail`.
  go(name, step = true, { part = 0, trail = [] } = {}) {
    this.trail = trail;
    const to = placeOf(this.scene.places, name, part);
    if (this.ask({ to }, name, step)) return;
    Object.assign(this, { wants: name, step });
    // A move that led there already ends at the next picture, and the reader arrives with it.
    if (!this.moved) this.arrive(this.machine.view(this.clock.now()));
  }

  // Asks for a move, and says whether there is one; `name` is the page it is for, if it is for one. What it needs is made
  // ready first; its time begins after that.
  ask(move, name = null, step = false) {
    const { clock, machine, errands, scene } = this;
    const from = clock.now();
    if (!machine.ask(move, from)) return false;
    scene.areas.wayBack(null);
    Object.assign(this, { wants: name, step });
    errands.clear();
    const [first, ...later] = machine.moves;
    for (const work of first ? scene.needs(first) : []) whole(work);
    dropBegun(scene.shelf.bedName(machine.at));
    for (const one of later) for (const work of scene.needs(one, false)) errands.ask(work);
    // The picture of the place it goes to, if another stands in for it.
    if (first && !machine.closed) errands.ask(scene.shelf.bed(machine.at));
    machine.shift(Math.max(0, clock.now() - from - TIMES.early));
    this.pictures = { count: 0, from: clock.now(), leaf: machine.moves[0]?.kind === "turning" };
    this.sound.play(machine.moves);
    this.moved = true;
    this.draw();
    return true;
  }

  // Draws frame by frame until nothing moves.
  draw() {
    if (this.turns) return;
    this.turns = true;
    this.clock.frame((now) => {
      this.turns = false;
      if (!this.scene) return;
      const view = this.machine.tick(now);
      if (view.kind === "closed" || view.kind === "open") {
        this.sound.hush();
        this.pace();
        this.rest(view);
        return;
      }
      this.scene.show(view);
      this.pictures.count += 1;
      this.draw();
    });
  }

  // Draws the next leaves with less points when this one was slow.
  pace() {
    const { count, from, leaf } = this.pictures;
    const { shelf } = this.scene;
    if (!leaf || count < TIMES.least || (this.clock.now() - from) / count < TIMES.slow) return;
    if (shelf.setPace(shelf.pace + 1)) this.wishes.pace = shelf.pace;
  }

  // The book lies still.
  rest(view) {
    const { scene, machine } = this;
    scene.show(view);
    scene.areas.show(view);
    this.showWayBack(view);
    if (this.moved) this.arrive(view);
    tidyStock("draft", 0);
    // First what lies there in full, then what the reader may want next.
    if (view.kind === "open") this.errands.ask(scene.shelf.bed(view.at), () => this.settle());
    this.errands.ask(scene.ahead(view, machine), () => this.settle());
  }

  // Shows the way back until it is used, or the reader comes to that page again or closes the book.
  showWayBack({ kind, at }) {
    const { scene } = this;
    if (kind === "closed") this.trail = [];
    const [last] = this.trail.slice(-1);
    if (last && placeOf(scene.places, last.name, last.part) === at) this.trail.pop();
    const [now] = this.trail.slice(-1);
    scene.areas.wayBack(now ? numberOf(scene.places, now.name, now.part) : null);
  }

  // After a move the address, the ribbon and the focus follow the reader.
  arrive(view) {
    this.note(view);
    this.hold(view);
  }

  // Notes the page the reader is on now, in the address and with the ribbon.
  note(view) {
    const { scene } = this;
    const open = view.kind === "open";
    if (open) this.page = this.wants ?? nameAt(scene.places, view.at);
    this.tell(open ? this.page : null, this.step);
    Object.assign(this, { wants: null, step: false, moved: false });
  }

  tell(name, step) {
    const text = addressOf(this.wishes.lang, name);
    this.address.set(text, step);
    if (name) this.ribbon.set(text);
  }

  // Gives the focus to the page the reader is on, or to what opens or turns the book where no page has a name.
  hold(view) {
    const { pages, keys } = this.scene;
    const open = view.kind === "open";
    if (open && this.page) pages.focus(this.page);
    else keys.areas[open ? "next" : "open"].focus({ preventScroll: true });
  }

  // Ends the move under way where it leads, and says whether there was one.
  land() {
    if (!this.moved) return false;
    this.machine.finish();
    this.sound.hush();
    this.note(this.machine.view(this.clock.now()));
    return true;
  }

  // The errands are done: a rough picture gives way to the true one.
  settle() {
    const view = this.machine.view(this.clock.now());
    if (view.kind === "open" || view.kind === "closed") this.scene.show(view);
  }

  // The same book for another lamp, another language or another window. It stays where it is, or where it was going.
  change(wishes) {
    const { machine } = this;
    const landed = this.land();
    const focus = document.activeElement;
    const { name, part } = this.here();
    const { lang } = this.wishes;
    this.remove();
    this.scene = new Scene(this.look, Object.assign(this.wishes, wishes));
    this.place(name, part);
    if (!machine.closed) whole(this.scene.shelf.bed(machine.at));
    if (this.wishes.lang !== lang) this.tell(machine.closed ? null : this.page, false);
    const view = machine.view(this.clock.now());
    this.rest(view);
    // What had the focus keeps it, unless a move ended here or it is no longer on the page.
    if (landed || (focus !== document.body && document.activeElement !== focus)) this.hold(view);
  }

  // Takes the book off the page.
  remove() {
    if (!this.scene) return;
    this.machine.finish();
    this.errands.clear();
    dropBegun();
    this.scene.remove();
    this.scene = null;
  }
}
