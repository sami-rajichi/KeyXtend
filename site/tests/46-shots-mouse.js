// The stand-ins of the chapter Mouse that show keys, and the things on a desk that one moves or chooses.

// The words in these pictures, as the table of the tool that takes them has them: a file's menu, and a line of text
// before, in and after what is marked.
const SHOWN = {
  en: { menu: ["Open", "Copy", "Rename"], line: ["Lunch ", "is at noon on Friday", "."] },
  fr: { menu: ["Ouvrir", "Copier", "Renommer"], line: ["Le ", "repas est vendredi à midi", "."] },
  ar: { menu: ["فتح", "نسخ", "إعادة التسمية"], line: ["الغداء ", "ظهر يوم الجمعة", "."] },
};

// What the app calls the thing `at` in the steps of the lesson `page`, counted from 0.
const namesIn = (lang, page) => [...document.querySelectorAll(`#${lang}-${page} .steps li :is(b:not(.step), .way)`)].map((one) => one.textContent);

// The side block's upper left corner, with the key `lit` lit and the pointer on it.
function cornerKeys(kit, lit) {
  const { pen, tones, wide, high } = kit;
  pen.fillStyle = tones.soft;
  pen.fillRect(0, 0, wide, high);
  for (const y of [5, 36]) for (const [x, w] of [[-20, 30], [102.5, 36.3]]) flatCap(kit, [x, y, w, 27]);
  scrollPad(kit, 60.5, 82, 39);
  const marks = { rclick: flatCap(kit, [22, 5, 36.3, 27], "rclick", lit === "rclick"), grab: flatCap(kit, [62.3, 5, 36.3, 27], "grab", lit === "grab") };
  arrow(kit, marks[lit][0] + 26, 24);
  return marks;
}

