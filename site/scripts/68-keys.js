// The keys on the desk: the pages' own links and buttons, each with its cap's picture, on the two plates; and the places
// on the book that a click turns.

// The least one can click, in pixels, from its one place in the style.
const TARGET = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--target"));

class Keys {
  constructor(scene) {
    this.scene = scene;
    const { article } = scene;
    this.links = [...document.querySelectorAll("nav a[data-cap]")];
    this.buttons = [...article.querySelectorAll(".keys [data-key]")];
    this.sizes = {};
    this.areas = Object.fromEntries([...article.querySelectorAll(".keys [data-do]")].map((one) => [one.dataset.do, one]));
    this.plates = {};
    article.querySelector(".keys").hidden = false;
  }

  // What each cap shows and how large the plates are.
  rows() {
    const { look, room, evening, lang, sound, rtl } = this.scene;
    const names = Object.fromEntries([
      ...this.links.map((link) => [link.lang, link.dataset.cap]),
      ...this.buttons.map((button) => [button.dataset.key, button.dataset.word ?? button.textContent.trim()]),
    ]);
    return padRows(look, { room, evening, on: lang, sound, names, rtl, own: systemOf(navigator) });
  }

  // Draws both plates and gives each cap to its element, with what is on said to those who listen.
  draw(rows) {
    const { layout, look, evening, lang, sound } = this.scene;
    const own = systemOf(navigator);
    for (const link of this.links) {
      if (link.lang === lang) link.setAttribute("aria-current", "true");
      else link.removeAttribute("aria-current");
    }
    for (const button of this.buttons) {
      const { key } = button.dataset;
      if (key === "lamp" || key === "sound") button.setAttribute("aria-pressed", key === "lamp" ? evening : sound);
      button.title = button.textContent.trim();
      // Those who listen hear that it is their own.
      if (key === own) button.setAttribute("aria-describedby", `${lang}-own-${key}`);
      else button.removeAttribute("aria-describedby");
    }
    const plate = look.dolch[evening ? "dark" : "light"].plate;
    for (const [name, list] of Object.entries(rows)) this.pad(name, list, plate, layout.plates.closed[name]);
    this.at(0);
  }

  pad(name, rows, plate, [x, y]) {
    const { look, room, evening } = this.scene;
    const { around, lean } = LOOK;
    const glow = glowAt(x - around.left, y - around.top, evening);
    const made = whole(padOf(rows, plate, look, room.s, { evening, glow }));
    const up = PLATE.high * lean;
    const under = seenOnly(canvasOf(made.plate.width, made.plate.height), "plate");
    const pen = under.getContext("2d");
    laySoft(pen, made.shade, 0, Math.round(up * room.s));
    pen.drawImage(made.plate, 0, 0);
    this.place(under, { x: x - around.left, y: y - around.top - up, wide: under.width / room.s, high: under.height / room.s });
    this.plates[name]?.under.remove();
    document.body.append(under);
    this.plates[name] = { under, caps: made.caps.map((cap) => this.cap(cap, x, y)) };
  }

  // Lays the cap on its link or button, whose own box is the cap's foot moved up to what one sees of it.
  cap({ key, x, y, picture }, left, top) {
    const { room } = this.scene;
    const element = this.links.find((link) => link.lang === key.id) ?? this.buttons.find((button) => button.dataset.key === key.id);
    const rise = (PLATE.high + 3) * LOOK.lean;
    const up = rise + capRise() / 2;
    const [beside, over] = this.reach(element, { x: left + x, y: top + y - up, wide: key.w, high: key.h });
    const { u } = room;
    const { style } = picture;
    style.left = `${(beside - CAP.room) * u}px`;
    style.top = `${(over + up - rise - capRise() - CAP.room) * u}px`;
    style.width = `${(picture.width / room.s) * u}px`;
    style.height = `${(picture.height / room.s) * u}px`;
    element.querySelector("canvas")?.remove();
    element.append(seenOnly(picture));
    return element;
  }

  // Sets the box of `element`, in units of the room.
  place({ style }, { x, y, wide, high }) {
    const { u } = this.scene.room;
    [style.left, style.top, style.width, style.height] = [x, y, wide, high].map((v) => `${v * u}px`);
  }

  // Sets it around `box`, at least as large as one must be able to click. Gives how far it reaches past the box at each
  // side, and over and under it.
  reach(element, box) {
    const least = TARGET / this.scene.room.u;
    const [x, y] = [box.wide, box.high].map((size) => Math.max(0, least - size) / 2);
    this.place(element, { x: box.x - x, y: box.y - y, wide: box.wide + 2 * x, high: box.high + 2 * y });
    return [x, y];
  }

  // Moves the plates aside, `share` of the way from the closed book to beside the open one.
  at(share) {
    if (this.share === share) return;
    this.share = share;
    const { closed, open } = this.scene.layout.plates;
    const { u } = this.scene.room;
    for (const [name, { under, caps }] of Object.entries(this.plates)) {
      const [x, y] = [0, 1].map((n) => (open[name][n] - closed[name][n]) * share * u);
      const move = share === 0 || (x === 0 && y === 0) ? "" : `translate(${x}px, ${y}px)`;
      for (const one of [under, ...caps]) one.style.transform = move;
    }
  }

  // Lets go of all that was put on the page.
  remove() {
    for (const { under, caps } of Object.values(this.plates)) {
      under.remove();
      for (const cap of caps) cap.querySelector("canvas")?.remove();
    }
  }
}
