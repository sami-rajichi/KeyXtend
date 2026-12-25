// The two cards that bring the program: their files, the Copy key, the reader's own system, and the same on the reading
// page. No test touches this computer's clipboard: `00-tools.js` keeps what a copy would put there.

const cardOf = (id) => document.querySelector(`.now [data-card=${id}]`);
const offerOf = (lang) => document.querySelector(`#${lang} .offer`);
const FILES = { windows: ["exe", "zip"], linux: ["deb"] };

// Runs `run` while the browser says `says` of itself.
async function asBrowser(says, run) {
  const before = Object.keys(says).map((name) => [name, Object.getOwnPropertyDescriptor(navigator, name)]);
  for (const [name, value] of Object.entries(says)) Object.defineProperty(navigator, name, { configurable: true, value });
  try {
    return await run();
  } finally {
    for (const [name, was] of before) {
      delete navigator[name];
      if (was) Object.defineProperty(navigator, name, was);
    }
  }
}

// Clicks the Copy key of the card `id`, and waits until it has said how it went.
async function copyFrom(id) {
  if (cardOf(id).hidden) takeCard(id);
  cardOf(id).querySelector("[data-do=copy]").focus();
  const key = clickOn(`[data-card=${id}] [data-do=copy]`);
  await CLIPS.settled();
  return { key, ...partsOfCopy(key) };
}

test("each card brings the files of its system, and the reading page has the same as links in its text", BOTH, async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}` });
    const all = [];
    for (const [id, kinds] of Object.entries(FILES)) {
      takeCard(id);
      const links = [...cardOf(id).querySelectorAll(".get")];
      same(links.map(({ href }) => href.split(".").pop()), kinds, `${lang}: the files of ${id}`);
      for (const { host, pathname } of links) holds(host === "github.com" && /\/releases\/download\/v[\d.]+\/[\w.-]+$/.test(pathname), pathname);
      all.push(...links.map((link) => [link.href, link.querySelector("b").textContent]));
    }
    const texts = [...offerOf(lang).querySelectorAll("li > a")].map((link) => [link.href, link.textContent]);
    same(texts, all, `${lang}: the links in the text`);
    // The lessons name the keys as the keys name themselves.
    const [installer, portable, deb] = all.map(([, name]) => name);
    const told = { "start-download .steps": installer, "start-zip .steps": portable, "systems-first .what p": deb };
    for (const [place, name] of Object.entries(told)) {
      const [page, part] = place.split(" .");
      holds(document.querySelector(`#${lang}-${page} .${part}`).textContent.includes(name), `${lang}: ${page} does not name “${name}”`);
    }
  }
});

test("each card and the reading page say that installing accepts the agreement, and lead to it in the reader's language", BOTH, async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}` });
    for (const id of Object.keys(FILES)) {
      takeCard(id);
      const link = cardOf(id).querySelector(".files a[href$='.md']");
      holds(link?.checkVisibility(), `${lang}: the card of ${id} does not say it`);
      const { host, pathname } = link;
      holds(host === "github.com" && /\/blob\/v[\d.]+\/packaging\/agreement\/\w+\.md$/.test(pathname) && pathname.endsWith(`/${lang}.md`), pathname);
      const texts = [...offerOf(lang).querySelectorAll("p")].map((text) => text.textContent);
      same(texts.filter((text) => text === link.closest("p").textContent).length, 2, `${lang}: how often the text says it`);
    }
  }
});

test("the Copy key copies the whole command by itself, says so, and lets go again", EVERY, async () => {
  for (const lang of Book.langs) {
    const { clock } = await opened({ at: `#${lang}`, live: true });
    const { key, told } = await copyFrom("linux");
    const whole = offerOf(lang).querySelector("code:last-of-type").textContent;
    holds(whole.startsWith("sh -c '") && whole.length > 300, whole);
    same(CLIPS.taken(), [whole], lang);
    const [copy, copied] = [...key.children].map((word) => word.textContent);
    const shown = () => key.innerText.trim();
    same([shown(), told.textContent, document.activeElement === key], [copied, copied, true], "just after the click");
    clock.tick(COPIED);
    same([shown(), told.textContent], [copy, ""], "a moment later");
  }
});

test("a second click on the Copy key begins its time anew", ["wide"], async () => {
  const { clock } = await opened({ live: true });
  const { key } = await copyFrom("linux");
  clock.tick(COPIED * 0.7);
  await copyFrom("linux");
  clock.tick(COPIED * 0.7);
  same(key.matches(".done"), true, "after the second click");
  clock.tick(COPIED);
  same([key.matches(".done"), CLIPS.taken().length], [false, 2]);
});

test("without a clipboard of the browser's the older way copies the same", BOTH, async () => {
  await opened();
  await asBrowser({ clipboard: undefined }, async () => {
    const { key, box } = await copyFrom("linux");
    same(CLIPS.taken(), [box.querySelector("code").textContent]);
    same([key.matches(".done"), document.activeElement === key, document.querySelector(".field")], [true, true, null]);
  });
});

