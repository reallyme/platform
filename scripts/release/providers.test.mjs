// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from "node:assert/strict";
import test from "node:test";
import {
  decodeCargoMetadata,
  decodeGithubRef,
  decodeGithubWorkflow,
  decodeGithubWorkflowRun,
  decodeGithubWorkflowRuns,
} from "./generated/providers.mjs";

test("Cargo dependency ordering requires explicit source and registry metadata", () => {
  const dependency = { name: "core", source: null, path: "/workspace/core", req: "^1" };
  const pkg = { name: "app", version: "1.0.0", publish: ["crates-io"], dependencies: [dependency] };
  const metadata = { target_directory: "/workspace/target", packages: [pkg], workspace_members: [] };
  assert.deepEqual(decodeCargoMetadata(JSON.stringify(metadata)), metadata);
  for (const change of [
    { publish: null },
    { publish: [null] },
    { dependencies: [null] },
    { dependencies: [{ ...dependency, source: undefined }] },
    { dependencies: [{ ...dependency, req: 1 }] },
  ]) {
    const input = { ...metadata, packages: [{ ...pkg, ...change }] };
    assert.equal(decodeCargoMetadata(JSON.stringify(input)), undefined);
  }
});

test("GitHub metadata accepts pending runs and rejects unsafe identifiers and malformed references", () => {
  const run = {
    id: 123,
    workflow_id: 456,
    run_attempt: 1,
    display_title: "Preflight",
    event: "workflow_dispatch",
    head_branch: "main",
    head_sha: "a".repeat(40),
    path: ".github/workflows/crates-package-preflight.yml",
    status: "queued",
    conclusion: null,
  };
  const list = { workflow_runs: [run] };
  assert.deepEqual(decodeGithubWorkflowRuns(JSON.stringify(list)), list);
  assert.deepEqual(decodeGithubWorkflowRun(JSON.stringify(run)), run);
  assert.deepEqual(decodeGithubWorkflow('{"id":456}'), { id: 456 });
  assert.equal(decodeGithubWorkflow('{"id":9007199254740992}'), undefined);
  assert.equal(decodeGithubWorkflowRuns('{"workflow_runs":[null]}'), undefined);
  assert.equal(decodeGithubWorkflowRun(JSON.stringify({ ...run, run_attempt: 0 })), undefined);
  assert.equal(decodeGithubRef('{"object":{"sha":1}}'), undefined);
  assert.equal(decodeGithubRef("{"), undefined);
  assert.deepEqual(decodeGithubRef('{"object":{"sha":"a"}}'), { object: { sha: "a" } });
});
