// Plays the browser build as somebody does who clicks into it, and says what comes out of the speakers:
//
//     node hear.mjs <folder with the browser build> <assets> <out folder>
//
// How loud it is every few seconds, for how long nothing was ready to play, and what the browser kept at the end. SECONDS, SIZE
// and DROP are as in compare.mjs, the rest is in page.mjs.
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chrome, plain, serve, watch } from "./page.mjs";

const [build, assets, out] = process.argv.slice(2, 5).map((path) => resolve(path));
const size = (process.env.SIZE ?? "1920x1200").split("x").map(Number);
const seconds = Number(process.env.SECONDS ?? 60);
mkdirSync(out, { recursive: true });
const context = await chrome(join(out, "..", "browser-profile"), size);
await context.addInitScript(watch, !!process.env.DROP);
await context.addInitScript(() => {
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (to, ...more) {
    if (to instanceof AudioDestinationNode && !window.tap) {
      window.tap = new AnalyserNode(this.context, { fftSize: 32768 });
      connect.call(this, window.tap);
    }
    return connect.call(this, to, ...more);
  };
});
const tab = await context.newPage(), lines = [];
tab.on("console", (message) => {
  const line = plain(message.text());
  lines.push(line);
  if (/panicked|ERROR|sound/i.test(line)) console.log("  " + line.slice(0, 300));
});
tab.on("pageerror", (error) => console.log("  " + error.message));
await tab.goto(`${await serve(build, assets)}/?--arena+colony`);
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
for (let i = 0; i < 100 && !lines.some((line) => /ready to draw/.test(line)); i++) await wait(1000);
await tab.mouse.click(size[0] / 2, size[1] / 2);
let last;
for (let at = 0; at < seconds; at += 5) {
  await wait(5000);
  const now = await tab.evaluate(() => {
    if (!window.tap) return;
    const wave = new Float32Array(tap.fftSize);
    tap.getFloatTimeDomainData(wave);
    const loud = Math.sqrt(wave.reduce((sum, x) => sum + x * x, 0) / wave.length), peak = wave.reduce((most, x) => Math.max(most, Math.abs(x)), 0);
    return { state: tap.context.state, clock: tap.context.currentTime, gaps: tap.context.playbackStats?.underrunDuration, loud, peak };
  });
  if (!now) console.log("  no sound yet");
  else console.log(`  ${now.state}: ${now.clock.toFixed(1)} s in, ${now.gaps?.toFixed(3) ?? "?"} s of gaps, loudness ${now.loud.toFixed(3)}, peak ${now.peak.toFixed(2)}`);
  last = now;
}
await tab.screenshot({ path: join(out, "heard.png"), timeout: 10_000 }).catch(() => {});
const kept = await tab.evaluate(() => Object.fromEntries(Object.entries(localStorage)));
console.log("  kept: " + (Object.keys(kept).join(", ") || "nothing"));
writeFileSync(join(out, "heard.txt"), lines.join("\n"));
process.exit(last?.state === "running" && last.loud > 0 ? 0 : 1);