test("a browser that refuses is told of, with a way to the whole command, which one click marks", SIZES, async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}` });
    CLIPS.refuse = true;
    const { key, told, whole } = await copyFrom("linux");
    same([CLIPS.taken(), key.matches(".done"), told.textContent, whole.hidden], [[], false, told.dataset.refused, false], lang);
    const box = cardOf("linux").getBoundingClientRect();
    holds(box.top >= 0 && box.bottom <= innerHeight && cardOf("linux").scrollHeight <= cardOf("linux").clientHeight, `${lang}: the card is too high`);
    // The next time it lies there as at first.
    clickOn("[data-card=linux] [data-do=away]");
    clickOn("[data-key=linux]");
    same([told.textContent, whole.hidden], ["", true]);
    await copyFrom("linux");
    CLIPS.refuse = false;
    clickOn("[data-card=linux] [data-do=whole]");
    same([Book.plain, document.activeElement.dataset.page], [true, "start-download"]);
    const code = offerOf(lang).querySelector("code:last-of-type");
    same([getComputedStyle(code).userSelect, getComputedStyle(code).direction], ["all", "ltr"]);
    const [bar, lies] = [Book.reading.article.querySelector(".bar"), code].map((one) => one.getBoundingClientRect());
    holds(lies.top >= bar.bottom && lies.bottom <= innerHeight, `${lang}: the command is out of view, from ${lies.top} to ${lies.bottom}`);
    Book.lift();
  }
});

// The lessons that begin at the big keys in the book, and at the links on the reading page.
const TWO_WAYS = { "start-download": "windows", "start-zip": "windows", "systems-first": "linux" };

test("the book's lessons begin at the big keys, and those of the reading page at its links", BOTH, async () => {
  for (const lang of Book.langs) {
    const partsOf = (name) => ["book", "page"].map((where) => document.querySelector(`#${lang}-${name} [data-for=${where}]`));
    for (const name of Object.keys(TWO_WAYS)) {
      await opened({ at: `#${lang}-${name}` });
      same(partsOf(name).map(isSeen), [true, false], `${lang}: ${name} in the book`);
    }
    clickOn("[data-key=plain]");
    allReady();
    for (const name of Object.keys(TWO_WAYS)) {
      same(partsOf(name).map(isSeen), [false, true], `${lang}: ${name} on the reading page`);
      // What one does not see there is not found either.
      const unseen = textsOf(document.getElementById(`${lang}-${name}`)).filter(({ node }) => !isSeen(node.parentElement));
      same(unseen.map(({ node }) => node.data), [], `${lang}: what is found in ${name} and not seen`);
    }
    const after = [...offerOf(lang).querySelectorAll("code:last-of-type ~ p a")].map((link) => link.getAttribute("href"));
    same(after, [`#${lang}-systems-first`], `${lang}: where one reads on after the command`);
  }
});

test("a name in a card leads to its lesson and puts the card away", BOTH, async () => {
  for (const [at, id, page] of [["#en", "windows", "start-download"], ["#ar-mouse", "linux", "systems-first"]]) {
    const { rest, view } = await opened({ at });
    takeCard(id);
    clickOn(`[data-card=${id}] .way`);
    rest();
    same([cardOf(id).hidden, view().kind, document.activeElement.dataset.page], [true, "open", page], at);
  }
});

test("a browser's words name the reader's system, and a phone is no computer", ["wide"], () => {
  const says = {
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36": "windows",
    "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0": "linux",
    "Mozilla/5.0 (X11; Ubuntu; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0": "linux",
    "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36": "phone",
    "Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15": "phone",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15": null,
    "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36": null,
    "Mozilla/5.0 (Windows NT 6.1; Win64; x64) AppleWebKit/537.36": null,
    "Mozilla/5.0 (X11; Linux aarch64) AppleWebKit/537.36": null,
    "Mozilla/5.0 (Linux; Tizen 7.0; SMART-TV) AppleWebKit/537.36": null,
    "": null,
  };
  for (const [userAgent, own] of Object.entries(says)) same(systemOf({ userAgent, maxTouchPoints: 0 }), own, userAgent);
  same(systemOf({ userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", maxTouchPoints: 5 }), "phone", "a tablet that calls itself a Mac");
});

test("the reader's own system stands out on its key, its card and the reading page, and an unknown one changes nothing", BOTH, async () => {
  const names = { windows: "Windows NT 10.0", linux: "X11; Linux x86_64", phone: "Linux; Android 10", none: "CrOS" };
  const pictures = {};
  for (const [own, userAgent] of Object.entries(names)) {
    await asBrowser({ userAgent }, async () => {
      await opened({ at: "#fr" });
      pictures[own] = Object.keys(FILES).map((id) => {
        const key = takeCard(id);
        const lines = [...cardOf(id).querySelectorAll("[data-own]")].filter((line) => line.checkVisibility());
        same(lines.map((line) => line.dataset.own), own === id || own === "phone" ? [own] : [], `${own}: the card of ${id}`);
        const heard = document.getElementById(key.getAttribute("aria-describedby"))?.textContent ?? null;
        same(heard, own === id ? lines[0].textContent : null, `${own}: what is heard at the key of ${id}`);
        return key.querySelector("canvas").toDataURL();
      });
      clickOn("[data-key=plain]");
      const lines = [...offerOf("fr").querySelectorAll("[data-own]")].filter((line) => !line.hidden);
      same(lines.map((line) => line.dataset.own), own === "none" ? [] : [own], `${own}: the reading page`);
    });
  }
  const [plain, marked] = [pictures.none, [pictures.windows[0], pictures.linux[1]]];
  same([pictures.phone, pictures.windows[1], pictures.linux[0]], [plain, plain[1], plain[0]], "a key that is not the reader's own");
  holds(marked.every((picture, n) => picture !== plain[n]), "the reader's own key looks like the other");
});

test("the files in the text are for the reading page alone, as the cards bring them in the book", ["wide"], async () => {
  await opened({ at: "#en-start-download" });
  same(isSeen(offerOf("en")), false, "in the book");
  clickOn("[data-key=plain]");
  same(isSeen(offerOf("en")), true, "on the reading page");
});
