// The system the browser names, so that the reader's own download stands out. It is asked for on the spot, and neither
// kept nor sent.

// What a browser's own words hold for each, the first that fits: a phone's name Linux too. The last two are the systems and
// processors the files are for, as far as these words tell; Windows 10 and 11 have the same.
const SYSTEMS = { phone: /android|iphone|ipad|ipod|mobile/i, windows: /windows nt 10/i, linux: /linux x86_64/i };

// The system that `browser` names: `windows`, `linux`, `phone`, or null for any other.
function systemOf({ userAgent, maxTouchPoints }) {
  // A tablet of Apple's calls itself a Mac, which has no screen to touch.
  if (/macintosh/i.test(userAgent) && maxTouchPoints > 1) return "phone";
  return Object.entries(SYSTEMS).find(([, words]) => words.test(userAgent))?.[0] ?? null;
}

// Shows in `box` the lines that are for the system `own` alone, the reader's.
function greet(box, own = systemOf(navigator)) {
  for (const line of box.querySelectorAll("[data-own]")) line.hidden = line.dataset.own !== own;
}
