// Finds out what a browser's long frames spend their time on, by playing one scripted fight in several ways:
//
//     node stutter.mjs <folder with the browser build> <assets> <out folder> [kind ...]
//
// free: as fast as it goes. player: as somebody sees it, held back by the screen. Either can be followed by
// +calm3: no frame begins while three are still being drawn. It then begins with the screen's next one, or with +now at once.
// +battle: a battle. +small: 320x200, where the graphics card has little to do. +profile: also writes a CPU profile.
// SECONDS, SIZE, CHANNEL, BROWSER_ARGS and PLAYWRIGHT are as in compare.mjs. DROP=1 draws nothing.
import { createRequire } from "node:module";
import { createServer } from "node:http";
import { createReadStream, existsSync, mkdirSync, statSync, writeFileSync } from "node:fs";
import { join, normalize, resolve } from "node:path";

const require = createRequire(join(process.cwd(), "package.json"));
const { chromium } = require(process.env.PLAYWRIGHT ?? "playwright-core");
const [build, assets, out] = process.argv.slice(2, 5).map((path) => resolve(path));
const kinds = process.argv.slice(5).length ? process.argv.slice(5) : ["free", "player", "player+calm3+now"];
const [width, height] = (process.env.SIZE ?? "1920x1200").split("x").map(Number);
const seconds = process.env.SECONDS ?? "30";
mkdirSync(out, { recursive: true });

const page = `<!doctype html><style>html,body{margin:0;height:100%;background:#000;overflow:hidden}canvas{outline:none}</style><body><script>
const calm = Number(/calm(\\d)/.exec(location.hash)?.[1] ?? 1000), now = location.hash.includes("now"), drop = ${!!process.env.DROP};
window.R = { frames: [], calls: {}, on: false };
let blocked = {}, underway = 0, queue, waiting;
const timed = (proto, name) => {
  const f = proto[name];
  if (f) proto[name] = function (...a) {
    const from = performance.now(), r = f.apply(this, name === "submit" && drop ? [[]] : a), took = performance.now() - from;
    if (took > 2) blocked[name] = (blocked[name] ?? 0) + took;
    return r;
  };
};
for (const [proto, names] of [[GPUDevice.prototype, Object.getOwnPropertyNames(GPUDevice.prototype).filter((n) => /^create/.test(n))],
  [GPUQueue.prototype, ["writeBuffer", "writeTexture", "submit"]], [GPUBuffer.prototype, ["getMappedRange", "unmap", "destroy"]],
  [GPUCommandEncoder.prototype, ["beginRenderPass", "beginComputePass", "finish"]],
  [GPUCanvasContext.prototype, ["getCurrentTexture", "configure"]]]) names.forEach((name) => timed(proto, name));
const ask = GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice = async function (wish) { const got = await ask.call(this, wish); queue = got.queue; return got; };
const raf = window.requestAnimationFrame.bind(window);
let last = 0;
window.requestAnimationFrame = (step) => {
  const frame = (at) => {
    if (underway >= calm) return void (waiting = frame);
    const from = performance.now(), before = underway;
    blocked = {};
    step(at);
    const to = performance.now();
    if (queue) { underway++; queue.onSubmittedWorkDone().then(() => { underway--; const w = waiting; waiting = undefined; if (w) now ? w(performance.now()) : raf(w); }); }
    if (R.on) R.frames.push([from - last, to - from, before, blocked]);
    last = from;
  };
  return raf(frame);
};
</script><script type=module>import init from "./mech-app.js"; init();</script>`;
const kindsOf = { js: "text/javascript", wasm: "application/wasm", png: "image/png", jpg: "image/jpeg" };
const server = createServer((request, response) => {
  const path = normalize(new URL(request.url, "http://x").pathname);
  if (path === "/") return response.writeHead(200, { "content-type": "text/html" }).end(page);
  const file = path.startsWith("/assets/mech_art/") ? join(assets, path.slice(17)) : join(build, path);
  if (!existsSync(file)) return response.writeHead(404).end();
  response.writeHead(200, { "content-type": kindsOf[file.split(".").pop()] ?? "application/octet-stream", "content-length": statSync(file).size });
  createReadStream(file).pipe(response);
}).listen(0, "127.0.0.1");
await new Promise((done) => server.once("listening", done));

