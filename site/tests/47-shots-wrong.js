// The stand-ins of the chapter When something goes wrong: a banner about a tool that stopped, a grey key with its label, the
// icon's menu with the pointer on its last row, and the row of Settings that leads to the page for problems.

// What the page `page` names in its paragraphs, in their order.
const toldIn = (lang, page) => [...document.querySelectorAll(`#${lang}-${page} > p :is(b, strong, .way)`)].map((one) => one.textContent);

// The menu of the icon with the pointer on Quit. The mark is the half of that row with its word: the number stands at its
// end, between the word and the pointer.
const quitMenu = menuOf(4, "quit", (lang) => namesIn(lang, "wrong-still").at(-1));

Object.assign(PICTURES, {
  "wrong-banner": bannerOf("wrong-how", ["retry", "ok"], 44, 1, (lang) => toldIn(lang, "wrong-how")),
  "wrong-grey": { size: [176, 104], by: 1.692, each: true, draw: (kit) => {
    const { pen, tones, wide } = kit;
    ground(kit);
    for (const x of [-6.5, 74.2]) flatCap(kit, [x, 8, 36.3, 27]);
    pen.globalAlpha = 0.35;
    const key = flatCap(kit, [33.9, 8, 36.3, 27], "rclick");
    pen.globalAlpha = 1;
    plainBox(kit, [14, 40, wide - 28, 17], tones.key, 4);
    bar(kit, 21, 48.5, wide - 42);
    arrow(kit, 58, 22);
    return { key };
  } },
  "wrong-tray-quit": { ...quitMenu, draw: (kit) => {
    const { menu, quit: [x, y, w, h] } = quitMenu.draw(kit);
    return { menu, quit: [x, y, w / 2, h] };
  } },
  "wrong-problems": rowOf("wrong-tell", -1, (kit, end, y) => {
    const drawn = button(kit, end, y);
    arrow(kit, end - 22, y + 3);
    return drawn;
  }),
});
