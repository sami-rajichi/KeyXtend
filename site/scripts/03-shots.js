// The pictures of the app. The page keeps each once, at its end and as a text, so that the browser reads none before a
// page that shows it comes near.

// The data of the picture in the text `kept`.
function dataOf(kept) {
  return / href="([^"]+)"/.exec(kept.textContent)[1];
}

// Puts an image in the place of the drawing `shot`: a pen draws no other. It has its size from the page, as the browser
// reads it only a moment later, and nothing on the page may move then.
function asImage(shot) {
  const kept = document.getElementById(`kept-${shot.querySelector("use").getAttribute("href").slice(1)}`);
  const image = make(shot.getAttribute("class"), "img");
  [image.width, image.height] = kept.dataset.size.split(" ");
  // On a page that opens it is there at once.
  Object.assign(image, { alt: shot.getAttribute("aria-label"), decoding: "sync", src: dataOf(kept) });
  shot.replaceWith(image);
  return image;
}

// Makes the pictures on `part` of the page that are not made yet. The browser has read them a moment later.
const shotsIn = (part) => [...part.querySelectorAll(".shot > svg")].map(asImage);
