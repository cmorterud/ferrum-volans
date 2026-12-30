// Holds the frames back while the graphics card is behind, as `keep_up` in vendor/bevy_render does on a desktop. A page can't
// wait for the card, so here no frame begins while three are still being drawn.
//
// Without it up to 60 pile up in Chrome. Each key press then shows late, and when Chrome has no room left for more, the page
// stands still in the middle of a frame.
//
// Chrome only looks whether a frame is drawn when the page sends it something, or else after up to a tenth of a second. Three
// were then found drawn at once, the next three began one right after the other, and that went on for ever: three quick
// ones and a long wait. So while a frame is held back the page keeps nudging Chrome, and frames are kept apart.

const MOST_UNDERWAY = 3;
// No frame begins sooner after the one before than this share of the time that they take on average. Less than all of it, or
// they could never get faster.
const APART = 0.8;
// How much each frame counts in that average.
const NEW = 0.1;
// Milliseconds between two nudges.
const NUDGES = 4;

let underway = 0, queue, waiting;
let last = 0, usual = 0;

const ask = GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice = async function (wish) {
  const device = await ask.call(this, wish);
  queue = device.queue;
  return device;
};

let nudges;
const nudge = () => {
  queue.submit([]);
  nudges = setTimeout(nudge, NUDGES);
};

const drawn = () => {
  underway--;
  const frame = waiting;
  waiting = undefined;
  clearTimeout(nudges);
  frame?.();
};

const screen = {
  ask: window.requestAnimationFrame.bind(window),
  cancel: window.cancelAnimationFrame.bind(window),
};
window.requestAnimationFrame = (step) => {
  let id = 0;
  const frame = () => {
    const now = performance.now();
    if (underway >= MOST_UNDERWAY) {
      waiting = frame;
      nudges = setTimeout(nudge, NUDGES);
      return;
    }
    const early = last + APART * usual - now;
    // A card with nothing to do isn't kept waiting.
    if (underway > 0 && early > 1) {
      frame.later = setTimeout(frame, early);
      later = frame;
      return;
    }
    later = undefined;
    // A pause isn't a frame.
    usual += NEW * (Math.min(now - last, 100) - usual);
    last = now;
    step(now);
    if (queue) {
      underway++;
      queue.onSubmittedWorkDone().then(drawn, drawn);
    }
  };
  id = screen.ask(frame);
  frame.id = id;
  return id;
};
let later;
window.cancelAnimationFrame = (id) => {
  if (waiting?.id === id) {
    waiting = undefined;
    clearTimeout(nudges);
  }
  if (later?.id === id) clearTimeout(later.later);
  screen.cancel(id);
};