Object.assign(PICTURES, {
  "mouse-keyboard": { size: [368, 117], by: 1, each: true, draw: (kit) => {
    const { tones } = kit;
    plainBox(kit, [4, 4, 356, 104], tones.soft, 6);
    // Above the keys lies a bar with small signs.
    for (let n = 0; n < 9; n += 1) bar(kit, 227 + n * 15, 13, 7);
    const cap = (x, row, w, sign) => flatCap(kit, [x, 23 + row * 16.4, w, 14], sign);
    for (let row = 0; row < 5; row += 1) {
      for (let col = 0; col < 15; col += 1) cap(8 + col * 18.7, row, 16.6);
      cap(335.5, row, 19);
    }
    for (const x of [292.5, 314]) cap(x, 4, 19);
    scrollPad(kit, 312.5, 63, 20.5);
    return { rclick: cap(292.5, 0, 17.5, "rclick"), grab: cap(315, 0, 18, "grab"), side: [292.5, 23, 62, 79.5] };
  } },
  "mouse-rclick-key": { size: [176, 104], by: 1.692, draw: (kit) => cornerKeys(kit, "rclick") },
  "mouse-grab-key": { size: [176, 104], by: 1.692, draw: (kit) => cornerKeys(kit, "grab") },
  "mouse-ctrl-key": { size: [176, 104], by: 1.692, each: true, draw: (kit) => {
    const { pen, tones, wide, high } = kit;
    pen.fillStyle = tones.soft;
    pen.fillRect(0, 0, wide, high);
    for (const x of [51, 87.3, 123.6]) for (const y of [-30.5, 0.5, 31.5]) flatCap(kit, [x, y, 32.3, 27]);
    flatCap(kit, [6, -30.5, 41, 27]);
    const marks = { shift: flatCap(kit, [6, 0.5, 41, 27], "shift"), ctrl: flatCap(kit, [6, 31.5, 41, 27], null, true) };
    sayAt(kit, "Ctrl", 13, 42, "left", tones.litInk);
    arrow(kit, 34, 46);
    return marks;
  } },
  "mouse-ring": { size: [368, 196], by: 2.5, draw: (kit) => {
    const [x, y] = [kit.wide / 2, kit.high / 2];
    // A folder, the file one points at, and another one.
    const from = x - 19;
    folder(kit, from - 56, y - 17);
    sheet(kit, from + 54, y - 21);
    const file = sheet(kit, from, y - 21);
    circle(kit, x, y, 71, 1.4, 0.45);
    circle(kit, x, y, 58, 1.9, 0.9);
    arrow(kit, x, y);
    return { file, ring: [x - 38, y - 38, 76, 76], badge: badge(kit, "rclick", x, y) };
  } },
  "mouse-menu-open": { size: [176, 143], by: 1.35, each: true, draw: (kit) => {
    const { tones, wide, rtl, lang } = kit;
    const { menu: lines } = SHOWN[lang];
    const mirror = (x, w = 0) => (rtl ? wide - x - w : x);
    const [x, y, broad] = [mirror(28), 27, 96];
    const file = sheet(kit, mirror(9, 34), 6);
    const menu = [mirror(28, broad), y, broad, 26 * lines.length];
    plainBox(kit, menu, tones.key, 1);
    // The rows' words begin clear of the pointer, which stands on the menu's corner.
    const from = mirror(48);
    lines.forEach((line, n) => sayAt(kit, line, from, y + 26 * (n + 0.5), rtl ? "right" : "left"));
    circle(kit, x, y, 42, 1.4, 0.6);
    arrow(kit, x, y);
    return { menu, open: [menu[0], y, broad, 26], burst: [x - 27, y - 27, 54, 54], file };
  } },
  "mouse-carry": { size: [368, 150], by: 2, each: true, draw: (kit) => {
    const { pen, wide, high, rtl, lang } = kit;
    const y = 32;
    const mirror = (left, w) => (rtl ? wide - left - w : left);
    const to = folder(kit, mirror(138, 38), y - 17);
    // The file's old place is pale, and the file goes with the pointer.
    pen.globalAlpha = 0.35;
    const from = sheet(kit, mirror(12, 34), y - 21);
    pen.globalAlpha = 0.8;
    const x = rtl ? 70 : 86;
    const file = sheet(kit, x - 19, y - 21);
    pen.globalAlpha = 1;
    arrow(kit, x, y);
    return { folder: to, from, file, badge: badge(kit, "grab", x, y, namesIn(lang, "mouse-grab")[1]) };
  } },
  "mouse-dropped": { size: [176, 104], by: 1.692, draw: (kit) => {
    const [x, y] = [kit.wide / 2, kit.high / 2];
    const file = sheet(kit, x - 15, y - 24);
    const to = folder(kit, x - 19, y - 12);
    arrow(kit, x + 2, y + 4);
    return { folder: to, file };
  } },
  "mouse-text": { size: [368, 120], by: 1.9, each: true, draw: (kit) => {
    const { pen, tones, wide, rtl, lang } = kit;
    const [before, marked, after] = SHOWN[lang].line;
    const [first, long] = [before, marked].map((part) => pen.measureText(part).width);
    const full = pen.measureText(before + marked + after).width;
    const start = (wide - full) / 2;
    const [x, y] = [rtl ? wide - start - first - long : start + first, 22];
    pen.fillStyle = tones.on;
    pen.globalAlpha = 0.3;
    pen.fillRect(x, y - 9, long, 18);
    pen.globalAlpha = 1;
    sayAt(kit, before + marked + after, rtl ? wide - start : start, y, rtl ? "right" : "left");
    const end = rtl ? x : x + long;
    // The pointer over a text is a thin bar.
    for (const [left, top, w, h] of [[end - 0.6, y - 9, 1.2, 18], [end - 3, y - 9.6, 6, 1.2], [end - 3, y + 8.4, 6, 1.2]]) {
      pen.fillStyle = tones.ink;
      pen.fillRect(left, top, w, h);
    }
    const holding = badge(kit, "grab", end, y, namesIn(lang, "mouse-grab")[1]);
    return { from: [rtl ? x + long - 1 : x, y - 9, 2, 18], text: [x, y - 9, long, 18], to: [end - 1, y - 9, 2, 18], badge: holding };
  } },
  // The first file stands where a line of the language begins.
  "mouse-files": { size: [368, 116], by: 2, each: true, draw: (kit) => {
    const { pen, tones, wide, rtl } = kit;
    const at = (n) => (rtl ? wide / 2 + 47 - n * 42.7 : wide / 2 - 81 + n * 42.7);
    const boxes = [0, 1, 2, 3].map((n) => {
      const chosen = n % 2 === 0;
      const box = [at(n) - 4, 5, 42, 50];
      if (chosen) {
        pen.globalAlpha = 0.3;
        plainBox(kit, box, tones.on);
        pen.globalAlpha = 1;
      }
      sheet(kit, at(n), 9);
      return box;
    });
    arrow(kit, at(2) + 19, 31);
    return { first: boxes[0], second: boxes[2] };
  } },
});
