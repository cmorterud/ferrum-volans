import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));

// Runs a cleanup script against a stand-in `az`. `lists` maps a list command to
// its successive answers (the last one repeats); null is a call that fails.
// `runners` is GitHub's offline runners, "id<tab>name" lines; giving any signs the script in.
function clean(script, lists, runners) {
  const dir = mkdtempSync(join(tmpdir(), "gpu-cleanup-"));
  try {
    writeFileSync(join(dir, "lists.json"), JSON.stringify(lists));
    writeFileSync(
      join(dir, "az"),
      `#!/usr/bin/env node
const fs = require("node:fs");
const args = process.argv.slice(2);
fs.appendFileSync(${JSON.stringify(join(dir, "calls"))}, args.join(" ") + "\\n");
// The real az refuses these two together.
if (args[0] === "resource" && args.includes("--tag") && args.includes("-g")) {
  console.error("ERROR: you cannot use '--tag' with '--resource-group'");
  process.exit(1);
}
const file = ${JSON.stringify(join(dir, "lists.json"))};
const lists = JSON.parse(fs.readFileSync(file, "utf8"));
const key = Object.keys(lists).find((k) => args.join(" ").startsWith(k));
if (!key) process.exit(0);
const answer = lists[key].length > 1 ? lists[key].shift() : lists[key][0];
fs.writeFileSync(file, JSON.stringify(lists));
if (answer === null) { console.error("ERROR: az failed"); process.exit(1); }
if (answer) console.log(answer);
`,
    );
    chmodSync(join(dir, "az"), 0o755);
    writeFileSync(
      join(dir, "gh"),
      `#!/usr/bin/env bash
echo "gh $*" >>"${dir}/calls"
case "$*" in *DELETE*) ;; *) printf '%s\\n' "$RUNNERS" ;; esac
`,
    );
    chmodSync(join(dir, "gh"), 0o755);
    const run = spawnSync("bash", [join(here, script)], {
      encoding: "utf8",
      env: {
        ...process.env,
        PATH: `${dir}${delimiter}${process.env.PATH}`,
        NAME: "gpu-1-1",
        RUNNER_ID: "",
        GH_TOKEN: runners ? "token" : "",
        RUNNERS: runners ?? "",
        TEARDOWN_POLL_SECONDS: "0",
      },
    });
    const calls = existsSync(join(dir, "calls")) ? readFileSync(join(dir, "calls"), "utf8").trim().split("\n") : [];
    return { ...run, deletes: calls.filter((call) => / delete /.test(call)), calls };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

const minutesAgo = (minutes) => Math.floor(Date.now() / 1000) - minutes * 60;

test("teardown succeeds once Azure lists nothing", () => {
  const run = clean("teardown.sh", { "resource list": [""] });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /Deleted gpu-1-1\./);
});

test("teardown looks again while Azure catches up with the delete", () => {
  const run = clean("teardown.sh", { "resource list": ["gpu-1-1", ""] });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.equal(run.calls.filter((call) => call.startsWith("resource list")).length, 2);
});

test("teardown fails and names what is still there", () => {
  const run = clean("teardown.sh", { "resource list": ["gpu-1-1\ngpu-1-1-os"] });
  assert.equal(run.status, 1);
  assert.match(run.stdout, /::error::Still in Azure for gpu-1-1: gpu-1-1, gpu-1-1-os\./);
  assert.doesNotMatch(run.stdout, /Deleted/);
});

test("teardown fails when Azure cannot be asked", () => {
  const run = clean("teardown.sh", { "resource list": [null] });
  assert.equal(run.status, 1);
  assert.match(run.stdout, /::error::Could not ask Azure/);
  assert.doesNotMatch(run.stdout, /Deleted/);
});

test("the sweep deletes old machines and orphaned network parts only", () => {
  const run = clean("reap.sh", {
    "vm list": [`gpu-old-1\t${minutesAgo(100)}\ngpu-live-1\t${minutesAgo(30)}`],
    "network nic list": [`gpu-live-1\t${minutesAgo(30)}\ngpu-orphan-1\t${minutesAgo(30)}\ngpu-starting-1\t${minutesAgo(5)}`],
    "network public-ip list": [`gpu-orphan-1\t${minutesAgo(30)}`],
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  const machines = run.deletes.filter((call) => call.startsWith("vm delete")).map((call) => call.match(/-n (\S+)/)[1]);
  assert.deepEqual(machines, ["gpu-old-1", "gpu-orphan-1"]);
  assert.match(run.stdout, /Swept 2 /);
});

test("the sweep removes offline runners, but not one whose machine is still starting", () => {
  const lists = { "vm list": [""], "network nic list": [""], "network public-ip list": [""], "resource list": ["gpu-starting-1\ngpu-starting-1"] };
  const removed = (run) => run.calls.filter((call) => call.startsWith("gh") && call.includes("DELETE")).map((call) => call.split("/").at(-1));
  const run = clean("reap.sh", lists, "11\tgpu-gone-1\n12\tgpu-starting-1");
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.deepEqual(removed(run), ["11"]);
  // With no answer from Azure, any of them could be starting.
  const blind = clean("reap.sh", { ...lists, "resource list": [null] }, "11\tgpu-gone-1");
  assert.equal(blind.status, 1);
  assert.deepEqual(removed(blind), []);
});

test("the sweep deletes nothing when any list fails", () => {
  const live = `gpu-live-1\t${minutesAgo(30)}`;
  for (const failing of ["vm list", "network nic list", "network public-ip list"]) {
    const lists = { "vm list": [live], "network nic list": [live], "network public-ip list": [live] };
    lists[failing] = [null];
    const run = clean("reap.sh", lists);
    assert.equal(run.status, 1, failing);
    assert.deepEqual(run.deletes, [], failing);
    assert.match(run.stderr, /::error::/);
    assert.doesNotMatch(run.stdout, /Swept/);
  }
});
