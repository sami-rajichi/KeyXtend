// The addresses, the ribbon, the languages, the lamp, the sound, the cards and the plain text.

test("an address names a language, a page of it, or nothing that is there", ["wide"], () => {
  const langs = ["en", "fr", "ar"];
  same(readAddress("#fr-mouse", langs), { lang: "fr", name: "mouse" });
  same(readAddress("#en-mouse-menu", langs), { lang: "en", name: "mouse-menu" });
  same(readAddress("#ar", langs), { lang: "ar", name: null });
  for (const text of ["", null, "#", "#de", "#en-nowhere", "#en-card-windows", "#en-mouse-2"]) same(readAddress(text, langs), null, String(text));
});

test("an address opens the book at its page", EVERY, async () => {
  for (const [at, page] of [["#en-voice", "voice"], ["#ar-look", "look"], ["#fr-contents", "contents"]]) {
    const { view } = await opened({ at });
    same([view().kind, lying().includes(page), document.documentElement.lang], ["open", true, at.slice(1, 3)]);
  }
});

test("the address follows the reader, and a link is a step the browser can go back", ["wide"], async () => {
  const { address, rest } = await opened({ at: "#en-contents" });
  pressKey("PageDown");
  rest();
  same([address.now, address.steps], ["#en-start", 0]);
  pressKey("PageUp");
  rest();
  clickOn('.contents a[href="#en-type"]');
  rest();
  same([address.now, address.steps], ["#en-type", 1]);
  Book.follow("#fr-voice");
  rest();
  same([address.now, address.steps, lying().includes("voice"), Book.reader.wishes.lang], ["#fr-voice", 1, true, "fr"]);
  Book.follow("#en-nowhere");
  same(lying().includes("voice"), true, "a wrong address moves nothing");
});

test("the ribbon keeps the last place for the next visit", BOTH, async () => {
  const first = await opened({ at: "#fr-contents" });
  pressKey("PageDown");
  pressKey("PageDown");
  first.rest();
  const place = Book.reader.machine.at;
  const again = await opened({ store: first.store });
  same([again.view(), Book.reader.wishes.lang], [{ kind: "closed" }, "en"]);
  pressKey("Enter");
  again.rest();
  same(again.view(), { kind: "open", at: place });
});

test("without a place to remember, the book works all the same", ["wide"], async () => {
  const refuse = () => {
    throw new DOMException("no", "SecurityError");
  };
  const { rest, view } = await opened({ store: { getItem: refuse, setItem: refuse } });
  pressKey("Enter");
  rest();
  pressKey("PageDown");
  rest();
  same(view(), { kind: "open", at: 2 });
  const ribbon = new Ribbon(refuse);
  ribbon.set("#en-mouse");
  same(ribbon.get(), "#en-mouse");
});

test("another language keeps the place, and Arabic lies the other way round", EVERY, async () => {
  const { view, address } = await opened({ at: "#en-mouse" });
  document.querySelector('nav a[lang="ar"]').click();
  same([view().kind, lying().includes("mouse"), Book.reader.scene.rtl, address.now], ["open", true, true, "#ar-mouse"]);
  const [page, fold] = [document.querySelector('.now [data-page="mouse"]').getBoundingClientRect(), Book.reader.scene.layout.fold * Book.reader.scene.room.u];
  const start = Book.reader.scene.places[view().at].start.names.includes("mouse");
  holds(start ? page.left > fold - 1 : page.right < fold + 1, "the page lies on the wrong side");
  document.querySelector('nav a[lang="fr"]').click();
  same([lying().includes("mouse"), Book.reader.scene.rtl, document.title], [true, false, document.getElementById("fr").dataset.title]);
});

test("the lamp follows the system until the reader uses its key", ["wide"], async () => {
  await opened({ at: "#en-mouse" });
  Book.own = false;
  Book.dusk(true);
  same(Book.reader.wishes.evening, true);
  document.querySelector(".now [data-key=lamp]").click();
  same([Book.reader.wishes.evening, document.body.classList.contains("evening")], [false, false]);
  same(document.querySelector(".now [data-key=lamp]").getAttribute("aria-pressed"), "false");
  Book.dusk(true);
  same(Book.reader.wishes.evening, false);
});

