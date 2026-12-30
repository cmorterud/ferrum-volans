// What compare.mjs, stutter.mjs, hear.mjs and start.mjs share: serving the browser build, and starting Chrome.
//
// They need playwright-core and Google Chrome. BROWSER_ARGS adds options for Chrome, CHANNEL picks another browser of
// Playwright's, and PLAYWRIGHT says where Playwright is.
import { createRequire } from "node:module";
import { createServer } from "node:http";
import { createReadStream, existsSync, statSync } from "node:fs";
import { join, normalize } from "node:path";

const { chromium } = createRequire(join(process.cwd(), "package.json"))(process.env.PLAYWRIGHT ?? "playwright-core");

const kinds = { html: "text/html", js: "text/javascript", wasm: "application/wasm", png: "image/png", jpg: "image/jpeg" };

/** Serves what build.sh made, with --bare or without, and the models from where they are. Returns the address. */
export async function serve(build, assets) {
  const server = createServer((request, response) => {
    const asked = normalize(new URL(request.url, "http://x").pathname);
    const path = asked === "/" ? "/index.html" : asked;
    const file = path.startsWith("/assets/mech_art/") ? join(assets, path.slice(17)) : join(build, path);
    if (!existsSync(file)) return response.writeHead(404).end();
    const kind = kinds[file.split(".").pop()] ?? "application/octet-stream";
    response.writeHead(200, { "content-type": kind, "content-length": statSync(file).size });
    createReadStream(file).pipe(response);
  }).listen(0, "127.0.0.1");
  await new Promise((done) => server.once("listening", done));
  return `http://127.0.0.1:${server.address().port}`;
}

/** Without these two every frame waits for the screen's next one. */
export const FREE = ["--disable-frame-rate-limit", "--disable-gpu-vsync"];

/** `folder` keeps what Chrome has prepared, so that only the first run has every shader still to compile. */
export const chrome = (folder, [width, height], args = []) =>
  chromium.launchPersistentContext(folder, {
    channel: (process.env.CHANNEL ?? "chrome") || undefined,
    headless: true,
    acceptDownloads: true,
    viewport: { width, height },
    args: [...args, ...(process.env.BROWSER_ARGS ?? "").split(" ").filter(Boolean)],
  });

/** A line of the game's log without its colours. */
export const plain = (text) => text.replace(/\x1b\[[0-9;]*m/g, "").replace(/%c|(color|background|font-weight|font-style): [^ ]+/g, "").trim();

/**
 * For `addInitScript`, so it runs before anything of the page. `S.frames` has a row for each frame once `S.on` is set: ms since
 * the one before, ms of the page's own work, and the calls in it that waited. `S.busy` adds up the work.
 */
export const watch = (drop) => {
  window.S = { on: false, busy: 0, count: 0, frames: [] };
  let waited = {}, last = 0, inside = false;
  const timed = (proto, name) => {
    const call = proto[name];
    if (call) proto[name] = function (...given) {
      const from = performance.now(), got = call.apply(this, name === "submit" && drop ? [[]] : given), took = performance.now() - from;
      if (took > 2) waited[name] = (waited[name] ?? 0) + took;
      return got;
    };
  };
  for (const [proto, names] of [
    [GPUDevice.prototype, Object.getOwnPropertyNames(GPUDevice.prototype).filter((name) => /^create/.test(name))],
    [GPUQueue.prototype, ["writeBuffer", "writeTexture", "submit"]],
    [GPUBuffer.prototype, ["getMappedRange", "unmap", "destroy"]],
    [GPUCommandEncoder.prototype, ["beginRenderPass", "beginComputePass", "finish"]],
    [GPUCanvasContext.prototype, ["getCurrentTexture", "configure"]],
  ]) names.forEach((name) => timed(proto, name));

  // The page puts its own in this place (web/pace.js) and sometimes begins a frame by itself, so the step is what is measured.
  const measured = (step) => (at) => {
    if (inside) return step(at);
    const from = performance.now();
    inside = true;
    waited = {};
    try { step(at); } finally { inside = false; }
    if (!began) return;
    began = false;
    const took = performance.now() - from;
    S.busy += took;
    S.count++;
    if (S.on) S.frames.push([from - last, took, waited]);
    last = from;
  };
  let ask = window.requestAnimationFrame.bind(window), began = false;
  Object.defineProperty(window, "requestAnimationFrame", {
    get: () => {
      const now = ask;
      return (step) => now(measured(step));
    },
    set: (its) => (ask = its),
  });
  // A frame that was only put off draws nothing, and the page may send nothing on purpose.
  const send = GPUQueue.prototype.submit;
  GPUQueue.prototype.submit = function (given) { began ||= given.length > 0; return send.call(this, given); };

  const device = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (wish) {
    const { vendor, architecture, description, isFallbackAdapter } = this.info;
    console.log("ADAPTER " + JSON.stringify({ vendor, architecture, description, software: isFallbackAdapter }));
    const got = await device.call(this, wish);
    got.addEventListener("uncapturederror", (event) => console.log("GPU ERROR " + event.error.message.slice(0, 600)));
    return got;
  };
};
