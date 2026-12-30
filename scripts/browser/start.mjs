// Starts the browser build once in every arena and mission, and says where it stops or complains:
//
//     DROP=1 node start.mjs <folder with the browser build> <assets> [options ...]
//
// Chrome refuses things that no desktop does, such as a shader, and then a fight never begins. So run this after a change to
// shaders, tasks or files. With DROP=1 nothing is drawn, and it needs no graphics card. For a machine without one, BROWSER_ARGS is
// "--enable-unsafe-webgpu --ignore-gpu-blocklist --use-webgpu-adapter=swiftshader --enable-features=Vulkan
// --use-vulkan=swiftshader --use-angle=swiftshader --disable-vulkan-surface", and CHANNEL is empty. Each takes about a minute.
// SECONDS says how long each is played, and the rest is in page.mjs.
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { FREE, chrome, plain, serve, watch } from "./page.mjs";

const [build, assets] = process.argv.slice(2, 4).map((path) => resolve(path));
const seconds = process.env.SECONDS ?? "20";
const arenas = "colony shipfall headlong drum refinery glacier forge tether frozen-sea drift".split(" ");
const missions = "landfall freefall liftoff perigee blowout aftershock rearguard umbra flashover breakaway last-light".split(" ");
const all = [...arenas.map((name) => `--arena+${name}`), ...missions.map((name) => `--mission+${name}`), "--first-flight", "--battle"];
const asked = process.argv.slice(4).length ? process.argv.slice(4) : all;
const address = await serve(build, assets);
const folder = mkdtempSync(join(tmpdir(), "browser-"));
let failed = 0;
for (const options of asked) {
  const context = await chrome(folder, [320, 200], FREE);
  await context.addInitScript(watch, !!process.env.DROP);
  const tab = await context.newPage(), troubles = new Set();
  let end;
  const over = new Promise((done) => (end = done));
  tab.on("console", (message) => {
    const line = plain(message.text());
    if (/panicked|ERROR/.test(line)) troubles.add(line.slice(0, 600));
    if (/whole run/.test(line)) end("played");
    if (/panicked|Quitting/.test(line)) end("STOPPED");
  });
  tab.on("pageerror", (error) => (troubles.add(error.message.slice(0, 600)), end("STOPPED")));
  tab.on("response", (response) => response.status() >= 400 && troubles.add(`${response.status()} ${response.url()}`));
  await tab.goto(`${address}/?${options}+--autotest+${seconds}`);
  const how = await Promise.race([over, new Promise((done) => setTimeout(() => done("NEVER ENDED"), (120 + 4 * seconds) * 1000))]);
  if (how !== "played") troubles.add(await tab.evaluate(() => document.body.innerText.trim().slice(0, 600)).catch(() => ""));
  console.log(`${options}: ${how}`);
  for (const trouble of troubles) console.log(`    ${trouble.replaceAll("\n", "\n    ")}`);
  failed += how !== "played" || troubles.size > 0;
  await context.close();
}
process.exit(failed ? 1 : 0);
