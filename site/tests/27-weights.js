// The letters' weights: each that a style asks for is one of the page's own fonts, or the browser smears a thinner one.

const ARABIC = /\p{Script=Arabic}/u;
const bare = (family) => family.trim().replaceAll('"', "");

// The font that draws the Arabic letters of a text, or its others: the Arabic one, or the first of its list.
function drawnBy({ fontFamily }, words) {
  const all = fontFamily.split(",").map(bare);
  return ARABIC.test(words) ? all.find((name) => name.endsWith("Arabic")) : all[0];
}

// The weights each font of the page has, each as [least, most].
function weightsOwned() {
  const owned = {};
  for (const { family, weight } of document.fonts) {
    const [least, most = least] = weight.split(" ").map(Number);
    (owned[bare(family)] ??= []).push([least, most]);
  }
  return owned;
}

// Fails unless each text of the article in `lang` has a weight its font has.
function weighsRight(lang, where) {
  const owned = weightsOwned();
  const walk = document.createTreeWalker(document.getElementById(lang), NodeFilter.SHOW_TEXT);
  const seen = new Set();
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    const words = node.data.trim();
    if (words === "") continue;
    // A command has the letters the reader's computer has for code.
    if (node.parentElement.matches("code")) continue;
    const style = getComputedStyle(node.parentElement);
    // What is only read aloud has no letters.
    if (style.color === "rgba(0, 0, 0, 0)") continue;
    const [name, weight] = [drawnBy(style, words), Number(style.fontWeight)];
    seen.add(`${name} ${weight}`);
    holds((owned[name] ?? []).some(([least, most]) => weight >= least && weight <= most), `${lang}, ${where}: “${words.slice(0, 40)}” asks for ${name} ${weight}`);
  }
  holds(seen.size > 1, `${lang}, ${where}: only ${[...seen]}`);
}

test("every weight a style asks for is there in each language's font", EVERY, async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-mouse-menu` });
    weighsRight(lang, "the book");
    clickOn("[data-key=plain]");
    allReady();
    weighsRight(lang, "the plain text");
  }
});
