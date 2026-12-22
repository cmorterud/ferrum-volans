// Decides whether a workflow run may start a GPU VM. The GPU runner is a
// self-hosted machine on a public repository, so only runs we trust reach it:
// a manual run, or a same-repository pull request that carries the opt-in label.
// Fork pull requests never do, whatever their label.
//
// The runner turns itself on once setup is done: every value the launcher needs
// is set in the `gpu` environment. GPU_RUNNER=off (a repository variable) is
// the only switch, and only turns it off.
//
// CLI (in a workflow, on the gpu environment): node tools/gpu-runner/guard.mjs <label>
// reads GITHUB_EVENT_NAME, GITHUB_EVENT_PATH, GITHUB_REPOSITORY, GPU_RUNNER and
// the setup values below, and writes allowed=true|false to GITHUB_OUTPUT.
import { appendFileSync, readFileSync } from "node:fs";

/** What the launcher needs from the gpu environment (variables, and the App key as a secret). */
export const SETUP_VALUES = ["AZURE_CLIENT_ID", "AZURE_TENANT_ID", "AZURE_SUBSCRIPTION_ID", "GPU_APP_CLIENT_ID", "GPU_APP_KEY"];

/** The setup values that are still empty. */
export function missingSetup(env) {
  return SETUP_VALUES.filter((name) => !env[name]?.trim());
}

/**
 * @param {{ eventName: string, event: any, repository: string, switchedOff?: string, missing?: string[], label: string }} run
 * @returns {{ allowed: boolean, reason: string }}
 */
export function gpuRunAllowed({ eventName, event, repository, switchedOff, missing = [], label }) {
  if (switchedOff?.trim().toLowerCase() === "off")
    return { allowed: false, reason: "the GPU runner is switched off (GPU_RUNNER is 'off')" };
  if (missing.length)
    return { allowed: false, reason: `GPU runner setup isn't finished (no ${missing.join(", ")} in the gpu environment)` };
  // A manual run can name any branch, but only people with write access can start one.
  if (eventName === "workflow_dispatch") return { allowed: true, reason: "manual run" };
  if (eventName !== "pull_request") return { allowed: false, reason: `the ${eventName} event never starts a GPU VM` };
  const pr = event?.pull_request;
  const head = pr?.head?.repo?.full_name;
  if (!head || head.toLowerCase() !== repository.toLowerCase()) {
    return { allowed: false, reason: "pull requests from forks never start a GPU VM" };
  }
  const labels = (pr.labels ?? []).map((l) => l.name);
  if (!labels.includes(label)) return { allowed: false, reason: `the pull request does not have the ${label} label` };
  // Adding some other label must not start a second profile of the same commit.
  if (event.action === "labeled" && event.label?.name !== label) {
    return { allowed: false, reason: `the ${event.label?.name} label was added, not ${label}` };
  }
  if (!["labeled", "synchronize", "reopened", "opened"].includes(event.action)) {
    return { allowed: false, reason: `the pull request was ${event.action}` };
  }
  return { allowed: true, reason: `pull request with the ${label} label (${event.action})` };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const label = process.argv[2];
  if (!label) throw Error("Usage: guard.mjs <label>");
  const eventName = process.env.GITHUB_EVENT_NAME ?? "";
  const event = process.env.GITHUB_EVENT_PATH ? JSON.parse(readFileSync(process.env.GITHUB_EVENT_PATH, "utf8")) : {};
  const result = gpuRunAllowed({
    eventName,
    event,
    repository: process.env.GITHUB_REPOSITORY ?? "",
    switchedOff: process.env.GPU_RUNNER,
    missing: missingSetup(process.env),
    label,
  });
  console.log(`${result.allowed ? "Starting" : "Not starting"} a GPU VM: ${result.reason}.`);
  if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `allowed=${result.allowed}\n`);
  if (process.env.GITHUB_STEP_SUMMARY && !result.allowed) {
    appendFileSync(process.env.GITHUB_STEP_SUMMARY, `GPU runner not used: ${result.reason}.\n`);
  }
}
