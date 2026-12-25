// The plainest stand-ins, for pictures whose real ones are not taken yet: an even grey box of the right size, whose marks
// lie where the app's things will. Nothing is drawn in them, only its words are measured.

const BUTTON = 32;

// The words in bold in the `n`th of the steps and notes of `page`, without the step's number.
const inStep = (lang, page, n) => [...document.querySelectorAll(`#${lang}-${page} :is(.steps li, .notes p)`)][n - 1].querySelectorAll("b:not(.step), strong, .way");
const wordIn = (lang, page, n, at = 0) => [...inStep(lang, page, n)].at(at).textContent;

const wideAs = ({ pen }, words) => pen.measureText(words).width;
// How wide a button of the app is: its words beside a sign, or round with a sign alone.
const buttonWide = (kit, words) => (words ? wideAs(kit, words) + 42 : BUTTON);

// The boxes of buttons side by side, `gap` apart: from `x` on, or up to `end`.
function buttonsFrom(kit, x, y, names, gap = 8) {
  return names.map((words) => {
    const box = [x, y, buttonWide(kit, words), BUTTON];
    x += box[2] + gap;
    return box;
  });
}
const buttonsTo = (kit, end, y, names, gap = 8) =>
  buttonsFrom(kit, end - names.reduce((sum, words) => sum + buttonWide(kit, words) + gap, -gap), y, names, gap);

// A grey picture whose `marks` lie in the app's units from its upper left corner on. `parts` gives those it shows of
// something wider, by the picture's room, the side a language begins at, and what it measures.
const grey = (size, by, marks, parts = null) => ({ size, by, each: true, draw: (kit) => {
  const { pen, tones, wide, high, rtl } = kit;
  pen.fillStyle = tones.soft;
  pen.fillRect(0, 0, wide, high);
  return partly(kit, parts ? parts(wide, rtl, kit) : [[0, wide]], marks);
} });
// The free room of a row between `from` and `to`, whose upper edge is at `y`: a step's number stands in its middle.
const amidRoom = ([from, to], y) => [(from + to) / 2 + 14, y + 4, 40, 38];
