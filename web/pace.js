// Holds the frames back while the graphics card is behind, as `keep_up` in vendor/bevy_render does on a desktop. A page can't
// wait for the card, so here no frame begins while three are still being drawn.
//
// Without it up to 60 pile up in Chrome. Each key press then shows late, and when Chrome has no room left for more, the page
// stands still in the middle of a frame.

const MOST_UNDERWAY = 3;

let underway = 0, queue, waiting;

const ask = GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice = async function (wish) {
  const device = await ask.call(this, wish);
  queue = device.queue;
  return device;
};

const drawn = () => {
  underway--;
  const frame = waiting;
  waiting = undefined;
  frame?.(performance.now());
};

const screen = {
  ask: window.requestAnimationFrame.bind(window),
  cancel: window.cancelAnimationFrame.bind(window),
};
window.requestAnimationFrame = (step) => {
  let id = 0;
  const frame = (at) => {
    if (underway >= MOST_UNDERWAY) {
      frame.id = id;
      waiting = frame;
      return;
    }
    step(at);
    if (queue) {
      underway++;
      queue.onSubmittedWorkDone().then(drawn, drawn);
    }
  };
  id = screen.ask(frame);
  return id;
};
window.cancelAnimationFrame = (id) => {
  if (waiting?.id === id) waiting = undefined;
  screen.cancel(id);
};