const at = (sorted, share) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))] ?? 0;
for (const kind of kinds) {
  const args = [...(process.env.BROWSER_ARGS ?? "").split(" ").filter(Boolean)];
  if (kind.startsWith("free")) args.push("--disable-frame-rate-limit", "--disable-gpu-vsync");
  // One folder for all, so that only the first has every shader still to prepare.
  const context = await chromium.launchPersistentContext(join(out, "..", "browser-profile"), {
    channel: (process.env.CHANNEL ?? "chrome") || undefined, headless: true, viewport: kind.includes("+small") ? { width: 320, height: 200 } : { width, height }, args,
  });
  const tab = await context.newPage(), session = await context.newCDPSession(tab), lines = [];
  let begin, end;
  const ready = new Promise((done) => (begin = done)), over = new Promise((done) => (end = done));
  tab.on("console", (message) => {
    const line = message.text().replace(/%c|(color|background|font-weight|font-style): [^ ]+/g, "").trim();
    lines.push(line);
    if (/ready to draw/.test(line)) begin();
    if (/whole run/.test(line)) end();
    if (/panicked|ERROR/.test(line)) console.log("  " + line.slice(0, 400));
  });
  tab.on("pageerror", (error) => (console.log("  " + error.message), end()));
  const words = `--arena+colony+--no-vsync+--autotest+${seconds}${kind.includes("+battle") ? "+--battle" : ""}`;
  await tab.goto(`http://127.0.0.1:${server.address().port}/?${words}#${kind}`);
  const late = new Promise((done) => setTimeout(done, 240_000));
  await Promise.race([ready, late]);
  await tab.evaluate(() => void (R.on = true));
  if (kind.includes("+profile")) {
    await session.send("Profiler.enable");
    await session.send("Profiler.setSamplingInterval", { interval: 500 });
    await session.send("Profiler.start");
  }
  await Promise.race([over, late]);
  if (kind.includes("+profile")) writeFileSync(join(out, "profile.json"), JSON.stringify((await session.send("Profiler.stop")).profile));
  const { frames } = await tab.evaluate(() => R);
  writeFileSync(join(out, `${kind}.json`), JSON.stringify(frames));
  writeFileSync(join(out, `${kind}.txt`), lines.join("\n"));
  const sorted = (of) => frames.slice(1).map(of).sort((a, b) => a - b);
  const said = (all) => `p50 ${at(all, 0.5).toFixed(1)}, p90 ${at(all, 0.9).toFixed(1)}, p99 ${at(all, 0.99).toFixed(1)}, max ${at(all, 1).toFixed(0)}`;
  const long = frames.slice(1).filter(([gap]) => gap > 80);
  console.log(`== ${kind}: ${frames.length} frames, ${long.length} over 80 ms\n  between frames ${said(sorted((f) => f[0]))}\n  in the page's step ${said(sorted((f) => f[1]))}\n  of that waiting in calls ${said(sorted((f) => Object.values(f[3]).reduce((a, b) => a + b, 0)))}\n  underway before it ${said(sorted((f) => f[2]))}`);
  const calls = {};
  for (const [, , , blocked] of frames) for (const [name, took] of Object.entries(blocked)) calls[name] = (calls[name] ?? 0) + took;
  console.log("  waited in all: " + Object.entries(calls).sort((a, b) => b[1] - a[1]).slice(0, 6).map(([name, took]) => `${name} ${took.toFixed(0)} ms`).join(", "));
  // The gap before a long one was made by the step before it.
  frames.forEach(([gap, , , ], i) => {
    if (i > 1 && gap > 80 && long.indexOf(frames[i]) < 5) {
      const [, step, before, blocked] = frames[i - 1];
      console.log(`  ${gap.toFixed(0)} ms: the step took ${step.toFixed(0)}, ${before} underway, ${Object.entries(blocked).map(([n, t]) => `${n} ${t.toFixed(0)}`).join(", ") || "no call waited"}`);
    }
  });
  await tab.screenshot({ path: join(out, `${kind}.png`), timeout: 10_000 }).catch(() => {});
  await context.close();
}
process.exit(0);