test("the sound is off until its key is pressed, and it is made of samples alone", ["wide"], async () => {
  await opened({ at: "#en-mouse" });
  const key = document.querySelector(".now [data-key=sound]");
  same([Book.reader.sound.on, key.getAttribute("aria-pressed")], [false, "false"]);
  const [played, stopped] = [[], []];
  Book.reader.sound = new BookSound(() => ({
    sampleRate: 8000, currentTime: 1, destination: {}, createBuffer: () => ({ copyToChannel() {} }), createGain: () => ({ gain: {}, connect() {} }),
    createBufferSource() {
      let at = 0;
      return { connect() {}, start: (when) => played.push((at = when)), stop: () => stopped.push(at) };
    },
  }));
  pressKey("PageDown");
  same(played, []);
  key.click();
  same([key.getAttribute("aria-pressed"), played.splice(0)], ["true", [1]], "the key, and its own sound");
  Book.reader.go("about");
  same([played.length, played[0], played.every((at, n) => n === 0 || at > played[n - 1])], [TIMES.leaves, 1, true]);
  // The next move ends the jump, and with it the leaves that have not been heard yet.
  const later = played.slice(1);
  Book.reader.go("start");
  same(stopped, later);
  for (const kind of ["leaf", "cover"]) {
    const samples = rustle(8000, PAPER_SOUND[kind]);
    holds(samples.every((v) => Math.abs(v) < 0.5) && samples.some((v) => Math.abs(v) > 0.01), `${kind} is too loud or silent`);
    holds(Math.abs(samples[0]) + Math.abs(samples.at(-1)) < 0.01, `${kind} begins or ends with a click`);
  }
});

test("each big key lays its card on the desk and takes it away again", EVERY, async () => {
  for (const at of ["#en", "#ar-mouse"]) {
    await opened({ at });
    for (const id of ["windows", "linux"]) {
      const key = clickOn(`[data-key=${id}]`);
      const card = document.querySelector(`.now [data-card=${id}]`);
      const box = card.getBoundingClientRect();
      same([card.hidden, document.activeElement === card, key.getAttribute("aria-expanded")], [false, true, "true"]);
      holds(box.left >= 0 && box.top >= 0 && box.right <= innerWidth && box.bottom <= innerHeight, `the card lies at ${JSON.stringify(box)}`);
      holds(card.scrollHeight <= card.clientHeight && card.scrollWidth <= card.clientWidth, `the card's words need ${card.scrollHeight} of ${card.clientHeight}`);
      clickOn(`[data-card=${id}] button`);
      same([card.hidden, document.activeElement === key], [true, true]);
    }
    clickOn("[data-key=windows]");
    pressKey("Escape");
    same(document.querySelector(".now [data-card=windows]").hidden, true);
  }
});

test("the plain text shows all there is to read, and brings the reader back", BOTH, async () => {
  const { address, view } = await opened({ at: "#en-voice" });
  const at = view();
  clickOn("[data-key=plain]");
  const pages = [...document.querySelectorAll("#en [data-page]:not([data-page=contents])")];
  holds(pages.every((page) => page.checkVisibility()), "a page is hidden");
  same([document.querySelectorAll("canvas.ground, canvas.stage, canvas.plate").length, document.activeElement.dataset.page], [0, "voice"]);
  same(document.querySelector("#en [data-key=lamp]").checkVisibility(), false, "a key that does nothing here");
  document.querySelector("#en [data-do=book]").click();
  same(Book.reader.machine.view(0), at);
  document.querySelector(".now [data-key=plain]").click();
  address.now = "#fr-look";
  pressKey("Escape");
  same([lying().includes("look"), Book.reader.wishes.lang], [true, "fr"]);
});

test("the window's own address leads the book, and the book leads it", ["wide"], async () => {
  await opened();
  Book.start({ lang: "en", evening: false, still: true });
  const changed = new Promise((done) => addEventListener("hashchange", done, { once: true }));
  location.hash = "#fr-mouse";
  await changed;
  await atRest();
  same([lying().includes("mouse"), Book.reader.wishes.lang], [true, "fr"]);
  pressKey("PageDown");
  await atRest();
  same(location.hash, `#fr-${nameAt(Book.reader.scene.places, Book.reader.machine.at)}`);
  holds(!location.hash.endsWith("-mouse"), "the address stayed");
  history.replaceState(null, "", location.pathname);
  localStorage.removeItem(RIBBON);
});
