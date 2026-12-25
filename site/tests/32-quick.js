// Quick hands: what lies on the desk after clicks that come before the book is ready for them.

// The clicks, each with the time until the next one.
const RUSH = {
  "two quick clicks": [["next", 150], ["next", 150]],
  "three quick clicks": [["next", 150], ["next", 150], ["next", 150]],
  "back and forth": [["next", 150], ["back", 150], ["next", 150], ["back", 150]],
  "a far jump, then a turn": [["snip", 150], ["next", 150]],
};

// The computers, by how long one look at the clock takes there, in milliseconds. On the slow one the true picture is not
// ready when the leaf lies down.
const COMPUTERS = { quick: 1, slow: 5 };

for (const [computer, look] of Object.entries(COMPUTERS)) {
  test(`after quick clicks on a ${computer} computer the still picture is the one of its place`, ownRooms(computer, ["wide", "big", "small"]), async () => {
    const was = LiveClock.LOOK;
    LiveClock.LOOK = look;
    try {
      for (const lang of Book.langs) await rushThrough(lang);
    } finally {
      LiveClock.LOOK = was;
    }
  });
}

// Does every rush in the language `lang`, each from the contents.
async function rushThrough(lang) {
  const { clock, rest } = await opened({ at: `#${lang}-contents`, live: true });
  for (const [name, clicks] of Object.entries(RUSH)) {
    Book.reader.go("contents");
    rest();
    for (const [what, ms] of clicks) {
      document.querySelector(what === "snip" ? `.now .contents a[href="#${lang}-snip"]` : `.now [data-do=${what}]`).click();
      clock.tick(ms);
    }
    rest();
    same(stale(), 0, `${lang}, ${name}: the count of wrong points`);
  }
}
