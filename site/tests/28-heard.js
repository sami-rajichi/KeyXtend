// What a screen reader finds.

test("no id is there twice while a leaf turns, and nothing that moves is read out", ["wide", "phone"], async () => {
  const { clock } = await opened({ at: "#en-start" });
  pressKey("PageDown");
  for (const ms of [100, 300, 200]) {
    clock.tick(ms);
    const ids = [...document.querySelectorAll("[id]")].map((one) => one.id);
    same(ids.length, new Set(ids).size, "the ids");
    holds(!Book.reader.scene.stage.canvas.hidden, "no leaf turns");
  }
  for (const canvas of document.querySelectorAll("canvas")) holds(canvas.closest("[aria-hidden=true]") || canvas.closest("a, button"), `a canvas is read out: ${canvas.className}`);
});

test("after a turn the new page has the focus, and pages that do not lie open are hidden for everyone", BOTH, async () => {
  const { rest, view } = await opened({ at: "#en-start" });
  pressKey("PageDown");
  rest();
  same(document.activeElement.dataset.page, nameAt(Book.reader.scene.places, view().at));
  Book.reader.go("voice");
  rest();
  same(document.activeElement.dataset.page, "voice");
  const { places } = Book.reader.scene;
  const here = places[Book.reader.machine.at];
  same(lying(), [...here.start.names, ...here.end.names]);
  const hidden = [...document.querySelectorAll("[data-page]")].filter((page) => !lying().includes(page.dataset.page) || !page.closest(".now"));
  holds(hidden.every((page) => !page.checkVisibility()), "a page that is not open can be found");
});

test("the opened book is named by its title, not by the small print beside it", BOTH, async () => {
  const { rest } = await opened();
  pressKey("Enter");
  rest();
  same([document.activeElement.dataset.page, Book.reader.page], ["title", "title"]);
});

test("the focus never falls off the page", ["wide", "phone"], async () => {
  const { rest, clock } = await opened({ at: "#en-contents" });
  const heard = (what, page) => same([document.activeElement.dataset.page, document.activeElement.getClientRects().length > 0], [page, true], what);
  // A double click on a way to a section: the second click finds the first one's jump.
  const link = document.querySelector('.contents a[href="#en-copies"]');
  link.click();
  clock.tick(HandClock.FRAME);
  link.click();
  rest();
  heard("after a double click", "copies");
  inWindow(innerWidth - 40, innerHeight - 20, Book.fit);
  rest();
  heard("in a new window size", "copies");
  Book.own = false;
  Book.dusk(!Book.reader.wishes.evening);
  heard("after the system's evening came", "copies");
  // A key the reader pressed keeps it.
  const key = document.querySelector(".now [data-key=lamp]");
  key.focus();
  key.click();
  same(document.activeElement, key, "after the lamp's key");
});

test("each page and each key has one name", EVERY, async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-start` });
    allReady();
    for (const page of document.querySelectorAll(`#${lang} [data-page]:not([data-page=imprint])`)) {
      const by = page.getAttribute("aria-labelledby");
      // A page on which a lesson goes on has the lesson's own name.
      const { page: own, with: first = own } = page.dataset;
      const heading = document.getElementById(by);
      same([document.querySelectorAll(`#${by}`).length, heading.closest("[data-page]").dataset.page], [1, first], own);
    }
    for (const { one, name } of targets().filter((target) => !target.one.closest("[aria-hidden=true]"))) holds(one.textContent.trim() !== "" || one.title !== "", `${name} has no name`);
    holds([...document.querySelectorAll(".now .folio, .now .no, .notches")].every((one) => one.getAttribute("aria-hidden") === "true"), "a page number is read out");
  }
});

// What is said of `one`: the words of another element, its own, or those a picture has.
const saidOf = (one) => [one.getAttribute("aria-label"), document.getElementById(one.getAttribute("aria-labelledby"))?.textContent, one.alt, one.textContent, one.title].find((words) => words?.trim()) ?? "";

test("whatever one can press or follow, and every picture, has a name in each language", ["wide"], async () => {
  await opened();
  for (const lang of Book.langs) {
    const all = [...document.querySelectorAll(`:is(nav, #${lang}) :is(a, button, input, img, svg, section, nav)`)];
    const silent = all.filter((one) => !one.closest("[aria-hidden=true], [role=presentation]") && saidOf(one) === "");
    same([all.length > 500, silent.map((one) => one.outerHTML.slice(0, 120))], [true, []], lang);
  }
});

// The stops of the key Tab in `box`, in its order, each with its place.
const stopsIn = (box) => [...box.querySelectorAll("a[href], button, input")].filter((one) => isSeen(one) && one.tabIndex >= 0).map((one) => ({ one, box: one.getBoundingClientRect() }));

// Fails if a stop of `box` lies over the one before it, and no further on the way one reads.
function inOrder(box, where) {
  const stops = stopsIn(box);
  same(stops.filter(({ one }) => one.tabIndex > 0).length, 0, `${where}: stops out of the page's own order`);
  const on = getComputedStyle(box).direction === "rtl" ? (a, b) => b.right <= a.left : (a, b) => b.left >= a.right;
  stops.slice(1).forEach(({ one, box: next }, n) => {
    const { box: last } = stops[n];
    holds(next.bottom > last.top || on(last, next), `${where}: Tab goes back up to “${saidOf(one).trim().slice(0, 40)}”`);
  });
  return stops.length;
}

test("the key Tab goes the way one reads, on a page, on a card and on the reading page", EVERY, async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-start-list` });
    const page = document.querySelector(`#${lang}-start-list`);
    holds(inOrder(page, `${lang}: the page`) > 5, `${lang}: a list without ways`);
    for (const id of ["windows", "linux"]) {
      takeCard(id);
      const card = document.querySelector(`.now [data-card=${id}]`);
      inOrder(card, `${lang}: the card of ${id}`);
      holds(stopsIn(card).at(-1).one.closest(".foot"), `${lang}: the card of ${id} does not end with the way out`);
    }
    clickOn("[data-key=plain]");
    allReady();
    for (const part of [".bar", ".find", ".contents", "#start-download"]) {
      const what = document.querySelector(part.startsWith("#") ? `#${lang}-${part.slice(1)}` : `.now ${part}`);
      inOrder(what, `${lang}: ${part} of the reading page`);
    }
  }
});
