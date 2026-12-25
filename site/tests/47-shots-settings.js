// The stand-ins that show the Settings window, close enough to read: the key that opens it, a line of its list, a row,
// the arrows under the rows, and the button at its top right.

// The window's ground.
function ground({ pen, tones, wide, high }) {
  pen.fillStyle = tones.soft;
  pen.fillRect(0, 0, wide, high);
}

// The line of the window's list that the lesson `page` names in step 2, or else the one `said` gives for a language, lit
// under the pointer. Another one stands before it, or after it where it is the `first` of the list.
const lineOf = (page, { said = (lang) => namesIn(lang, page)[1], first = false } = {}) => ({ size: [176, 78], by: 1.035, each: true, draw: (kit) => {
  const { pen, tones, wide, rtl, lang } = kit;
  ground(kit);
  const [lit, other] = first ? [19, 57] : [57, 17];
  const line = [2, lit - 19, wide - 4, 36];
  bar(kit, rtl ? wide - 90 : 38, other, 76);
  plainBox(kit, line, tones.key);
  pen.fillStyle = tones.on;
  pen.fillRect(2, lit - 6, 3, 12);
  sayAt(kit, said(lang), rtl ? wide - 14 : 38, lit, rtl ? "right" : "left");
  for (const y of [other - 8, lit - 9]) plainBox(kit, [12, y, 16, 16], tones.soft);
  arrow(kit, rtl ? 40 : wide - 15, lit);
  return { line };
} });

// A row with its name, which is the last one or the last but one in its lesson's steps, and what `control` draws at
// its end. It is `tall` on the page.
const rowOf = (page, at, control, tall = 70) => ({ size: [368, tall], by: 0.92, each: true, draw: (kit) => {
  const { wide, high, tones, rtl, lang } = kit;
  ground(kit);
  plainBox(kit, [1, 1, wide - 2, high - 2], tones.key);
  const end = wide - 13;
  const { marks, from } = control(kit, end, high / 2);
  sayAt(kit, namesIn(lang, page).at(at), rtl ? from - 14 : 17, high / 2 - 9, rtl ? "right" : "left");
  bar(kit, rtl ? from - 134 : 17, high / 2 + 11, 120);
  return marks;
} });

function stepper(kit, end, y) {
  const less = flatCap(kit, [end - 212, y - 21, 42, 42], "less");
  const more = flatCap(kit, [end - 42, y - 21, 42, 42], "more");
  plainBox(kit, [end - 164, y - 21, 116, 42], kit.tones.soft);
  bar(kit, end - 124, y, 36);
  return { from: end - 212, marks: { less, more, time: [end - 212, y - 21, 212, 42] } };
}

function toggle(kit, end, y) {
  const { pen, tones } = kit;
  const track = [end - 44, y - 11, 44, 22];
  plainBox(kit, track, tones.on, 11);
  pen.fillStyle = tones.onInk;
  pen.beginPath();
  pen.arc(end - 11, y, 6, 0, Math.PI * 2);
  pen.fill();
  bar(kit, end - 80, y, 22);
  arrow(kit, end - 20, y + 3);
  return { from: end - 124, marks: { switch: [end - 100, y - 21, 100, 42] } };
}

Object.assign(PICTURES, {
  "mouse-settings-key": { size: [176, 104], by: 1.692, draw: (kit) => {
    ground(kit);
    scrollPad(kit, 31.9, -26, 39);
    flatCap(kit, [74.2, -7, 36.3, 27]);
    flatCap(kit, [-6.5, 25, 36.3, 27], "fill");
    flatCap(kit, [74.2, 25, 36.3, 27], "power");
    const settings = flatCap(kit, [33.9, 25, 36.3, 27], "settings");
    arrow(kit, 60, 43);
    return { settings };
  } },
  "mouse-settings-mouse": lineOf("mouse-hold"),
  "mouse-settings-system": lineOf("mouse-off"),
  "mouse-settings-sounds": lineOf("mouse-sounds"),
  "mouse-settings-hold": rowOf("mouse-hold", -1, stepper),
  "mouse-settings-features": rowOf("mouse-off", -1, toggle),
  "mouse-settings-rclick": rowOf("mouse-sounds", 2, toggle),
  "mouse-settings-next": { size: [176, 104], by: 1, each: true, draw: (kit) => {
    const { wide, tones } = kit;
    ground(kit);
    plainBox(kit, [-10, -40, wide + 20, 80], tones.key);
    flatCap(kit, [-12, 54, 46, 40], "back");
    bar(kit, 58, 74, 36);
    const next = flatCap(kit, [112, 54, 52, 40], "next");
    arrow(kit, 144, 76);
    return { next };
  } },
  "mouse-settings-advanced": { size: [176, 104], by: 1, each: true, draw: (kit) => {
    const { wide, rtl, lang, tones } = kit;
    ground(kit);
    bar(kit, wide - 28, 14, 14);
    const button = flatCap(kit, [wide - 128, 34, 118, 34]);
    signAt(kit, "settings", wide - 110, 51, 16, tones.ink);
    sayAt(kit, namesIn(lang, "mouse-sounds-2")[1], rtl ? wide - 20 : wide - 94, 52, rtl ? "right" : "left");
    plainBox(kit, [-10, 80, wide, 40], tones.key);
    arrow(kit, wide - 40, 56);
    return { advanced: button };
  } },
});
