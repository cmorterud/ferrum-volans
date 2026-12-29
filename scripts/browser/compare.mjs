// Plays the same scripted fights in Chrome and with the desktop build on one computer, and prints the frame times of both:
//
//     node compare.mjs <desktop program> <folder with the browser build> <assets> <out folder>
//
// It needs playwright-core and Google Chrome. BROWSER_ARGS adds options for Chrome, CHANNEL picks another browser of
// Playwright's, SECONDS says how long a fight is, and SIZES and ROUNDS how much is timed. With DROP=1 the browser
// draws nothing, to try this out where there is no graphics card.
import { createRequire } from "node:module";
import { spawnSync } from "node:child_process";
import { createServer } from "node:http";
import { createReadStream, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, normalize, resolve } from "node:path";

const require = createRequire(join(process.cwd(), "package.json"));
const { chromium } = require(process.env.PLAYWRIGHT ?? "playwright-core");
const [program, build, assets, out] = process.argv.slice(2).map((path) => resolve(path));
const seconds = Number(process.env.SECONDS ?? 30);
const rounds = Number(process.env.ROUNDS ?? 2);
const sizes = (process.env.SIZES ?? "1920x1200 320x200").split(" ").map((size) => size.split("x").map(Number));
const patience = Number(process.env.PATIENCE ?? 420) * 1000;
const fights = { duel: [], battle: ["--battle"] };
// The first is the script, on foot and close to buildings, the second the bots' fight.
const [every, from, last] = (process.env.PICTURES ?? "600 600 21").split(" ");
const pictured = (process.env.PICTURE_SIZE ?? "1280x800").split("x").map(Number);
mkdirSync(out, { recursive: true });

const page = `<!doctype html><style>html,body{margin:0;height:100%;background:#000;overflow:hidden}canvas{outline:none}</style><body><script>
window.S = { frames: 0, busy: 0 };
const raf = window.requestAnimationFrame.bind(window);
window.requestAnimationFrame = (step) => raf((at) => { const from = performance.now(); step(at); S.busy += performance.now() - from; S.frames++; });
const ask = GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice = async function (wish) {
  const { vendor, architecture, device, description, isFallbackAdapter } = this.info, { limits } = this;
  console.log("ADAPTER " + JSON.stringify({ vendor, architecture, device, description, software: isFallbackAdapter,
    storageTextures: limits.maxStorageTexturesPerShaderStage, workgroupStorage: limits.maxComputeWorkgroupStorageSize }));
  const got = await ask.call(this, wish);
  got.addEventListener("uncapturederror", (e) => console.log("GPU ERROR " + e.error.message.slice(0, 600)));
  return got;
};
${process.env.DROP ? "const send = GPUQueue.prototype.submit; GPUQueue.prototype.submit = function () { return send.call(this, []); };" : ""}
</script><script type=module>import init from "./mech-app.js"; init();</script>`;
const kinds = { js: "text/javascript", wasm: "application/wasm", png: "image/png", jpg: "image/jpeg" };
const server = createServer((request, response) => {
  const path = normalize(new URL(request.url, "http://x").pathname);
  if (path === "/") return response.writeHead(200, { "content-type": "text/html" }).end(page);
  const file = path.startsWith("/assets/mech_art/") ? join(assets, path.slice(17)) : join(build, path);
  if (!existsSync(file)) return response.writeHead(404).end();
  const kind = kinds[file.split(".").pop()] ?? "application/octet-stream";
  response.writeHead(200, { "content-type": kind, "content-length": statSync(file).size });
  createReadStream(file).pipe(response);
}).listen(0, "127.0.0.1");
await new Promise((done) => server.once("listening", done));

const context = await chromium.launchPersistentContext(join(out, "..", "browser-profile"), {
  channel: (process.env.CHANNEL ?? "chrome") || undefined,
  headless: true,
  acceptDownloads: true,
  viewport: { width: 1920, height: 1200 },
  // Without these every frame waits for the screen's next one.
  args: ["--disable-frame-rate-limit", "--disable-gpu-vsync", ...(process.env.BROWSER_ARGS ?? "").split(" ").filter(Boolean)],
});
console.log(`browser: ${context.browser()?.version() ?? "of Playwright's"}`);

