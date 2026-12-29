// Says what Chrome draws with here, and fails if that is software.
import { createRequire } from "node:module";
import { createServer } from "node:http";
import { join } from "node:path";
const { chromium } = createRequire(join(process.cwd(), "package.json"))(process.env.PLAYWRIGHT ?? "playwright-core");
const server = createServer((_, response) => response.writeHead(200, { "content-type": "text/html" }).end("<canvas></canvas>")).listen(0, "127.0.0.1");
await new Promise((done) => server.once("listening", done));
const browser = await chromium.launch({ channel: (process.env.CHANNEL ?? "chrome") || undefined, headless: true, args: (process.env.BROWSER_ARGS ?? "").split(" ").filter(Boolean) });
const tab = await browser.newPage();
await tab.goto(`http://127.0.0.1:${server.address().port}/`);
const card = await tab.evaluate(async () => {
  const card = await navigator.gpu?.requestAdapter({ powerPreference: "high-performance" });
  if (!card) return null;
  const { vendor, architecture, description, isFallbackAdapter } = card.info;
  const limits = Object.fromEntries(["maxStorageTexturesPerShaderStage", "maxSampledTexturesPerShaderStage", "maxStorageBuffersPerShaderStage", "maxBufferSize"].map((name) => [name, card.limits[name]]));
  return { vendor, architecture, description, software: isFallbackAdapter, limits, features: [...card.features] };
});
console.log(browser.version(), JSON.stringify(card, null, 1));
await browser.close();
if (!card || card.software || card.architecture === "swiftshader") {
  console.log("::error::Chrome has no real graphics here.");
  process.exit(1);
}
process.exit(0);
