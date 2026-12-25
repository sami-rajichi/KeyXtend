// The stand-in of the chapter About: the upper part of the page About of Settings.

// How wide the place after the version is, where its number stands, in the app's units.
const AFTER = 19;

// The first card of that page: the app's icon, bars for its name and its version, and the button `look` at its end. Gives
// the boxes of the version, with the place after it, and of the button.
function aboutCard(kit, [left, top, , high], look) {
  const { pen, tones, rtl, wide } = kit;
  const middle = top + high / 2;
  plainBox(kit, [left + 14, middle - 23, 46, 46], tones.on, 8);
  sayAt(kit, "X", left + 37, middle + 1, "center", tones.onInk);
  const long = pen.measureText(look).width + 24;
  const now = flatCap(kit, [wide - 13 - long, middle - 19, long, 38]);
  sayAt(kit, look, now[0] + long / 2, middle, "center");
  const [name, version] = [96, 64].map((width) => (rtl ? now[0] - 14 - width : left + 74));
  bar(kit, name, middle - 9, 96);
  bar(kit, version, middle + 11, 64);
  return { version: [version - (rtl ? AFTER : 0), middle + 3, 64 + AFTER, 16], now };
}

// A switch that is on, with no pointer on it.
function quietSwitch(kit, end, y) {
  plainBox(kit, [end - 44, y - 11, 44, 22], kit.tones.on, 11);
  plainBox(kit, [end - 17, y - 6, 12, 12], kit.tones.onInk, 6);
  bar(kit, end - 80, y, 22);
  return { from: end - 124, marks: {} };
}

Object.assign(PICTURES, {
  "about-page": { size: [368, 202], by: 0.84, each: true, draw: (kit) => {
    const [, , , , look, maker] = saidOn(kit.lang, "about-page");
    const [card, , made] = rowsAt(kit, [[null, quietSwitch], [null, quietSwitch], [maker, pusher]]);
    plainBox(kit, card.card, kit.tones.key);
    const marks = aboutCard(kit, card.card, look);
    arrow(kit, made.button[0] + 70, made.button[1] + 24);
    return { ...marks, maker: made.button };
  } },
});
