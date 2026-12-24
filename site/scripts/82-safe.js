// What follows a fault: the plain text, whatever went wrong, and nothing of the book over it.

// `run`, with the plain text for a reader who would else have a dead book.
const safely = (run) => (...given) => {
  try {
    return run(...given);
  } catch (why) {
    Book.fail(why);
    return undefined;
  }
};

// The clock `clock`, whose frames and errands are safe too.
const safeClock = (clock) => ({
  now: () => clock.now(),
  after: (ms, run) => clock.after(ms, safely(run)),
  frame: (run) => clock.frame(safely(run)),
});

// Takes everything of the book off the page, also what a half-built one left there.
function clearDesk() {
  for (const part of document.querySelectorAll("canvas, .notches")) part.remove();
  emptyStock();
}
