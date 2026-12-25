// What a printer gets: the whole plain text of the language at hand, dark on white, wherever the reader is.

// Every rule in the page's style that holds for some media only.
const mediaRules = () => [...document.styleSheets].flatMap((sheet) => [...sheet.cssRules]).filter((rule) => rule instanceof CSSMediaRule);

// Shows the page as it prints: what is for paper counts, and what is for a screen does not. Gives the way back.
function toPaper() {
  const rules = mediaRules().map((rule) => [rule, rule.media.mediaText]);
  for (const [{ media }, was] of rules) media.mediaText = { print: "all", screen: "not all" }[was] ?? was;
  return () => {
    for (const [{ media }, was] of rules) media.mediaText = was;
  };
}

// Shows the page as it prints while `run` looks at it.
function onPaper(run) {
  const back = toPaper();
  try {
    run();
  } finally {
    back();
  }
}

// Shows the page as it is where no script runs: it has none of the script's names and waits for none. Gives the way back.
function withoutScript() {
  const names = document.body.className;
  const waiting = [document.body, ...document.querySelectorAll("body > article")];
  document.body.className = "reading";
  for (const { style } of waiting) style.animation = "none";
  return () => {
    document.body.className = names;
    for (const one of waiting) one.removeAttribute("style");
  };
}

const isSeen = (one) => one.checkVisibility({ visibilityProperty: true }) && one.getBoundingClientRect().width > 0;

// Fails unless the paper shows all pages of `lang` one below the other, and nothing else. The list of the chapters is for
// the screen, as it only leads somewhere.
function printsAll(lang, where) {
  const shown = [...document.querySelectorAll("body *")].filter(isSeen);
  const pages = [...document.querySelectorAll("[data-page]")].filter(isSeen);
  const wanted = pageNames(lang).filter((name) => name !== "contents");
  same(pages.map((page) => page.closest("article").lang), wanted.map(() => lang), `${where}: the languages of the pages`);
  same(pages.map((page) => page.dataset.page), wanted, `${where}: the pages`);
  const other = shown.filter((one) => !one.closest("[data-page]") && !one.querySelector("[data-page]"));
  same(other.map((one) => one.outerHTML.slice(0, 60)), [], `${where}: what is no page`);
  same(getComputedStyle(document.activeElement).outlineStyle, "none", `${where}: the frame around what had the focus`);
  let foot = -Infinity;
  for (const text of shown.filter((one) => one.matches("h1, h2, p, a"))) {
    const { left, right, top, bottom } = text.getBoundingClientRect();
    holds(left >= 0 && right <= innerWidth + 1 && (top >= foot - 1 || text.matches("a")), `${where}: “${text.textContent}” is not in its column`);
    foot = bottom;
    const [ink, paper] = [rgbOf(getComputedStyle(text).color), groundOf(text)].map(shine);
    holds(paper > 0.95 && contrast(ink, paper) >= LEAST, `${where}: “${text.textContent}” is not dark on white`);
  }
}

test("the licences of the letters and signs end the plain text, and stay out of the book", ["wide", "phone"], async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-about-thanks` });
    const notices = document.querySelector(`#${lang} > .notices`);
    holds(!isSeen(notices), `${lang}: they are seen in the book`);
    clickOn("[data-key=plain]");
    const texts = [...notices.querySelectorAll("pre")];
    // One for both kinds of IBM Plex, one for Rubik and one for the signs.
    same(texts.map((text) => [isSeen(text), text.lang, text.dir]), Array(3).fill([true, "en", "ltr"]), `${lang}: the texts`);
    for (const maker of ["IBM Corp.", "Rubik", "Lucide", "Cole Bemis"]) holds(notices.textContent.includes(maker), `${lang}: ${maker} is not named`);
    for (const text of texts) holds(text.scrollWidth <= text.clientWidth, `${lang}: a line leaves the page`);
    holds(notices === document.getElementById(lang).lastElementChild, `${lang}: something follows them`);
    Book.lift();
  }
});

test("the numbers stand where the pictures of the lamp at hand need them, also when that changes", ["wide", "wide-dark"], async () => {
  const atCorners = (evening, when) => {
    const plain = [...document.querySelectorAll("#en .spot:not([data-put], [data-at=''])")];
    const right = plain.filter((spot) => parseFloat(spot.style.left) === markBox(spot, evening)[0]);
    same([plain.length > 0, right.length], [true, plain.length], `the numbers at the corner of their thing, ${when}`);
  };
  for (const evening of [false, true]) {
    await opened({ at: "#en-start", evening });
    clickOn("[data-key=plain]");
    allReady();
    atCorners(evening, `evening ${evening}`);
    Book.own = false;
    Book.dusk(!evening);
    atCorners(!evening, `after evening ${evening}`);
    Book.lift();
  }
});

const pageNames = (lang) => [...document.querySelectorAll(`#${lang} [data-page]`)].map((page) => page.dataset.page);

// Fails unless the title's icon is seen in its picture's own shape, clear of the name under it.
function iconStands(where) {
  const [icon, name] = ["img", "h1"].map((what) => document.querySelector(`.now [data-page=title] > ${what}`));
  holds(isSeen(icon), `${where}: the title has no icon`);
  const [box, under] = [icon, name].map((one) => one.getBoundingClientRect());
  const shape = (box.width / box.height) / (icon.naturalWidth / icon.naturalHeight);
  holds(Math.abs(shape - 1) < 0.02, `${where}: the icon is ${box.width.toFixed(0)}×${box.height.toFixed(0)}`);
  holds(gapOf(box, under) >= 0, `${where}: the icon lies over the name`);
}

test("the title's icon keeps its shape in the book, in the plain text, on paper and without a script", ["wide", "phone"], async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    iconStands(`${lang}, the book`);
    onPaper(() => iconStands(`${lang}, the book on paper`));
    clickOn("[data-key=plain]");
    iconStands(`${lang}, the plain text`);
    onPaper(() => iconStands(`${lang}, the plain text on paper`));
    const back = withoutScript();
    iconStands(`${lang}, without a script`);
    back();
  }
});

test("printing gives the whole plain text of the language at hand", ["wide", "phone", "wide-dark"], async () => {
  for (const lang of Book.langs) {
    for (const at of [`#${lang}`, `#${lang}-words`]) {
      await opened({ at, evening: at.length > 3 });
      onPaper(() => printsAll(lang, `from ${at}`));
      clickOn("[data-key=plain]");
      onPaper(() => printsAll(lang, `from the plain text at ${at}`));
    }
  }
  Book.follow("#fr-start");
  onPaper(() => printsAll("fr", "from the plain text of another language"));
});
