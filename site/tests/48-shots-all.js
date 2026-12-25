// The windows in which the stand-ins of every chapter are drawn: one for each language and look.
const STAND_INS = {};
for (const [name, one] of Object.entries(PICTURES)) {
  for (const lang of one.each ? ["en", "fr", "ar"] : ["all"]) {
    for (const look of ["day", "evening"]) {
      const room = `${name}-${lang}-${look}`;
      STAND_INS[room] = { wide: one.size[0], high: one.size[1], sharp: SHARP, dark: look === "evening" };
      const run = async () => {
        await Book.ready;
        Book.leave();
        Book.fault = null;
        const drawn = one.draw(kitFor(lang, look === "evening", one));
        await painted();
        const marks = Object.fromEntries(Object.entries(drawn).map(([mark, box]) => [mark, box.map((v) => Math.round(v * one.by * SHARP))]));
        return [{ name: room, shot: { name, lang, look, size: one.size.map((v) => v * SHARP), scale: SHARP, real: false, marks } }];
      };
      Tests.all.standIns.push({ name: room, room, run });
    }
  }
}

test("each stand-in is as large on the page as the picture of the running app", ["wide"], async () => {
  const other = [];
  for (const [name, { size, each }] of Object.entries(PICTURES)) {
    const kept = document.getElementById(`kept-shot-${name}-${each ? "en" : "all"}-day`).textContent;
    const found = ["width", "height"].map((side) => Number(new RegExp(` ${side}="([^"]+)"`).exec(kept)[1]));
    if (found.some((v, n) => Math.abs(v - size[n]) > 1)) other.push(`${name}: ${size.join("×")} for ${found.join("×")}`);
  }
  same(other, [], "the stand-ins of another size");
});
