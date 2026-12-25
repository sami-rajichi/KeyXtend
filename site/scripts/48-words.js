// The words, pictures and small marks of a live page, drawn where they stand on it, for the leaf that turns. A page's
// places are read once; after that a new picture costs only its letters.

// What has a colour or a line of its own: the steps' numbers, the lines on a picture, and a list's rules.
const BOXED = ".step, .spot, .line, dl > div, .ways a";

// The lines of a text as they stand: for each its words and its place.
function linesOf(node) {
  const range = document.createRange();
  const lines = [];
  const text = node.data;
  for (let n = 0; n < text.length; n += 1) {
    range.setStart(node, n);
    range.setEnd(node, n + 1);
    const box = range.getBoundingClientRect();
    const last = lines[lines.length - 1];
    // A line begins and ends with a letter, whatever stands between it and the next words.
    if (text[n].trim() === "") {
      if (last) last.words += " ";
      continue;
    }
    if (last && Math.abs(last.top - box.top) < 2) {
      last.words += text[n];
      last.left = Math.min(last.left, box.left);
      last.right = Math.max(last.right, box.right);
    } else {
      lines.push({ words: text[n], left: box.left, right: box.right, top: box.top, bottom: box.bottom });
    }
  }
  return lines;
}

// How far the letters' foot lies below the middle of their line, by font. The page says it, as not every pen can.
const FEET = new Map();

function footOf(font) {
  if (!FEET.has(font)) {
    const line = document.body.appendChild(make("probe", "span"));
    line.style.font = font;
    line.textContent = "x";
    const foot = line.appendChild(make("", "i"));
    const range = document.createRange();
    range.selectNode(line.firstChild);
    const { top, bottom } = range.getBoundingClientRect();
    FEET.set(font, foot.getBoundingClientRect().bottom - (top + bottom) / 2);
    line.remove();
  }
  return FEET.get(font);
}

// The lines of the text `node` in units from the page's corner, each with its letters' look.
function textAt(node, corner, u) {
  // What the page does not show has no place on it.
  if (node.parentElement.getClientRects().length === 0) return [];
  const style = getComputedStyle(node.parentElement);
  const rtl = style.direction === "rtl";
  const size = parseFloat(style.fontSize);
  const font = `${style.fontWeight} ${size}px ${style.fontFamily}`;
  const underlined = style.textDecorationLine === "underline";
  return linesOf(node).flatMap(({ words, left, right, top, bottom }) => {
    const foot = (top + bottom) / 2 + footOf(font);
    const line = {
      words: words.trim(), rtl,
      font: `${style.fontWeight} ${size / u}px ${style.fontFamily}`,
      gap: style.letterSpacing === "normal" ? "0px" : `${parseFloat(style.letterSpacing) / u}px`,
      colour: style.color,
      x: ((rtl ? right : left) - corner.left) / u,
      y: (foot - corner.top) / u,
    };
    if (!underlined) return [line];
    const [under, thick] = [style.textUnderlineOffset, style.textDecorationThickness].map((v) => parseFloat(v) || 1);
    return [inPage({ left, right, top: foot + under, bottom: foot + under + thick }, corner, u, { fill: style.textDecorationColor }), line];
  });
}

// A box of the window in units from the page's corner, with what it is filled with or lined by.
const inPage = ({ left, right, top, bottom }, corner, u, look) => ({ x: (left - corner.left) / u, y: (top - corner.top) / u, w: (right - left) / u, h: (bottom - top) / u, ...look });

// What `element` itself is painted with: its ground, a line around it, or one over it.
function boxAt(element, corner, u) {
  const box = element.getBoundingClientRect();
  if (box.width === 0) return [];
  const style = getComputedStyle(element);
  const [over, under] = [style.borderTopWidth, style.borderBottomWidth].map(parseFloat);
  const round = parseFloat(style.borderTopLeftRadius) / u;
  const painted = [];
  if (!/^rgba\(.*, 0\)$/.test(style.backgroundColor)) painted.push(inPage(box, corner, u, { fill: style.backgroundColor, round }));
  if (over > 0 && under > 0) painted.push(inPage(box, corner, u, { edge: style.borderTopColor, thick: over / u, round }));
  else if (over > 0) painted.push(inPage({ ...box.toJSON(), bottom: box.top + over }, corner, u, { fill: style.borderTopColor }));
  return painted;
}

// All that stands on `page`, in units from its corner. The page must be laid out, seen or not.
function wordsOf(page, u) {
  const corner = page.getBoundingClientRect();
  const all = [];
  const walk = document.createTreeWalker(page, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    if (node.nodeType === Node.TEXT_NODE) all.push(...textAt(node, corner, u));
    else if (node instanceof HTMLImageElement || node instanceof HTMLCanvasElement) {
      const box = node.getBoundingClientRect();
      if (box.width > 0) all.push(inPage(box, corner, u, { picture: node, faded: node.matches(".shot > img") }));
    } else if (node.matches(BOXED)) all.push(...boxAt(node, corner, u));
  }
  return all;
}

// How wide a picture is that can be drawn: 0 for one the browser has not read, which would end the drawing.
const drawnWide = (picture) => picture.naturalWidth ?? picture.width;

// Draws a picture or what an element is painted with.
function layBox(pen, { picture, faded, fill, edge, thick = 0, round = 0, x, y, w, h }) {
  if (picture) {
    if (drawnWide(picture) > 0) pen.drawImage(faded ? fadedPicture(picture, w, h) : picture, x, y, w, h);
    return;
  }
  const half = thick / 2;
  boxPath(pen, x + half, y + half, w - thick, h - thick, Math.max(0, round - half));
  pen.fillStyle = fill;
  pen.strokeStyle = edge;
  pen.lineWidth = thick;
  if (edge) pen.stroke();
  else pen.fill();
}

// A box with round corners as the pen's path.
function boxPath(pen, x, y, w, h, round) {
  pen.beginPath();
  pen.moveTo(x + round, y);
  for (const [toX, toY, onX, onY] of [[x + w, y, x + w, y + h], [x + w, y + h, x, y + h], [x, y + h, x, y], [x, y, x + w, y]]) pen.arcTo(toX, toY, onX, onY, round);
  pen.closePath();
}

// The picture of a page with its edges faded, as the style fades them; it stands w×h units large.
function fadedPicture(picture, w, h) {
  const [wide, high] = [picture.naturalWidth, picture.naturalHeight];
  const canvas = canvasOf(wide, high);
  const pen = canvas.getContext("2d");
  pen.drawImage(picture, 0, 0);
  pen.globalCompositeOperation = "destination-in";
  for (const [toX, toY, size] of [[wide, 0, w], [0, high, h]]) {
    const fade = pen.createLinearGradient(0, 0, toX, toY);
    const share = LOOK.fade / size;
    for (const [at, there] of [[0, 0], [share, 1], [1 - share, 1], [1, 0]]) fade.addColorStop(at, `rgba(0, 0, 0, ${there})`);
    pen.fillStyle = fade;
    pen.fillRect(0, 0, wide, high);
  }
  return canvas;
}

// Draws them on a pen that draws in units with the page's corner at its own.
function layWords(pen, words) {
  for (const one of words) {
    if (one.picture || !one.words) {
      layBox(pen, one);
      continue;
    }
    pen.font = one.font;
    pen.letterSpacing = one.gap;
    pen.direction = one.rtl ? "rtl" : "ltr";
    pen.textAlign = one.rtl ? "right" : "left";
    pen.fillStyle = one.colour;
    pen.fillText(one.words, one.x, one.y);
  }
}
