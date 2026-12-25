// The sounds of the book: paper, made in the page itself, and keys, as the app's own recording has them. All are off
// until the reader turns them on.

const PAPER_SOUND = {
  // How loud a leaf and the cover are, of 1, and how long their sound is, in seconds.
  leaf: { loud: 0.16, long: 0.42, bright: [0.5, 0.16] },
  cover: { loud: 0.22, long: 0.6, bright: [0.16, 0.05] },
  // Where the rustle is loudest, as a share of its length.
  peak: 0.3,
};
const KEY_SOUND = {
  // The takes of the app's key on the page, which are heard in turn.
  takes: "[id^=sound-key-]",
  // What looks like a key, and how loud it is, of the recording: less where a page turns with it, so that both are one.
  loud: { ".book :is([data-key], [data-cap], .get, [data-do=copy]), .reading .bar > button": 0.28, ".book :is(.notches, .contents) a": 0.2 },
};

// A rustle of `long` seconds with `rate` samples a second: noise that swells and dies away, and grows duller.
function rustle(rate, { long, loud, bright }) {
  const out = new Float32Array(Math.round(rate * long));
  const { peak } = PAPER_SOUND;
  let [soft, slow] = [0, 0];
  for (let n = 0; n < out.length; n += 1) {
    const t = n / out.length;
    const swell = step(0, peak, t) * (1 - step(peak, 1, t)) * (0.55 + 0.45 * noise(t * 26, 3));
    const raw = chance(n, 7) * 2 - 1;
    soft += (raw - soft) * mix(...bright, t);
    slow += (soft - slow) * 0.02;
    out[n] = (soft - slow) * swell * loud * 2;
  }
  return out;
}

// The samples of the take in the text `kept`, 16 bits each with the low half first, from -1 to 1.
function takeOf(kept) {
  const bytes = new DataView(Uint8Array.from(atob(kept.textContent), (one) => one.charCodeAt(0)).buffer);
  return Float32Array.from({ length: bytes.byteLength / 2 }, (_, n) => bytes.getInt16(2 * n, true) / 0x8000);
}

// How loud the key `what` is; nothing for what does not look like one.
const loudOf = (what) => Object.entries(KEY_SOUND.loud).find(([keys]) => what.matches(keys))?.[1];

class BookSound {
  constructor(make = () => new AudioContext()) {
    this.make = make;
    this.on = false;
    this.made = {};
    // The sounds of paper asked for, each with its beginning.
    this.asked = [];
    // How many keys were heard.
    this.pressed = 0;
  }

  // Turns it on or off. A browser without sound stays quiet.
  turn(on) {
    this.on = on;
    if (on && this.context === undefined) this.quietly(() => (this.context = this.make()));
  }

  // Does `run`, which needs sound; a browser that refuses it stays quiet from then on.
  quietly(run) {
    try {
      run();
    } catch {
      this.context = null;
    }
  }

  // Plays the sound of each of `moves` when it begins.
  play(moves) {
    this.hush();
    if (!this.on || !this.context) return;
    const [first] = moves;
    this.quietly(() => {
      for (const { kind, start } of moves) this.one(kind === "turning" ? "leaf" : "cover", (start - first.start) / 1000);
    });
  }

  one(kind, later) {
    const { context } = this;
    this.made[kind] ??= this.record(rustle(context.sampleRate, PAPER_SOUND[kind]));
    const at = context.currentTime + later;
    this.asked.push({ source: this.start(this.made[kind], context.destination, at), at });
  }

  // Plays the next take of a key at once if `what`, which was pressed, looks like one.
  press(what) {
    const loud = loudOf(what);
    if (!loud || !this.on || !this.context) return;
    this.quietly(() => {
      const { context } = this;
      this.made.key ??= [...document.querySelectorAll(KEY_SOUND.takes)].map((kept) => this.record(takeOf(kept), Number(kept.dataset.rate)));
      const gain = context.createGain();
      gain.gain.value = loud;
      gain.connect(context.destination);
      this.start(this.made.key[this.pressed % this.made.key.length], gain, context.currentTime);
      this.pressed += 1;
    });
  }

  // Plays `buffer` through `into` from the time `at`.
  start(buffer, into, at) {
    const source = this.context.createBufferSource();
    source.buffer = buffer;
    source.connect(into);
    source.start(at);
    return source;
  }

  // Takes back the paper that has not begun, as its move was cut short.
  hush() {
    for (const { source, at } of this.asked) if (at > this.context?.currentTime) source.stop();
    this.asked = [];
  }

  record(samples, rate = this.context.sampleRate) {
    const buffer = this.context.createBuffer(1, samples.length, rate);
    buffer.copyToChannel(samples, 0);
    return buffer;
  }
}
