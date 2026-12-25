// The reader's hand: every click and every key, and what the window and the system ask for.

// The move a key asks for. In a book that opens to the right the arrows go the other way.
function keyMove(key, rtl) {
  const [right, left] = rtl ? ["back", "next"] : ["next", "back"];
  const moves = {
    ArrowRight: right, ArrowLeft: left, ArrowDown: "next", ArrowUp: "back", PageDown: "next", PageUp: "back", Home: "first", End: "last", Enter: "next", Escape: "close",
  };
  return moves[key] ?? null;
}

// What a click on a half of the open book does.
const TURNS = ["next", "back"];
// What leads from the reading page to the book: to where one left it, or to the page of a card.
const WAYS_BACK = ["book", "here"];

class Hand {
  // How long a window must keep its size before the book is drawn for it, in milliseconds.
  static WAIT = 120;

  constructor(book) {
    this.book = book;
    this.heard = [];
    const on = (target, kind, run) => {
      const safe = safely(run);
      target.addEventListener(kind, safe);
      this.heard.push(() => target.removeEventListener(kind, safe));
    };
    on(document, "click", (event) => this.click(event));
    on(document, "keydown", (event) => this.key(event));
    on(window, "hashchange", () => book.follow(ADDRESS.get()));
    on(window, "resize", () => this.resized());
    // Paper gets all pages of the language at hand.
    on(window, "beforeprint", () => shotsIn(document.querySelector("article.now")));
    on(SYSTEM_LAMP, "change", ({ matches }) => book.dusk(matches));
    on(matchMedia("(prefers-reduced-motion: reduce)"), "change", ({ matches }) => book.still(matches));
  }

  click(event) {
    const { book } = this;
    const what = event.target.closest?.("a, button");
    if (book.plain) {
      if (what) book.reader?.sound.press(what);
      if (WAYS_BACK.includes(what?.dataset.do)) book.lift(what.value);
      return;
    }
    // A click beside a card puts it away, and turns no page.
    const shut = !event.target.closest?.(".card, [aria-haspopup]") && book.reader.scene.cards.away(false);
    if (shut && TURNS.includes(what?.dataset.do)) return;
    if (!what || event.ctrlKey || event.metaKey || event.shiftKey) return;
    const { do: deed, key } = what.dataset;
    // The key of the sound itself is heard once it is on.
    if (key !== "sound") book.reader.sound.press(what);
    const to = what.matches("a") ? readAddress(what.getAttribute("href"), book.langs) : null;
    if (to) {
      event.preventDefault();
      if (what.closest(".card")) this.leaveCard(to.name);
      else if (what.matches(".way")) book.reader.follow(to.name, what.closest("[data-page]").dataset.page);
      else if (to.name) book.reader.go(to.name);
      else book.speak(to.lang);
    } else if (deed) this.deed(deed, what);
    else if (key) this.press(key);
    if (key === "sound") book.reader.sound.press(what);
  }

  // Goes from a card to the page `name`.
  leaveCard(name) {
    const { reader } = this.book;
    reader.scene.cards.away(false);
    reader.go(name);
  }

  deed(deed, what) {
    const { book } = this;
    if (deed === "return") book.reader.back();
    else if (deed === "away") book.reader.scene.cards.away(true);
    else if (deed === "copy") this.copy(what);
    else if (deed === "whole") this.whole(what);
    else if (deed === "note") book.reader.learnt();
    else if (book.reader.ask(deed) && TURNS.includes(deed)) book.reader.learnt();
  }

  // What is told after a copy may need a higher card.
  copy(key) {
    const { reader } = this.book;
    return copyBy(key, reader.clock).then(() => reader.scene?.cards.lay()).catch(this.book.fail);
  }

  // Goes to the text, where one can mark the command that `key` stands for, with the whole of it before the reader's eyes.
  whole(key) {
    const { book } = this;
    const { textContent: words } = partsOfCopy(key).box.querySelector("code");
    book.read(key.dataset.to);
    const all = [...book.reading.article.querySelectorAll(".offer code")];
    all.find((one) => one.textContent === words)?.scrollIntoView({ block: "center" });
  }

  press(key) {
    const { book } = this;
    if (key === "lamp") book.lamp();
    else if (key === "sound") book.sounds();
    else if (key === "plain") book.read();
    else book.reader.scene.cards.turn(key);
  }

  key(event) {
    const { book } = this;
    if (event.ctrlKey || event.altKey || event.metaKey || event.defaultPrevented) return;
    if (book.plain) {
      if (event.key === "Escape" && !book.reading.away()) book.lift();
      return;
    }
    const { scene } = book.reader;
    if (event.key === "Escape" && scene.cards.away(true)) return;
    // Enter first belongs to what has the focus.
    if (event.key === "Enter" && event.target.closest?.("a, button")) return;
    const move = keyMove(event.key, scene.rtl);
    if (!move) return;
    event.preventDefault();
    scene.cards.away(false);
    book.reader.ask(move);
  }

  resized() {
    clearTimeout(this.timer);
    this.timer = setTimeout(safely(() => this.book.fit()), Hand.WAIT);
  }

  leave() {
    clearTimeout(this.timer);
    for (const end of this.heard) end();
  }
}
