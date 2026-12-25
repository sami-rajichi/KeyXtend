// What the page gives the script: the themes' colours, the app's icon with its own colours, and the signs.

// The parts of the app's icon in the order its drawing fills them, back to front.
const ICON_PARTS = ["kSide", "kFront", "kTop", "kCatch", "kInk", "xSide", "xFront", "xTop", "xCatch", "xInk"];

// The icon's colours, read from the picture itself, so they are written in one file only.
function iconColours(picture) {
  const drawing = atob(picture.src.split(",")[1]);
  const fills = [...drawing.matchAll(/fill="(#[0-9A-Fa-f]{6})"/g)].map((found) => found[1]);
  return Object.fromEntries(ICON_PARTS.map((part, n) => [part, fills[n]]));
}

// All of it, once the signs and the fonts are ready to draw with.
async function given() {
  const colours = JSON.parse(document.getElementById("colours").textContent);
  const picture = document.querySelector("[data-page=title] .mark");
  const signs = [...document.querySelectorAll("#signs img")];
  await Promise.all([picture, ...signs].map((img) => img.decode()));
  await Promise.all([...document.fonts].map((font) => font.load()));
  const pictures = Object.fromEntries(signs.map((img) => [img.dataset.sign, img]));
  return { ...colours, icon: iconColours(picture), picture, pictures };
}
