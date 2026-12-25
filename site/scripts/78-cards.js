// The small printed cards of the two big keys. One lies on the desk at a time, beside its key's plate.

// How wide it is in each kind of window, where a low one has it in two columns, how far it keeps from the plate and from
// the window's edge, and its sign's size. It is as high as its text.
const CARD = { wide: { wide: 384, upright: 400, low: 660 }, gap: 10, edge: 12, sign: 26 };

class Cards {
  constructor(scene) {
    this.scene = scene;
    this.open = null;
    for (const card of scene.article.querySelectorAll(".card")) greet(card);
  }

  find(id) {
    return this.scene.article.querySelector(`[data-card="${id}"]`);
  }

  // Lays the card of `id` on the desk, or takes it away again.
  turn(id) {
    if (this.open === id) return this.away(true);
    this.away(false);
    this.open = id;
    const card = this.find(id);
    card.hidden = false;
    this.sign(card, id);
    for (const key of card.querySelectorAll("[data-do=copy]")) letGo(key);
    this.lay();
    card.tabIndex = -1;
    card.focus({ preventScroll: true });
    this.mark(id, true);
  }

  // Lays the open card where it belongs, as high as its text is now.
  lay() {
    if (!this.open) return;
    const { keys, room } = this.scene;
    const card = this.find(this.open);
    keys.place(card, this.spot(0));
    card.style.height = "auto";
    keys.place(card, this.spot(card.offsetHeight / room.u));
  }

  // Over the plate of the two big keys, inside the window; the card is `high`.
  spot(high) {
    const { layout, room, rtl, shut } = this.scene;
    const { gap, edge } = CARD;
    const wide = CARD.wide[room.shape];
    const [x, y] = layout.plates[shut ? "closed" : "open"].systems;
    const plate = this.scene.keys.sizes.systems;
    const beside = room.shape === "low";
    let left = beside ? (rtl ? x + plate.wide + gap : x - wide - gap) : x + (plate.wide - wide) / 2;
    // Beside the closed book there is room for it on the desk.
    if (shut && room.shape === "wide") left = rtl ? Math.min(left, layout.closed.x - gap - wide) : Math.max(left, layout.closed.x + closedSize()[0] + gap);
    const top = beside ? y : y - high - gap;
    return { x: clamp(left, edge, room.wide - wide - edge), y: clamp(top, edge, room.high - high - edge), wide, high };
  }

  // Prints the system's sign beside its name.
  sign(card, id) {
    const { look, room } = this.scene;
    card.querySelector("canvas")?.remove();
    const ink = getComputedStyle(card).color;
    card.querySelector(".head").append(seenOnly(signOf(look, id, Math.round(CARD.sign * room.s), ink)));
  }

  mark(id, open) {
    this.scene.keys.buttons.find((button) => button.dataset.key === id).setAttribute("aria-expanded", open);
  }

  // Puts the card away; its key gets the focus `back` when the reader asked for it.
  away(back) {
    const { open } = this;
    if (!open) return false;
    this.open = null;
    this.find(open).hidden = true;
    this.mark(open, false);
    if (back) this.scene.keys.buttons.find((button) => button.dataset.key === open).focus({ preventScroll: true });
    return true;
  }
}
