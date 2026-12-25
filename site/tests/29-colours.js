// Every text stands out from what it lies on by 4.5 to 1, and every sign by 3 to 1, by day and in the evening.

const LEAST = 4.5;
const LEAST_SIGN = 3;
const BEDS = 8;
const NIGHTS = [...EVERY, "wide-dark", "phone-dark"];

const shine = ([r, g, b]) => 0.2126 * toLight(r / 255) + 0.7152 * toLight(g / 255) + 0.0722 * toLight(b / 255);
const contrast = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
const rgbOf = (colour) => colour.match(/[\d.]+/g).slice(0, 3).map(Number);

// The least contrast of the colour `ink` with what the picture shows in a box of it.
function onPicture(canvas, [x, y, w, h], ink) {
  const { data } = canvas.getContext("2d").getImageData(Math.max(0, Math.floor(x)), Math.max(0, Math.floor(y)), Math.max(1, Math.ceil(w)), Math.max(1, Math.ceil(h)));
  const lights = [];
  for (let i = 0; i < data.length; i += 4 * 5) lights.push(contrast(shine(data.subarray(i, i + 3)), shine(ink)));
  lights.sort((a, b) => a - b);
  // A single dark thread of the paper does not hide a letter.
  return lights[Math.floor(lights.length * 0.02)];
}

test("every word on every page stands out from its paper", NIGHTS, async () => {
  for (const lang of ["en", "ar"]) {
    await opened({ at: `#${lang}-title` });
    const { scene } = Book.reader;
    const last = scene.places.length - 1;
    for (let n = 1; n <= last; n += 1) {
      // The paper bends a little otherwise from place to place, so one drawing serves only its neighbours.
      if (n % BEDS === 1) {
        whole(scene.shelf.bed(n));
        scene.show({ kind: "open", at: n });
      }
      scene.pages.show([[n, "start"], [n, "end"]]);
      const by = scene.room.s / scene.room.u;
      for (const text of document.querySelectorAll(".now .page:not([hidden]) :is(h1, h2, h3, p, li, dt, dd, a > span)")) {
        const box = text.getBoundingClientRect();
        if (box.width === 0) continue;
        const found = onPicture(scene.ground.canvas, [box.left * by, box.top * by, box.width * by, box.height * by], rgbOf(getComputedStyle(text).color));
        holds(found >= LEAST, `${lang}: “${text.textContent}” has ${found.toFixed(2)}`);
      }
    }
  }
});

// The contrast between the darkest and the lightest parts of a picture: its sign and what it is printed on.
function printContrast(canvas, [x, y, w, h]) {
  const { data } = canvas.getContext("2d").getImageData(Math.round(x), Math.round(y), Math.round(w), Math.round(h));
  const lights = [];
  for (let i = 0; i < data.length; i += 4) if (data[i + 3] > 250) lights.push(shine(data.subarray(i, i + 3)));
  lights.sort((a, b) => a - b);
  return contrast(lights[Math.floor(lights.length * 0.02)], lights[Math.floor(lights.length * 0.98)]);
}

test("the signs and words on the keys stand out", NIGHTS, async () => {
  await opened();
  const { keys, room } = Book.reader.scene;
  for (const element of [...keys.links, ...keys.buttons]) {
    const canvas = element.querySelector("canvas");
    const [w, h] = [canvas.width, canvas.height];
    const found = printContrast(canvas, [w * 0.25, h * 0.22, w * 0.5, h * 0.4]);
    holds(found >= LEAST, `${element.textContent.trim()} has ${found.toFixed(2)} at ${room.s}`);
  }
});

// The colour a text lies on: that of the nearest element that has one, else the page's own.
function groundOf(element) {
  // The reading page's languages stand in its bar.
  const under = (one) => (one.matches(".plain > nav") ? document.querySelector(".now .bar") : one.parentElement);
  for (let one = element; one; one = under(one)) {
    const { backgroundColor } = getComputedStyle(one);
    if (!/^rgba\(.*, 0\)$/.test(backgroundColor)) return rgbOf(backgroundColor);
  }
  const probe = document.body.appendChild(make("", "i"));
  probe.style.backgroundColor = "Canvas";
  const found = rgbOf(getComputedStyle(probe).backgroundColor);
  probe.remove();
  return found;
}

// Fails unless every word one can see in `box` stands out from what it lies on.
function standsOut(box, where) {
  const own = (one) => [...one.childNodes].some((node) => node instanceof Text && node.data.trim() !== "");
  const texts = [...box.querySelectorAll("*")].filter((one) => own(one) && isSeen(one));
  holds(texts.length > 2, `${where} shows ${texts.length} texts`);
  for (const text of texts) {
    const found = contrast(shine(rgbOf(getComputedStyle(text).color)), shine(groundOf(text)));
    holds(found >= LEAST, `${where}: “${text.textContent}” has ${found.toFixed(2)}`);
  }
}

// The same for what the browser itself paints: the words found, and the one that stands in an empty field.
function paintedStandsOut(where) {
  const { input } = Book.reading;
  const painted = ["found", "named"].map((name) => getComputedStyle(document.body, `::highlight(${name})`)).map((look) => [look.color, rgbOf(look.backgroundColor)]);
  painted.push([getComputedStyle(input, "::placeholder").color, groundOf(input)]);
  for (const [ink, ground] of painted) {
    const found = contrast(shine(rgbOf(ink)), shine(ground));
    holds(found >= LEAST, `${where}: ${ink} on ${ground} has ${found.toFixed(2)}`);
  }
}

test("each chapter's sign stands out from its colour, by either lamp", ["wide"], async () => {
  await opened();
  for (const evening of [false, true]) {
    for (const kind of new Set(Object.values(BOOK.sections))) {
      const found = contrast(...keyTone(kind, Book.look, evening).map((hex) => 0.2126 * light(hex)[0] + 0.7152 * light(hex)[1] + 0.0722 * light(hex)[2]));
      holds(found >= LEAST_SIGN, `${kind} has ${found.toFixed(2)}, evening ${evening}`);
    }
  }
});

test("the cards and the plain text stand out", ["wide", "wide-dark", "phone", "phone-dark"], async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}` });
    for (const key of ["windows", "linux"]) {
      takeCard(key);
      standsOut(document.querySelector(`.now [data-card=${key}]`), `the card of ${key}`);
    }
    clickOn("[data-key=plain]");
    allReady();
    standsOut(document.body, "the plain text");
    paintedStandsOut("the plain text");
  }
});

test("the numbers of the steps stand out from their keys", ["wide", "wide-dark"], async () => {
  await opened({ at: "#en-mouse-menu" });
  allReady();
  const numbers = [...document.querySelectorAll(".now .step, .now .spot")];
  holds(numbers.length >= 10, `${numbers.length} numbers`);
  for (const one of numbers) {
    const found = contrast(shine(rgbOf(getComputedStyle(one).color)), shine(groundOf(one)));
    holds(found >= LEAST, `“${one.textContent}” has ${found.toFixed(2)}`);
  }
});
