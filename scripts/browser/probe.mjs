// Plays the start of the scripted duel in a browser, takes pictures, and compares what the graphics card holds with what
// the game sent it: meshes, the places of things, and those places as made ready for drawing.
//
//     node probe.mjs <folder with the browser build> <assets> <out folder> [variant ...]
//
// A variant's name says what is different in it: slabs128 (at most so many MB of meshes share a buffer), nopull (Metal
// fetches the corners of triangles itself), base0 and index0 (where a mesh begins is told by where its buffer is bound),
// plain (the game without its art), few (4 storage textures), dense (a screen like a MacBook's), bare (no probe).
// It needs Playwright and, unless CHANNEL is empty, Google Chrome. OPTIONS adds options of the game. TICKS is "every from seconds", SIZE the picture's.
import { createRequire } from "node:module";
import { createServer } from "node:http";
import { createReadStream, existsSync, mkdirSync, statSync, writeFileSync } from "node:fs";
import { join, normalize, resolve } from "node:path";

const { chromium } = createRequire(join(process.cwd(), "package.json"))(process.env.PLAYWRIGHT ?? "playwright-core");
const [build, assets, out] = process.argv.slice(2, 5).map((path) => resolve(path));
const wanted = process.argv.slice(5);
const [every, from, last] = (process.env.TICKS ?? "60 60 2").split(" ");
const [width, height] = (process.env.SIZE ?? "640x400").split("x").map(Number);
const patience = Number(process.env.PATIENCE ?? 180) * 1000;
mkdirSync(out, { recursive: true });

