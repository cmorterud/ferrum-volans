import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));

// Runs create_gpu_vm against a stand-in `az`. `usage` is what each look at the
// quota reports (the last one repeats); `creates` is each VM create's error, "" for success.
function launch({ usage, creates = [""], wait = 1 }) {
  const dir = mkdtempSync(join(tmpdir(), "gpu-quota-"));
  try {
    writeFileSync(join(dir, "usage"), `${usage.join("\n")}\n`);
    writeFileSync(join(dir, "creates"), `${creates.join("\n")}\n`);
    writeFileSync(
      join(dir, "az"),
      `#!/usr/bin/env bash
next() { # the first line of a list, dropping it unless it is the last
  head -n 1 "$1"
  if [ "$(wc -l <"$1")" -gt 1 ]; then tail -n +2 "$1" >"$1.new"; mv "$1.new" "$1"; fi
}
echo "$1 $2 $3" >>"${dir}/calls"
case "$1 $2" in
  "vm list-usage")
    printf 'cores\\t0\\t100\\tTotal Regional vCPUs\\n'
    used=$(next "${dir}/usage")
    [ -z "$used" ] || printf 'Standard NCASv3_T4 Family\\t%s\\t4\\tStandard NCASv3_T4 Family vCPUs\\n' "$used" ;;
  "vm create")
    error=$(next "${dir}/creates")
    [ -z "$error" ] || { echo "$error" >&2; exit 1; } ;;
esac
`,
    );
    chmodSync(join(dir, "az"), 0o755);
    const run = spawnSync("bash", ["-euo", "pipefail", "-c", '. "$0/common.sh"; create_gpu_vm --image test; echo STARTED', here], {
      encoding: "utf8",
      env: {
        ...process.env,
        PATH: `${dir}${delimiter}${process.env.PATH}`,
        NAME: "gpu-test",
        AZURE_LOCATION: "japanwest",
        QUOTA_WAIT_MINUTES: String(wait),
        QUOTA_POLL_SECONDS: "0.01",
      },
    });
    const calls = readFileSync(join(dir, "calls"), "utf8").trim().split("\n");
    const count = (call) => calls.filter((line) => line.startsWith(call)).length;
    return { ...run, started: run.stdout.includes("STARTED"), count };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("a free quota starts the VM at once", () => {
  const run = launch({ usage: [0] });
  assert.equal(run.status, 0, run.stderr);
  assert.equal(run.count("vm list-usage"), 1);
  assert.equal(run.count("vm create"), 1);
});

test("a quota in use is waited for, and nothing is made in Azure meanwhile", () => {
  const run = launch({ usage: [4, 4, 0] });
  assert.equal(run.status, 0, run.stderr);
  assert.equal(run.count("vm list-usage"), 3);
  assert.equal(run.count("network public-ip create"), 1);
  assert.match(run.stdout, /in use \(4 of 4 cores\)/);
});

test("losing the cores between the check and the create goes back to waiting", () => {
  for (const refusal of [
    "(QuotaExceeded) Operation could not be completed as it results in exceeding approved cores.",
    "(OperationNotAllowed) Operation could not be completed as it results in exceeding approved Standard NCASv3_T4 Family Cores quota.",
  ]) {
    const run = launch({ usage: [0, 4, 0], creates: [refusal, ""] });
    assert.equal(run.status, 0, run.stderr);
    assert.equal(run.count("vm create"), 2);
    assert.equal(run.count("vm delete"), 1);
    assert.equal(run.count("network public-ip delete"), 1);
  }
});

test("the wait ends in a failure once its time is up", () => {
  const busy = launch({ usage: [4], wait: 0 });
  assert.notEqual(busy.status, 0);
  assert.equal(busy.started, false);
  assert.equal(busy.count("vm create"), 0);
  assert.match(busy.stdout, /::error::The T4 quota was still in use after 0 minutes/);
  assert.notEqual(launch({ usage: [0], creates: ["(QuotaExceeded) no"], wait: 0 }).status, 0);
});

test("any other refusal fails at once", () => {
  const run = launch({ usage: [0], creates: ["(SkuNotAvailable) no capacity", ""] });
  assert.notEqual(run.status, 0);
  assert.equal(run.count("vm create"), 1);
});

test("an unreadable quota leaves the decision to Azure", () => {
  assert.equal(launch({ usage: [""] }).status, 0);
});
