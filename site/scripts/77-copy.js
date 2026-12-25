// The Copy key of a command. One finger cannot mark words in the book, so it does all by itself, also on a page from a
// disk, where a browser may give no clipboard.

// How long the key says that it has copied, in milliseconds.
const COPIED = 2200;

// Puts `text` on the clipboard, and says whether the browser let it.
async function toClipboard(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return copyMarked(text);
  }
}

// The older way: marks the text in a field that is there for this moment alone, and gives the focus back.
function copyMarked(text) {
  const focus = document.activeElement;
  const field = make("field", "textarea");
  Object.assign(field, { value: text, readOnly: true });
  document.body.append(field);
  field.focus({ preventScroll: true });
  field.select();
  try {
    return document.execCommand("copy");
  } catch {
    return false;
  } finally {
    field.remove();
    focus?.focus({ preventScroll: true });
  }
}

// What the Copy key `key` does: it says for a moment that it is done, or what else helps. `clock` counts the time.
async function copyBy(key, clock) {
  const { box, told, whole } = partsOfCopy(key);
  const done = await toClipboard(box.querySelector("code").textContent);
  const [, word] = key.children;
  key.classList.toggle("done", done);
  box.classList.toggle("refused", !done);
  told.textContent = done ? word.textContent : told.dataset.refused;
  whole.hidden = done;
  const turn = (copyBy.turn = {});
  // A click in between begins the time anew.
  if (done) clock.after(COPIED, () => turn === copyBy.turn && letGo(key));
  return done;
}

// What belongs to the Copy key `key`: its box, what is told, and the way to the whole command.
function partsOfCopy(key) {
  const box = key.closest(".command");
  return { box, told: box.querySelector("output"), whole: box.querySelector("[data-do=whole]") };
}

// The key is as before it was pressed.
function letGo(key) {
  const { box, told, whole } = partsOfCopy(key);
  key.classList.remove("done");
  box.classList.remove("refused");
  told.textContent = "";
  whole.hidden = true;
}
