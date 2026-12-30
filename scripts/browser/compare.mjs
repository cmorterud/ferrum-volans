// Plays the same scripted fights in Chrome and with the desktop build on one computer, and prints the frame times of both:
//
//     node compare.mjs <desktop program> <folder with the browser build> <assets> <out folder>
//
// Look at the pictures before you believe the times: what was drawn wrong was drawn faster. SECONDS says how long a fight
// is, SIZES and ROUNDS how much is timed. With DROP=1 the browser draws nothing, to try this out where there is no graphics
// card. The rest is in page.mjs.
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { FREE, chrome, plain, serve, watch } from "./page.mjs";

const [program, build, assets, out] = process.argv.slice(2).map((path) => resolve(path));
const seconds = Number(process.env.SECONDS ?? 30);
const rounds = Number(process.env.ROUNDS ?? 3);
const sizes = (process.env.SIZES ?? "1920x1200").split(" ").map((size) => size.split("x").map(Number));
const patience = Number(process.env.PATIENCE ?? 420) * 1000;
const fights = { duel: [], battle: ["--battle"] };
// The first is the script, on foot and close to buildings, the second the bots' fight.
const [every, from, last] = (process.env.PICTURES ?? "600 600 21").split(" ");
const pictured = (process.env.PICTURE_SIZE ?? "1280x800").split("x").map(Number);
mkdirSync(out, { recursive: true });

const address = await serve(build, assets);
const context = await chrome(join(out, "..", "browser-profile"), sizes[0], FREE);
await context.addInitScript(watch, !!process.env.DROP);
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
    if (/ready to draw/.test(line)) ready = await tab.evaluate(() => ((S.on = true), { busy: S.busy, at: performance.now() })).catch(() => undefined);
    if (/whole run/.test(line)) end("done");
  });
  tab.on("pageerror", (error) => end(`failed: ${error.message}`));
  tab.on("crash", () => end("the tab crashed"));
  tab.on("download", (file) => {
    saves.push(file.saveAs(join(out, `${name}-${file.suggestedFilename()}`)));
    // A run that only takes pictures says nothing at its end.
    if (saves.length === pictures) end("done");
  });
  const began = Date.now();
  await tab.goto(`${address}/?${options.join("+")}`);
  const how = await Promise.race([over, new Promise((done) => setTimeout(() => done("too slow"), patience))]);
  if (how !== "done") console.log(`  browser: ${how} after ${Math.round((Date.now() - began) / 1000)} s`);
  // The last line comes after this one, and a picture a moment after that.
  await new Promise((done) => setTimeout(done, pictures ? 8000 : 1000));
  const now = await Promise.race([tab.evaluate(() => ({ busy: S.busy, at: performance.now(), frames: S.frames })), new Promise((done) => setTimeout(done, 5000))]).catch(() => undefined);
  await Promise.allSettled(saves);
  // Shows that what was timed was drawn right.
  if (!pictures) await tab.screenshot({ path: join(out, `end-${name}.png`), timeout: 10_000 }).catch((why) => console.log(`  no picture of the end: ${why.message.slice(0, 80)}`));
  await Promise.race([tab.close(), new Promise((done) => setTimeout(done, 5000))]);
  writeFileSync(join(out, `${name}.txt`), lines.join("\n"));
  const busy = now && ready ? Math.round((100 * (now.busy - ready.busy)) / (now.at - ready.at)) : undefined;
  // Whether the page itself was slow, or waited for the graphics card.
  const long = (now?.frames ?? []).slice(1).filter(([gap]) => gap > 80), own = long.filter(([gap, step]) => step > 0.7 * gap);
  if (long.length) console.log(`  browser: ${long.length} frames over 80 ms, ${own.length} of them with the page's own work`);
  writeFileSync(join(out, `${name}-frames.txt`), (now?.frames ?? []).map(([gap, step]) => `${gap.toFixed(1)} ${step.toFixed(1)}`).join("\n"));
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
  await browser(["--no-vsync", ...shots], pictured, `pictures-browser-${fight}`, Math.floor((last * 60 - from) / every) + 1);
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