/** The lines worth reading of either build's log. */
const telling = /AdapterInfo|EnvironmentMapGeneration|ready to draw|3D picture|whole run|slowest frames|autotest:|ERROR|panicked|GPU ERROR|ADAPTER|a frame took/;
const summary = /whole run.*?: (.*)/;
const facts = new Set();
const note = (who, line) => {
  if (!telling.test(line)) return;
  const text = `${who}: ${line.replace(/^.*?(INFO|WARN|ERROR)\s+(\S+\d+ |\S+: )?/, "").slice(0, 700)}`;
  // What stays the same from run to run is said once.
  if (/Adapter|ADAPTER|EnvironmentMap/.test(text)) {
    if (facts.has(text)) return;
    facts.add(text);
  }
  console.log(`  ${text}`);
};
const plain = (text) => text.replace(/\x1b\[[0-9;]*m/g, "").replace(/%c|(color|background|font-weight|font-style): [^ ]+/g, "").trim();

function desktop(options, name) {
  const run = spawnSync(program, options, { env: { ...process.env, RUST_LOG: "info" }, encoding: "utf8", timeout: patience, maxBuffer: 1 << 28, cwd: out });
  const log = plain(run.stdout + run.stderr);
  writeFileSync(join(out, `${name}.txt`), log);
  log.split("\n").forEach((line) => note("desktop", line));
  return { summary: summary.exec(log)?.[1] };
}

async function browser(options, [width, height], name, pictures) {
  const tab = await context.newPage();
  await tab.setViewportSize({ width, height });
  const lines = [], saves = [];
  let end, ready;
  const over = new Promise((done) => (end = done));
  tab.on("console", async (message) => {
    const line = plain(message.text());
    lines.push(line);
    note("browser", line);
    if (/ready to draw/.test(line)) ready = await tab.evaluate(() => ({ ...S, at: performance.now() })).catch(() => undefined);
    if (/autotest: tick/.test(line)) end("done");
  });
  tab.on("pageerror", (error) => end(`failed: ${error.message}`));
  tab.on("crash", () => end("the tab crashed"));
  tab.on("download", (file) => saves.push(file.saveAs(join(out, `${name}-${file.suggestedFilename()}`))));
  const began = Date.now();
  await tab.goto(`http://127.0.0.1:${server.address().port}/?${options.join("+")}`);
  const how = await Promise.race([over, new Promise((done) => setTimeout(() => done("too slow"), patience))]);
  if (how !== "done") console.log(`  browser: ${how} after ${Math.round((Date.now() - began) / 1000)} s`);
  // The last line comes after this one, and a picture a moment after that.
  await new Promise((done) => setTimeout(done, pictures ? 8000 : 1000));
  const now = await Promise.race([tab.evaluate(() => ({ ...S, at: performance.now() })), new Promise((done) => setTimeout(done, 5000))]).catch(() => undefined);
  await Promise.allSettled(saves);
  // Shows that what was timed was drawn right.
  if (!pictures) await tab.screenshot({ path: join(out, `end-${name}.png`), timeout: 10_000 }).catch((why) => console.log(`  no picture of the end: ${why.message.slice(0, 80)}`));
  await Promise.race([tab.close(), new Promise((done) => setTimeout(done, 5000))]);
  writeFileSync(join(out, `${name}.txt`), lines.join("\n"));
  const busy = now && ready ? Math.round((100 * (now.busy - ready.busy)) / (now.at - ready.at)) : undefined;
  return { summary: summary.exec(lines.join("\n"))?.[1], busy };
}

const table = [];
const save = () => writeFileSync(join(out, "table.txt"), table.join("\n") + "\n");
const say = (line) => (console.log(line), table.push(line), save());

// The same ticks with both. This also has everything prepared once, so that no timed run is the first one.
for (const [fight, more] of process.env.PICTURES === "" ? [] : Object.entries(fights)) {
  console.log(`== pictures, ${fight}`);
  const shots = ["--autotest", last, "--shots", "pictures", "--every", every, "--from", from, "--only-shots", ...more];
  desktop(["--no-window", pictured.join("x"), ...shots.map((word) => (word === "pictures" ? join(out, `desktop-${fight}`) : word))], `pictures-desktop-${fight}`);
  await browser(["--no-vsync", ...shots], pictured, `pictures-browser-${fight}`, true);
}
for (let round = 1; round <= rounds; round++) {
  for (const size of sizes) {
    for (const [fight, more] of Object.entries(fights)) {
      const where = `${fight}, ${size.join("x")}, round ${round}`;
      const name = `${fight}-${size.join("x")}-${round}`;
      const play = ["--no-vsync", "--autotest", String(seconds), ...more];
      console.log(`== ${where}`);
      const wide = desktop(["--no-window", size.join("x"), ...play], `desktop-${name}`);
      say(`${where}, desktop: ${wide.summary ?? "nothing"}`);
      const web = await browser(["--arena", "colony", ...play], size, `browser-${name}`);
      say(`${where}, browser: ${web.summary ?? "nothing"}; the page's one thread busy ${web.busy ?? "?"}% of the time`);
    }
  }
}
console.log("\n==== frame times");
console.log(readFileSync(join(out, "table.txt"), "utf8"));
process.exit(0);
