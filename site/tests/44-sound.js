// The sounds of the keys: one for each press of what looks like a key, and only while the reader has sound on.

// A browser's sound that nobody hears: it tells what began, by which recording, how loud and when. With a
// `refusal` that is thrown as soon as a sound is made.
function deafSound(refusal = null) {
  const heard = [];
  let made = 0;
  const context = {
    sampleRate: 8000, currentTime: 1, destination: { loud: 1 },
    createBuffer: (_, length, rate) => ({ length, rate, copyToChannel(samples) { this.samples = samples; } }),
    createGain: () => ({ gain: { value: 1 }, connect() {} }),
    createBufferSource() {
      if (refusal) throw refusal;
      const source = { connect: (into) => (source.into = into), stop() {} };
      return Object.assign(source, { start: (at) => heard.push({ at, buffer: source.buffer, key: "gain" in source.into, loud: source.into.gain?.value }) });
    },
  };
  Book.reader.sound = new BookSound(() => {
    made += 1;
    return context;
  });
  return { heard, takes: () => heard.splice(0).filter(({ key }) => key), made: () => made };
}

const soundKey = () => document.querySelector(".now [data-key=sound]");

test("with sound on each press of a key is one sound of a key, and with sound off there is none", ["wide", "phone"], async () => {
  for (const lang of Book.langs) {
    for (const on of [false, true]) {
      await opened({ at: `#${lang}-contents` });
      const { takes, made } = deafSound();
      if (on) soundKey().click();
      takes();
      const other = Book.langs.find((one) => one !== lang);
      const keys = [".now [data-key=lamp]", ".now [data-key=windows]", ".now [data-key=linux]", ".now [data-card=linux] [data-do=copy]", `nav a[lang=${other}]`, `nav a[lang=${lang}]`, ".now .contents li:nth-child(3) > a", ".notches a", ".now [data-key=plain]"];
      for (const key of keys) {
        document.querySelector(key).click();
        same(takes().length, on ? 1 : 0, `${lang}: the sounds of ${key} with sound ${on}`);
      }
      same(made(), on ? 1 : 0, "the times sound was asked for");
      // A file is a key too; a click on one would leave the page.
      same(loudOf(document.querySelector(".now .get")), loudOf(soundKey()), `${lang}: the sound of a file`);
      // On the reading page the two keys of its bar are keys, and its rows are none.
      document.querySelector(".now .contents a").click();
      document.querySelector(".now .bar > a").click();
      same(takes().length, 0, `${lang}: the sounds of the outline`);
      document.querySelector(".now [data-do=book]").click();
      same(takes().length, on ? 1 : 0, `${lang}: the sounds of the way back`);
    }
  }
});

test("sound answers with a key when it is turned on, and is silent when it is turned off", ["wide"], async () => {
  await opened({ at: "#en" });
  const { takes } = deafSound();
  for (const want of [1, 0, 1, 0]) {
    clickOn("[data-key=sound]");
    same(takes().length, want, `the sounds, with sound ${Book.reader.sound.on}`);
  }
});

test("a half of the book and a name in a text have no sound of a key", ["wide", "phone"], async () => {
  await opened({ at: "#en-mouse-menu" });
  const { heard, takes } = deafSound();
  soundKey().click();
  takes();
  for (const what of ["[data-do=next]", "[data-do=back]", ".flow a.way"]) {
    document.querySelector(`.now ${what}`).click();
    holds(heard.length > 0, `${what} turns no page`);
    same(takes().length, 0, `the sounds of a key at ${what}`);
  }
});

test("a key that turns pages is heard first and lower, and the paper as ever", ["wide"], async () => {
  await opened({ at: "#en-contents" });
  const { heard } = deafSound();
  clickOn("[data-key=sound]");
  const [{ loud }] = heard.splice(0);
  for (const what of [".now .contents li:last-child > a", ".notches a"]) {
    document.querySelector(what).click();
    const [first, ...paper] = heard.splice(0);
    same([first.key, first.loud < loud, first.at], [true, true, 1], `what is heard first at ${what}`);
    same([paper.length > 0, paper.some(({ key }) => key), paper[0].at], [true, false, 1], `the paper at ${what}`);
  }
});

test("Enter and Space on a key sound as a click does", ["wide"], async () => {
  await opened({ at: "#en" });
  const { takes } = deafSound();
  clickOn("[data-key=sound]");
  takes();
  // The browser makes a click of them, one that counts no press of a finger.
  const key = document.querySelector(".now [data-key=lamp]");
  key.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 0 }));
  const [byKey] = takes();
  key.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1 }));
  const [byHand] = takes();
  same([byKey.key, byKey.loud], [byHand.key, byHand.loud]);
});

test("the takes of a key are the app's, heard in turn and no louder than paper", ["wide"], async () => {
  await opened({ at: "#en" });
  const { takes } = deafSound();
  const kept = [...document.querySelectorAll(KEY_SOUND.takes)];
  holds(kept.length > 1, `${kept.length} takes`);
  clickOn("[data-key=sound]");
  for (let n = 0; n < kept.length; n += 1) document.querySelector(".now [data-key=lamp]").click();
  const heard = takes();
  same(heard.map(({ buffer }) => kept.findIndex((_, n) => buffer === Book.reader.sound.made.key[n])), [...kept.keys(), 0], "the takes");
  const top = (samples) => samples.reduce((most, one) => Math.max(most, Math.abs(one)), 0);
  const paper = Math.max(...["leaf", "cover"].map((kind) => top(rustle(48000, PAPER_SOUND[kind]))));
  for (const { buffer, loud } of heard) {
    same(buffer.rate, Number(kept[0].dataset.rate), "the samples a second");
    const most = top(buffer.samples) * loud;
    holds(most <= paper && most > paper / 4, `a take reaches ${most.toFixed(3)}, and paper ${paper.toFixed(3)}`);
    const long = buffer.length / buffer.rate;
    holds(long > 0.05 && long < 0.4, `a take is ${long.toFixed(3)} s long`);
  }
});

test("the browser plays a take as it was recorded, only lower", ["wide"], async () => {
  await opened({ at: "#en" });
  const [kept] = document.querySelectorAll(KEY_SOUND.takes);
  const rate = Number(kept.dataset.rate);
  const context = new OfflineAudioContext(1, rate, rate);
  Book.reader.sound = new BookSound(() => context);
  clickOn("[data-key=sound]");
  const played = (await context.startRendering()).getChannelData(0);
  const take = takeOf(kept);
  const loud = loudOf(document.querySelector(".now [data-key=sound]"));
  const off = played.reduce((most, one, n) => Math.max(most, Math.abs(one - (take[n] ?? 0) * loud)), 0);
  holds(off < 1e-4, `what is heard is ${off} off`);
});

test("a browser that refuses sound breaks nothing", ["wide"], async () => {
  const refuse = () => {
    throw new Error("no sound");
  };
  for (const make of [null, refuse]) {
    await opened({ at: "#en-contents" });
    const { heard } = deafSound(new Error("no sound"));
    if (make) Book.reader.sound = new BookSound(make);
    clickOn("[data-key=sound]");
    document.querySelector(".now .contents li:last-child > a").click();
    document.querySelector(".now [data-key=lamp]").click();
    same([heard.length, Book.plain, Book.reader.sound.on], [0, false, true], "the sounds, the reading page and the key");
  }
});