function watch(variant) {
  if (variant.includes("few")) {
    Object.defineProperty(GPUSupportedLimits.prototype, "maxStorageTexturesPerShaderStage", { get: () => 4 });
  }
  const say = (text) => console.log("PROBE " + text);
  const wrap = (type, name, make) => { const old = type.prototype[name]; type.prototype[name] = make(old); };
  const buffers = new Map(), groups = new WeakMap(), named = new WeakMap(), passes = new WeakMap();
  let device, preprocess = [], draws = {}, want = false, frames = 0;
  const bytes = (data, start = 0, size) => ArrayBuffer.isView(data)
    ? new Uint8Array(data.buffer, data.byteOffset + start * (data.BYTES_PER_ELEMENT ?? 1), (size ?? data.length - start) * (data.BYTES_PER_ELEMENT ?? 1))
    : new Uint8Array(data, start, size);
  wrap(GPUAdapter, "requestDevice", (old) => async function (wish) {
    device = await old.call(this, wish);
    device.addEventListener("uncapturederror", (e) => say("GPU ERROR " + e.error.message.slice(0, 700)));
    device.lost.then((why) => say("LOST " + why.reason + " " + why.message));
    say("features " + [...device.features].join(" "));
    return device;
  });
  wrap(GPUDevice, "createBuffer", (old) => function (wish) {
    const kept = wish.usage & (GPUBufferUsage.STORAGE | GPUBufferUsage.VERTEX | GPUBufferUsage.INDEX) && !(wish.usage & 3);
    const buffer = old.call(this, kept ? { ...wish, usage: wish.usage | GPUBufferUsage.COPY_SRC } : wish);
    if (kept) buffers.set(buffer, { label: wish.label ?? "", size: wish.size, copy: wish.mappedAtCreation ? null : new Uint8Array(wish.size) });
    return buffer;
  });
  wrap(GPUBuffer, "destroy", (old) => function () { buffers.delete(this); return old.call(this); });
  wrap(GPUQueue, "writeBuffer", (old) => function (buffer, at, data, start, size) {
    buffers.get(buffer)?.copy?.set(bytes(data, start, size), at);
    return old.call(this, buffer, at, data, start, size);
  });
  wrap(GPUCommandEncoder, "copyBufferToBuffer", (old) => function (...all) {
    const [source, a, target, b, size] = all.length > 3 ? all : [all[0], 0, all[1], 0, all[2] ?? all[0].size];
    const from = buffers.get(source), to = buffers.get(target);
    if (to?.copy) { if (from?.copy) to.copy.set(from.copy.subarray(a, a + size), b); else to.copy = null; }
    return old.apply(this, all);
  });
  wrap(GPUDevice, "createBindGroup", (old) => function (wish) {
    const group = old.call(this, wish);
    groups.set(group, new Map([...wish.entries].map((e) => [e.binding, e.resource])));
    return group;
  });
  wrap(GPUDevice, "createComputePipeline", (old) => function (wish) {
    const line = old.call(this, wish); named.set(line, wish.label ?? ""); return line;
  });
  wrap(GPUComputePassEncoder, "setPipeline", (old) => function (line) {
    passes.set(this, { ...passes.get(this), name: named.get(line) }); return old.call(this, line);
  });
  wrap(GPUComputePassEncoder, "setBindGroup", (old) => function (index, group, ...more) {
    passes.set(this, { ...passes.get(this), [index]: group }); return old.call(this, index, group, ...more);
  });
  wrap(GPUComputePassEncoder, "dispatchWorkgroups", (old) => function (...count) {
    const now = passes.get(this) ?? {}, bound = now[0] && groups.get(now[0]);
    if (bound && /sparse buffer update/.test(now.name)) {
      const [to, what, where, about] = [0, 1, 2, 3].map((n) => bound.get(n));
      const target = buffers.get(to.buffer);
      const words = (one) => new Uint32Array(buffers.get(one.buffer).copy.buffer);
      if (target?.copy) {
        // The size of one is in a uniform, which isn't kept: it follows from the two lengths written.
        const size = sizes.get(about.buffer);
        if (size) {
          const into = new Uint32Array(target.copy.buffer), data = words(what), places = words(where);
          for (let i = 0; i < size[1]; i++) into.set(data.subarray(i * size[0], (i + 1) * size[0]), places[i] * size[0]);
          scattered += size[1];
        } else target.copy = null;
      }
    }
    if (bound && /mesh preprocessing/.test(now.name)) preprocess.push({ name: now.name, bound, count });
    return old.apply(this, count);
  });
  const sizes = new WeakMap(); let scattered = 0;
  wrap(GPUQueue, "writeBuffer", (old) => function (buffer, at, data, start, size) {
    if (at === 0 && buffer.size >= 8 && buffer.size <= 256 && buffer.usage & GPUBufferUsage.UNIFORM) {
      const view = bytes(data, start, size);
      if (view.length >= 8) sizes.set(buffer, new Uint32Array(view.slice(0, 8).buffer));
    }
    return old.call(this, buffer, at, data, start, size);
  });
  // The same draws put another way: where a mesh begins is told by where its buffer is bound, not by a number to add.
  const strides = new WeakMap(), bound = new WeakMap();
  for (const name of ["createRenderPipeline", "createRenderPipelineAsync"]) {
    wrap(GPUDevice, name, (old) => function (wish) {
      const line = old.call(this, wish), stride = [...(wish.vertex.buffers ?? [])].map((one) => one?.arrayStride);
      if (line instanceof Promise) return line.then((made) => (strides.set(made, stride), made));
      strides.set(line, stride); return line;
    });
  }
  const now = (pass) => bound.get(pass) ?? bound.set(pass, { corners: [] }).get(pass);
  const setCorners = GPURenderPassEncoder.prototype.setVertexBuffer, setIndices = GPURenderPassEncoder.prototype.setIndexBuffer;
  wrap(GPURenderPassEncoder, "setPipeline", (old) => function (line) { now(this).stride = strides.get(line); return old.call(this, line); });
  wrap(GPURenderPassEncoder, "setVertexBuffer", (old) => function (slot, buffer, at = 0, size) { now(this).corners[slot] = buffer && [buffer, at, size ?? buffer.size - at]; return old.call(this, slot, buffer, at, size); });
  wrap(GPURenderPassEncoder, "setIndexBuffer", (old) => function (buffer, format, at = 0, size) { now(this).indices = [buffer, format, at, size ?? buffer.size - at]; return old.call(this, buffer, format, at, size); });
  wrap(GPURenderPassEncoder, "drawIndexed", (old) => function (count, copies = 1, first = 0, base = 0, instance = 0) {
    const { corners, stride, indices } = now(this);
    if (base) draws["with a base vertex"] = (draws["with a base vertex"] ?? 0) + 1;
    const moved = base && variant.includes("base0"), cut = first && variant.includes("index0");
    if (moved) corners.forEach((one, slot) => one && stride?.[slot] && setCorners.call(this, slot, one[0], one[1] + base * stride[slot], one[2] - base * stride[slot]));
    const wide = indices?.[1] === "uint32" ? 4 : 2;
    if (cut) setIndices.call(this, indices[0], indices[1], indices[2] + first * wide, indices[3] - first * wide);
    old.call(this, count, copies, cut ? 0 : first, moved ? 0 : base, instance);
    if (moved) corners.forEach((one, slot) => one && stride?.[slot] && setCorners.call(this, slot, ...one));
    if (cut) setIndices.call(this, ...indices);
  });
  for (const name of ["draw", "drawIndexed", "drawIndirect", "drawIndexedIndirect"]) {
    wrap(GPURenderPassEncoder, name, (old) => function (...all) {
      const first = name === "draw" ? all[3] : name === "drawIndexed" ? all[4] : "?";
      const key = name + (first === "?" ? "" : first > 0 ? ", first instance over 0" : ", first instance 0");
      draws[key] = (draws[key] ?? 0) + 1;
      return old.apply(this, all);
    });
  }
  const read = async (buffer, start, size) => {
    const to = device.createBuffer({ size, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
    const encoder = device.createCommandEncoder();
    copyOld.call(encoder, buffer, start, to, 0, size);
    submitOld.call(device.queue, [encoder.finish()]);
    return { to, then: undefined, get: async () => { await to.mapAsync(GPUMapMode.READ); const got = new Uint8Array(to.getMappedRange()).slice(); to.unmap(); to.destroy(); return got; } };
  };
  const copyOld = Object.getPrototypeOf(GPUCommandEncoder.prototype) && GPUCommandEncoder.prototype.copyBufferToBuffer;
  const submitOld = GPUQueue.prototype.submit;
  const differ = (a, b) => { let n = 0, first = -1; const x = new Uint32Array(a.buffer, a.byteOffset, a.length >> 2), y = new Uint32Array(b.buffer, b.byteOffset, b.length >> 2); for (let i = 0; i < y.length; i++) if (x[i] !== y[i]) { n++; if (first < 0) first = i * 4; } return [n, first]; };
  const piece = 1 << 26;
  async function compare(jobs, tally) {
    const tasks = [];
    // Everything is copied before anything is waited for, so that it is all of one frame.
    for (const [buffer, kept] of buffers) {
      if (kept.size >= 1 << 26) say(`"${kept.label}" has ${kept.size} bytes, ${kept.copy ? "compared" : "not compared"}`);
      if (!kept.copy || !/slab|mesh|sparse|uniform|input/i.test(kept.label)) continue;
      for (let at = 0; at < kept.size; at += piece) {
        const size = Math.min(piece, kept.size - at) & ~3, sent = kept.copy.slice(at, at + size), got = await read(buffer, at, size);
        tasks.push(async () => { const [n, first] = differ(sent, await got.get()); return `${n ? "DIFFERENT" : "same"}: "${kept.label}" from ${at}, ${size} bytes${n ? `, ${n} words, first at ${at + first}` : ""}`; });
      }
    }
    for (const { name, bound, count } of jobs) {
      const part = (n) => { const r = bound.get(n); return r.buffer ? [r.buffer, r.offset ?? 0, (r.size ?? r.buffer.size - (r.offset ?? 0)) & ~3] : [r, 0, r.size & ~3]; };
      const got = []; for (const n of [3, 5, 6]) got.push(await read(...part(n)));
      tasks.push(async () => {
        const [input, work, output] = await Promise.all(got.map((one) => one.get()));
        const a = new Uint32Array(input.buffer), w = new Uint32Array(work.buffer), b = new Uint32Array(output.buffer), f = new Float32Array(output.buffer);
        let wrong = 0, still = 0, empty = 0, beyond = 0, first = "";
        const all = Math.min(w.length / 2, count[0] * 64);
        for (let i = 0; i < all; i++) {
          const from = w[2 * i] * 28, to = w[2 * i + 1] * 44;
          if (to + 44 > b.length || from + 28 > a.length) { beyond++; continue; }
          let bad = false; for (let k = 0; k < 12; k++) bad ||= a[from + k] !== b[to + k];
          if (bad) { wrong++; first ||= `item ${i}, ${w[2 * i]} to ${w[2 * i + 1]}: ${[...new Float32Array(input.buffer, from * 4, 12)]} became ${[...f.subarray(to, to + 12)]}`; }
          if (f[to] === 1 && f[to + 3] === 0 && f[to + 7] === 0 && f[to + 11] === 0) still++;
          if (f.subarray(to, to + 12).every((v) => v === 0)) empty++;
        }
        return `${wrong ? "WRONG" : "right"}: ${name}, ${all} items, ${wrong} wrong, ${still} at the origin, ${empty} empty, ${beyond} beyond the end ${first}`;
      });
    }
    const said = await Promise.all(tasks.map((task) => task()));
    said.filter((line) => !line.startsWith("same")).forEach(say);
    say(`frame ${frames}: ${said.filter((line) => line.startsWith("same")).length} pieces of buffers are what was sent; ${scattered} places updated one by one; ${JSON.stringify(tally)}`);
  }
  wrap(GPUQueue, "submit", (old) => function (lists) {
    const done = old.call(this, lists);
    if (want && preprocess.length) { want = false; compare(preprocess.slice(), { ...draws }).catch((e) => say("could not compare: " + e.message)); }
    return done;
  });
  const next = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (step) => next((at) => { frames++; preprocess = []; draws = {}; step(at); });
  window.look = () => { want = true; };
}

const page = `<!doctype html><style>html,body{margin:0;height:100%;background:#000;overflow:hidden}</style><body><script type=module>import init from "./mech-app.js"; init();</script>`;
const kinds = { js: "text/javascript", wasm: "application/wasm", png: "image/png", jpg: "image/jpeg" };
const server = createServer((request, response) => {
  const path = normalize(new URL(request.url, "http://x").pathname);
  if (path === "/") return response.writeHead(200, { "content-type": "text/html" }).end(page);
  const file = path.startsWith("/assets/mech_art/") ? join(assets, path.slice(17)) : join(build, path);
  if (!existsSync(file)) return response.writeHead(404).end();
  response.writeHead(200, { "content-type": kinds[file.split(".").pop()] ?? "application/octet-stream", "content-length": statSync(file).size });
  createReadStream(file).pipe(response);
}).listen(0, "127.0.0.1");
await new Promise((done) => server.once("listening", done));

for (const variant of wanted.length ? wanted : ["plain"]) {
  console.log(`== ${variant}`);
  const began = Date.now(), log = [];
  const browser = await chromium.launch({ channel: (process.env.CHANNEL ?? "chrome") || undefined, headless: true,
    args: [...(variant.includes("nopull") ? ["--disable-dawn-features=metal_enable_vertex_pulling"] : []), "--disable-frame-rate-limit", "--disable-gpu-vsync", ...(process.env.BROWSER_ARGS ?? "").split(" ").filter(Boolean)] });
  const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: variant.includes("dense") ? 2 : 1, acceptDownloads: true });
  const tab = await context.newPage();
  if (!variant.includes("bare")) await tab.addInitScript(watch, variant);
  let end; const over = new Promise((done) => (end = done)), saves = [];
  tab.on("console", (message) => {
    const line = message.text().replace(/%c|(color|background|font-weight|font-style): [^ ]+/g, "").trim();
    log.push(line);
    if (/PROBE|ERROR|panicked|ready to draw|autotest: tick|Environment|not loaded|in the middle/.test(line)) console.log(`  ${((Date.now() - began) / 1000).toFixed(0)} s ${line.slice(0, 900)}`);
    if (/ready to draw|Screenshot saved/.test(line)) tab.evaluate(() => window.look?.()).catch(() => {});
    if (/autotest: tick/.test(line)) setTimeout(() => end("done"), 4000);
  });
  tab.on("pageerror", (error) => console.log(`  page error: ${error.message}`));
  tab.on("crash", () => end("the tab crashed"));
  tab.on("download", (file) => saves.push(file.saveAs(join(out, `probe-${variant}-${file.suggestedFilename()}`)).catch((e) => console.log(`  not saved: ${e.message}`))));
  await tab.goto(`http://127.0.0.1:${server.address().port}/?` + ["--no-vsync", "--autotest", last, "--shots", "pictures", "--every", every, "--from", from, "--only-shots", ...(/slabs\d+/.exec(variant) ?? []).map((word) => word.replace("slabs", "--slabs=")), ...(variant.includes("plain") ? ["--plain"] : []), ...(process.env.OPTIONS ?? "").split(" ").filter(Boolean)].join("+"));
  console.log(`  ${await Promise.race([over, new Promise((done) => setTimeout(() => done("too slow"), patience))])}`);
  await Promise.allSettled(saves);
  writeFileSync(join(out, `probe-${variant}.txt`), log.join("\n"));
  await browser.close();
}
process.exit();
