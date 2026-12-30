// Holds the frames back while the graphics card is behind, as `keep_up` in vendor/bevy_render does on a desktop. A page can't
// wait for the card, so here no frame begins while three are still being drawn.
//
// Without it up to 60 pile up in Chrome. Each key press then shows late, and when Chrome has no room left for more, the page
// stands still in the middle of a frame.
//
// Chrome only looks whether a frame is drawn when the page sends it something, or else after up to a tenth of a second. Three
// were then found drawn at once, the next three began one right after the other, and that went on for ever: three quick
// ones and a long wait. So while a frame is held back the page keeps nudging Chrome.

const MOST_UNDERWAY = 3;
// Milliseconds between two nudges.
const NUDGES = 4;

let underway = 0, queue, waiting;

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
    if (underway >= MOST_UNDERWAY) {
      waiting = frame;
      nudges = setTimeout(nudge, NUDGES);
      return;
    }
    step(performance.now());
    if (queue) {
      underway++;
      queue.onSubmittedWorkDone().then(drawn, drawn);
    }
  };
  id = screen.ask(frame);
  frame.id = id;
  return id;
};
window.cancelAnimationFrame = (id) => {
  if (waiting?.id === id) {
    waiting = undefined;
    clearTimeout(nudges);
  }
  screen.cancel(id);
};
