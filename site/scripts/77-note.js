// The note about turning the pages: where it lies, and when it goes. It is for the eye alone, as the two halves of the
// book have names for those who listen.

// Where its middle is in a small window, in units from the spine and the head: on the closed book's cover, and on the
// first page after it, as there is no wood free beside the book.
const NOTE_AT = {
  upright: { cover: [232, 643], page: [190, 222] },
  low: { cover: [462, 70], page: [432, 51] },
};

class Note {
  constructor(scene, wanted) {
    this.scene = scene;
    this.element = scene.keys.areas.note;
    this.wanted = wanted;
    this.element.classList.remove("gone");
    this.element.style.transform = "";
    this.element.hidden = true;
    if (wanted) this.draw();
  }

  draw() {
    const { scene, element } = this;
    const { room, look, evening, rtl } = scene;
    const text = room.single ? element.dataset.alone : element.dataset.note;
    this.form = noteForm(room.single ? "low" : "high", { text, rtl, alone: room.single });
    const [x, y] = this.spot("closed");
    const { picture, middle } = whole(notePicture(look, this.form, room.s, { evening, glow: glowAt(x - NOTE.room, y - NOTE.room, evening) }));
    this.middle = middle;
    this.size = { wide: picture.width / room.s, high: picture.height / room.s };
    const { style } = seenOnly(picture);
    [style.left, style.top, style.width, style.height] = this.inBox().map((v) => `${v * room.u}px`);
    element.replaceChildren(picture);
  }

  // What one clicks is the paper with its tape, turned as it lies.
  box() {
    const reach = noteReach(this.form);
    return { x: -reach.wide / 2, y: -(reach.high + noteTape()) / 2, ...reach };
  }

  // The picture's place in that box.
  inBox() {
    const { x, y } = this.box();
    return [-this.middle.x - x, -this.middle.y - y, this.size.wide, this.size.high];
  }

  // The middle of the paper while the book is "closed" or "open".
  spot(state) {
    const { layout, rtl, room, keys } = this.scene;
    if (!room.single) {
      const [x, y] = layout.plates[state].tools;
      return [x + keys.sizes.tools.wide / 2, y / 2];
    }
    const { cover, page } = NOTE_AT[room.shape];
    const [out, down] = state === "closed" ? cover : page;
    if (state === "open") return [layout.fold + (rtl ? -out : out), layout.top + down];
    return [layout.closed.x + (rtl ? closedSize()[0] - out : out), layout.closed.y - closedHigh() * LOOK.lean + down];
  }

  // Lays it where it belongs when the book rests as `view` says; where a page lies alone, only on the first one.
  show({ kind, at }) {
    if (!this.wanted) return;
    const { room, keys } = this.scene;
    const state = kind === "closed" ? "closed" : "open";
    this.element.hidden = room.single && state === "open" && at !== 1;
    const [x, y] = this.spot(room.single ? state : "closed");
    const box = this.box();
    keys.place(this.element, { ...box, x: x + box.x, y: y + box.y });
  }

  // Moves it aside with the plate under it, `share` of the way. Where a page lies alone it waits until the book rests.
  at(share) {
    const { room } = this.scene;
    if (!this.wanted || room.single) return;
    const [[x, y], [toX, toY]] = [this.spot("closed"), this.spot("open")];
    const [across, down] = [toX - x, toY - y].map((v) => v * share * room.u);
    this.element.style.transform = share === 0 ? "" : `translate(${across}px, ${down}px)`;
  }

  // While something moves over the only page there is, the note is not there.
  wait() {
    if (this.scene.room.single) this.element.hidden = true;
  }

  // The reader knows it now.
  away() {
    this.wanted = false;
    this.element.classList.add("gone");
  }

  remove() {
    this.element.hidden = true;
    this.element.replaceChildren();
  }
}
