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
