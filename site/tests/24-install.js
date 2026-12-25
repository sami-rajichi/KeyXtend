// The lesson that installs: the installer's own pages, in the reader's language.

// The words between the quotation marks of `text`, in their order.
const quoted = (text) => [...text.matchAll(/[“«]\s*(.+?)\s*[”»]/g)].map(([, words]) => words);

test("the lesson that installs shows the installer's pages for its last three steps, and tells their words", ["wide"], async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-start-install` });
    allReady();
    const lesson = (what) => [...document.querySelectorAll(`#${lang} :is([data-page=start-install], [data-with=start-install]) ${what}`)];
    same(lesson(".spot").map((spot) => spot.dataset.step), ["3", "4", "5"], `${lang}: the steps with a picture`);
    const [signIn, powers, finish] = lesson(".shot > .day").map((image) => image.alt);
    const steps = lesson(".steps li").map((step) => step.textContent);
    // What one clicks there has one name, the installer's, in the step and in what is told of its picture.
    same([signIn, powers, finish].map((said) => quoted(said).length), [2, 3, 2], `${lang}: the names on the pictures`);
    for (const [n, names] of [[2, quoted(signIn).slice(1)], [3, quoted(powers)], [4, quoted(finish).slice(1)]]) {
      for (const name of names) holds(steps[n].includes(name), `${lang}: step ${n + 1} does not name “${name}”`);
    }
  }
});
