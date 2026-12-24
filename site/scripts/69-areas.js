// Where a click on the book turns it: the closed book, the two halves of the open one, and the notches.

const AREAS = {
  // Where a page lies alone, the share of its width that leads back; the rest leads on.
  back: 0.5,
  // How wide a notch's own area is; in a small window it is larger than what is drawn.
  notch: 50,
};

class Areas {
  constructor(scene) {
    this.scene = scene;
    const { article, keys } = scene;
    Object.assign(this, keys.areas);
    this.holder = make("notches");
    this.holder.setAttribute("aria-hidden", "true");
    article.append(this.holder);
    this.fix();
  }

  // Sets the places that stay the same.
  fix() {
    const { layout, room, rtl, keys } = this.scene;
    const { page } = LOOK;
    const [wide, high] = closedSize();
    keys.place(this.open, { ...layout.closed, y: layout.closed.y - closedHigh() * LOOK.lean, wide, high: high + closedHigh() * LOOK.lean });
    // A half goes from one distance from the fold to another, on the window's left or right.
    const half = (left, from, to) => ({ x: layout.fold + (left ? -to : from), y: layout.top, wide: to - from, high: page.high });
    const edge = page.wide + LOOK.square;
    const middle = room.single ? page.wide * AREAS.back : 0;
    keys.place(this.next, half(rtl, middle, edge));
    keys.place(this.back, room.single ? half(rtl, 0, middle) : half(!rtl, 0, edge));
  }

  // Shows the way back to the page with this number, for a reader who followed a name to its lesson; none without one.
  wayBack(number) {
    const way = this.return;
    way.hidden = number === null;
    way.querySelector("span").textContent = number ?? "";
  }

  // Shows what can be clicked when the book rests as `view` says: closed, or open at a place.
  show(view) {
    const shut = view.kind === "closed";
    this.open.hidden = !shut;
    this.back.hidden = shut;
    // While the book is closed nobody asks yet how many places it has.
    this.next.hidden = shut || view.at === this.scene.places.length - 1;
    this.notches(shut ? null : view.at);
  }

  // The notches seen at place `n`, as ways to their sections. The contents have the same ways for the keyboard and for a
  // screen reader.
  notches(n) {
    if (this.at === n) return;
    this.at = n;
    this.holder.replaceChildren(...(n === null ? [] : this.links(n)));
  }

  links(n) {
    const { places, look, evening, layout, pages, keys, article } = this.scene;
    const { high } = LOOK.notch;
    const { wide } = LOOK.page;
    const cuts = cutsAt(places, n, look, evening);
    return ["start", "end"].flatMap((side) => cuts[side].map(({ id, y }) => {
      const link = make("", "a");
      link.href = `#${article.id}-${id}`;
      link.tabIndex = -1;
      link.title = pages.all[id].querySelector("h2").textContent;
      const x = pages.left(side) ? layout.fold - wide - LOOK.square : layout.fold + wide + LOOK.square - AREAS.notch;
      keys.reach(link, { x, y: layout.top + y - high / 2, wide: AREAS.notch, high });
      return link;
    }));
  }

  remove() {
    this.holder.remove();
  }
}
