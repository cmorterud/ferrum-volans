// The game's way to the speakers (crates/mech-app/src/sound/page.rs calls these). The sounds are worked out in a worker and
// mixed in the thread that the browser has for sound, so a slow frame of the game is never heard.
const program = new URL("./mech_speakers.wasm", import.meta.url);
let context, node, module;
// What the mixer is told before it is there.
let early = [];
// By theme, or -1 for all that plays once: true once the mixer has it, false if that failed, and null if nobody tries again.
const made = new Map();

const tell = (what, hand = []) => (node ? node.port.postMessage(what, hand) : early.push([what, hand]));

async function start() {
  const [compiled] = await Promise.all([module, context.audioWorklet.addModule(new URL("./mixing.js", import.meta.url))]);
  node = new AudioWorkletNode(context, "mixing", {
    numberOfInputs: 0, outputChannelCount: [2], processorOptions: { module: compiled },
  });
  node.port.onmessage = ({ data }) => made.set(data, true);
  node.onprocessorerror = () => console.warn("the sound has stopped: its thread failed");
  node.connect(context.destination);
  for (const [what, hand] of early) tell(what, hand);
  early = [];
}

const speakers = {
  open() {
    if (!window.AudioWorkletNode) throw new Error("this browser can't mix sound in a thread of its own");
    context = new AudioContext({ latencyHint: "interactive" });
    module = WebAssembly.compileStreaming(fetch(program));
    start().catch((why) => console.warn(`playing without sound: ${why}`));
    // No browser plays anything before somebody has touched the page. And a page that isn't seen is quiet.
    const wake = () => document.hidden || context.state === "running" || context.resume();
    for (const event of ["pointerdown", "keydown", "touchend"]) addEventListener(event, wake, { capture: true, passive: true });
    document.addEventListener("visibilitychange", () => (document.hidden ? context.suspend() : wake()));
  },
  // Each gets a worker of its own, which gives its memory back when it goes.
  async make(what) {
    if (made.get(what) === false) made.set(what, null);
    if (made.has(what)) return;
    const worker = new Worker(new URL("./making.js", import.meta.url));
    const over = (failed) => {
      worker.terminate();
      if (failed) made.set(what, false);
    };
    worker.onerror = () => over(true);
    worker.onmessage = ({ data: { head, body } }) => {
      over(!head);
      if (head) tell({ what, head, body }, [head.buffer, body.buffer]);
    };
    try {
      worker.postMessage({ module: await module, what });
    } catch {
      over(true);
    }
  },
  // 1 once it is there, 0 as long as it isn't, and -1 if it never will be.
  has: (what) => ({ true: 1, false: -1 })[made.get(what)] ?? 0,
  play: (words) => tell({ play: words }, [words.buffer]),
  // Only the last ones count, so they aren't kept for later.
  set: (words) => node && tell({ set: words }, [words.buffer]),
  score: (theme) => tell({ score: theme }),
  forget: (theme) => (made.delete(theme), tell({ forget: theme })),
  // How many samples have been heard.
  played: () => (context ? context.currentTime * context.sampleRate : 0),
};
window.speakers = speakers;
