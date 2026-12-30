// Finds out what a browser's long frames spend their time on, by playing one scripted fight in several ways:
//
//     node stutter.mjs <folder with the browser build> <assets> <out folder> [kind ...]
//
// free: as fast as it goes. player: as somebody sees it, held back by the screen. Either can be followed by +battle, by
// +small for 320x200, where the graphics card has little to do, and by +profile, which also writes a CPU profile.
// SECONDS, SIZE and DROP are as in compare.mjs, the rest is in page.mjs.
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { FREE, chrome, plain, serve, watch } from "./page.mjs";

const [build, assets, out] = process.argv.slice(2, 5).map((path) => resolve(path));
const kinds = process.argv.slice(5).length ? process.argv.slice(5) : ["free", "player", "free+battle", "player+battle"];
const size = (process.env.SIZE ?? "1920x1200").split("x").map(Number);
const seconds = process.env.SECONDS ?? "30";
mkdirSync(out, { recursive: true });
const address = await serve(build, assets);

const at = (sorted, share) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))] ?? 0;
for (const kind of kinds) {
  const context = await chrome(join(out, "..", "browser-profile"), kind.includes("+small") ? [320, 200] : size, kind.startsWith("free") ? FREE : []);
  await context.addInitScript(watch, !!process.env.DROP);
  const other = /old|apart/.exec(kind)?.[0]; // TRY
  if (other) await context.route("**/pace.js", (route) => route.fulfill({ path: join(import.meta.dirname, "try", `${other}.js`), contentType: "text/javascript" })); // TRY
  const tab = await context.newPage(), session = await context.newCDPSession(tab), lines = [];
  let begin, end;
  const ready = new Promise((done) => (begin = done)), over = new Promise((done) => (end = done));
  tab.on("console", (message) => {
    const line = plain(message.text());
    lines.push(line);
    if (/ready to draw/.test(line)) begin();
    if (/whole run/.test(line)) end();
    if (/panicked|ERROR/.test(line)) console.log("  " + line.slice(0, 400));
  });
  tab.on("pageerror", (error) => (console.log("  " + error.message), end()));
  const words = `--arena+colony+--no-vsync+--autotest+${seconds}${kind.includes("+battle") ? "+--battle" : ""}`;
  await tab.goto(`${address}/?${words}`);
  const late = new Promise((done) => setTimeout(done, 240_000));
  await Promise.race([ready, late]);
  await tab.evaluate(() => void (S.on = true));
  if (kind.includes("+profile")) {
    await session.send("Profiler.enable");
    await session.send("Profiler.setSamplingInterval", { interval: 500 });
    await session.send("Profiler.start");
  }
  await Promise.race([over, late]);
  if (kind.includes("+profile")) writeFileSync(join(out, "profile.json"), JSON.stringify((await session.send("Profiler.stop")).profile));
  const { frames } = await tab.evaluate(() => S);
  writeFileSync(join(out, `${kind}.json`), JSON.stringify(frames));
  writeFileSync(join(out, `${kind}.txt`), lines.join("\n"));
  const sorted = (of) => frames.slice(1).map(of).sort((a, b) => a - b);
  const said = (all) => `p50 ${at(all, 0.5).toFixed(1)}, p90 ${at(all, 0.9).toFixed(1)}, p99 ${at(all, 0.99).toFixed(1)}, max ${at(all, 1).toFixed(0)}`;
  const gaps = frames.slice(1).map(([gap]) => gap), steady = gaps.slice(1).reduce((sum, gap, i) => sum + Math.abs(gap - gaps[i]), 0) / gaps.length;
  const long = frames.slice(1).filter(([gap]) => gap > 80);
  console.log(`== ${kind}: ${frames.length} frames, ${long.length} over 80 ms\n  between frames ${said(sorted((f) => f[0]))}, from one to the next ${steady.toFixed(1)}\n  in the page's step ${said(sorted((f) => f[1]))}\n  of that waiting in calls ${said(sorted((f) => Object.values(f[2]).reduce((a, b) => a + b, 0)))}`);
  const calls = {};
  for (const [, , blocked] of frames) for (const [name, took] of Object.entries(blocked)) calls[name] = (calls[name] ?? 0) + took;
  console.log("  waited in all: " + Object.entries(calls).sort((a, b) => b[1] - a[1]).slice(0, 6).map(([name, took]) => `${name} ${took.toFixed(0)} ms`).join(", "));
  // The gap before a long one was made by the step before it.
  frames.forEach(([gap], i) => {
    if (i > 1 && gap > 80 && long.indexOf(frames[i]) < 5) {
      const [, step, blocked] = frames[i - 1];
      console.log(`  ${gap.toFixed(0)} ms: the step took ${step.toFixed(0)}, ${Object.entries(blocked).map(([n, t]) => `${n} ${t.toFixed(0)}`).join(", ") || "no call waited"}`);
    }
  });
  await tab.screenshot({ path: join(out, `${kind}.png`), timeout: 10_000 }).catch(() => {});
  await context.close();
}
process.exit(0);
