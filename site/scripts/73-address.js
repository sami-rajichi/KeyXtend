// The address of each place of the book, as `#en-mouse`, and the ribbon, which remembers the last one.

const RIBBON = "keyxtend-ribbon";

// The language and the page an address names, or null. An address may name a language alone.
function readAddress(text, langs) {
  const [, lang, name] = /^#?([a-z]{2})(?:-([a-z]+(?:-[a-z]+)*))?$/.exec(text ?? "") ?? [];
  if (!langs.includes(lang) || (name !== undefined && !BOOK.pages.includes(name))) return null;
  return { lang, name: name ?? null };
}

const addressOf = (lang, name) => (name ? `#${lang}-${name}` : `#${lang}`);

// The window's own address. A browser that forbids to change it keeps the old one, and the book works all the same.
const ADDRESS = {
  get: () => location.hash,
  // `step` makes it one the browser's own way back leads to again.
  set(text, step) {
    if (location.hash === text) return;
    try {
      if (step) history.pushState(null, "", text);
      else history.replaceState(null, "", text);
    } catch {
      location.replace(text);
    }
  },
};

// The ribbon's memory: in the reader's own browser and nowhere else. Where that is not allowed it lasts as long as the
// page.
class Ribbon {
  constructor(store = () => localStorage) {
    this.store = store;
    this.kept = null;
  }

  get() {
    try {
      return this.store().getItem(RIBBON) ?? this.kept;
    } catch {
      return this.kept;
    }
  }

  set(text) {
    this.kept = text;
    try {
      this.store().setItem(RIBBON, text);
    } catch {
      // It is remembered until the page is closed.
    }
  }
}
