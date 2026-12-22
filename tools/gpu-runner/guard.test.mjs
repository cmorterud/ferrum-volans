import assert from "node:assert/strict";
import test from "node:test";
import { gpuRunAllowed, missingSetup } from "./guard.mjs";

const repository = "cmorterud/ferrum-volans";
const label = "gpu-profile";
const pr = (action, { head = repository, labels = [label], added } = {}) => ({
  action,
  label: added ? { name: added } : undefined,
  pull_request: { head: { repo: { full_name: head } }, labels: labels.map((name) => ({ name })) },
});
const check = (eventName, event = {}, extra = {}) => gpuRunAllowed({ eventName, event, repository, label, ...extra });

test("the runner turns on by itself once setup is done, and GPU_RUNNER=off turns it off", () => {
  assert.equal(check("workflow_dispatch").allowed, true);
  for (const switchedOff of [undefined, "", "on"]) assert.equal(check("workflow_dispatch", {}, { switchedOff }).allowed, true);
  for (const switchedOff of ["off", "OFF", " off "]) assert.equal(check("workflow_dispatch", {}, { switchedOff }).allowed, false);
  assert.equal(check("pull_request", pr("labeled", { added: label }), { switchedOff: "off" }).allowed, false);
});

test("nothing starts until every setup value is in the gpu environment", () => {
  const all = { AZURE_CLIENT_ID: "a", AZURE_TENANT_ID: "t", AZURE_SUBSCRIPTION_ID: "s", GPU_APP_CLIENT_ID: "Iv1", GPU_APP_KEY: "pem" };
  assert.deepEqual(missingSetup(all), []);
  assert.deepEqual(missingSetup({ ...all, GPU_APP_KEY: "", AZURE_TENANT_ID: " " }), ["AZURE_TENANT_ID", "GPU_APP_KEY"]);
  assert.equal(missingSetup({}).length, 5);
  const result = check("workflow_dispatch", {}, { missing: missingSetup({ ...all, GPU_APP_KEY: "" }) });
  assert.equal(result.allowed, false);
  assert.match(result.reason, /GPU_APP_KEY/);
});

test("a manual run starts a VM", () => {
  assert.equal(check("workflow_dispatch").allowed, true);
});

test("a same-repository pull request starts a VM when the label is added or it gets new commits", () => {
  assert.equal(check("pull_request", pr("labeled", { added: label })).allowed, true);
  assert.equal(check("pull_request", pr("synchronize")).allowed, true);
  assert.equal(check("pull_request", pr("reopened")).allowed, true);
});

test("fork pull requests never start a VM, labelled or not", () => {
  assert.equal(check("pull_request", pr("labeled", { head: "stranger/ferrum-volans", added: label })).allowed, false);
  assert.equal(check("pull_request", pr("synchronize", { head: "stranger/ferrum-volans" })).allowed, false);
  // A deleted fork has no head repository at all.
  assert.equal(
    check("pull_request", { action: "synchronize", pull_request: { head: { repo: null }, labels: [{ name: label }] } }).allowed,
    false,
  );
});

test("pull requests without the label, or with another label added, do not start a VM", () => {
  assert.equal(check("pull_request", pr("synchronize", { labels: [] })).allowed, false);
  assert.equal(check("pull_request", pr("labeled", { labels: [label, "documentation"], added: "documentation" })).allowed, false);
  assert.equal(check("pull_request", pr("closed")).allowed, false);
});

test("other events never start a VM", () => {
  for (const name of ["pull_request_target", "issue_comment", "workflow_run", "push", "schedule", "release"])
    assert.equal(check(name, pr("labeled")).allowed, false);
});
