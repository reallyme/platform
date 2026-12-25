#!/usr/bin/env node
// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from "node:assert/strict";
import test from "node:test";

import { decodePreflight, encodePreflight } from "./generated/preflight.mjs";
import {
  ReleaseAttestationError,
  selectLatestPreflightRun,
  verifyAttestationDocument,
  verifyReleaseAttestation,
  verifyWorkflowRun,
} from "./verify_release_attestation.mjs";

const releaseSha = "a".repeat(40);
const expected = Object.freeze({
  repository: "reallyme/platform",
  runId: 123,
  releaseSha,
  releaseVersion: "0.1.0",
});
const attestation = (overrides = {}) => ({
  schema: "reallyme.platform.crates_preflight.v1",
  repository: expected.repository,
  workflow: "crates-package-preflight.yml",
  run_id: expected.runId,
  run_attempt: 1,
  release_sha: releaseSha,
  version: expected.releaseVersion,
  ...overrides,
});
const workflowRun = (overrides = {}) => ({
  workflow_id: 456,
  id: expected.runId,
  event: "workflow_dispatch",
  head_branch: "main",
  head_sha: releaseSha,
  status: "completed",
  conclusion: "success",
  run_attempt: 1,
  path: ".github/workflows/crates-package-preflight.yml",
  ...overrides,
});
const listedWorkflowRun = (overrides = {}) => ({
  ...workflowRun(),
  display_title: `Preflight crates ${expected.releaseVersion} ${releaseSha}`,
  ...overrides,
});

test("preflight codec preserves the writer format and rejects ambiguous artifacts", () => {
  const original = JSON.stringify(attestation(), null, 2) + "\n";
  assert.equal(encodePreflight(attestation()), original);
  assert.deepEqual(decodePreflight(original), attestation());
  for (const invalid of [
    original.replace("{", '{"run_id":42,'),
    original.replace("123", "123.00000000000000001"),
    original.replace("123", "9007199254740992"),
    original.replace("123", "0"),
    original.replace("123", '"123"'),
    original.slice(0, -3),
    "null",
  ]) {
    assert.equal(decodePreflight(invalid), undefined);
  }
  assert.equal(encodePreflight(attestation({ run_attempt: 2 ** 32 })), undefined);
});

test("reviewed attestation accepts the exact run, commit, and version", () => {
  assert.doesNotThrow(() => verifyAttestationDocument(attestation(), expected));
  assert.doesNotThrow(() =>
    verifyWorkflowRun(workflowRun(), {
      workflowId: 456,
      runId: expected.runId,
      releaseSha,
    }),
  );
});

test("attestation rejects mismatched inputs and unreviewed fields", () => {
  for (const candidate of [
    attestation({ version: "0.2.0" }),
    attestation({ release_sha: "b".repeat(40) }),
    attestation({ run_id: 124 }),
    attestation({ extra: true }),
  ]) {
    assert.throws(
      () => verifyAttestationDocument(candidate, expected),
      ReleaseAttestationError,
    );
  }
});

test("an uploaded package cannot authorize publication before the entire preflight succeeds", () => {
  // The archive job can finish while the repository checks are still running.
  verifyAttestationDocument(attestation(), expected);
  for (const candidate of [
    workflowRun({ status: "in_progress", conclusion: null }),
    workflowRun({ conclusion: "cancelled" }),
    workflowRun({ conclusion: "timed_out" }),
    workflowRun({ conclusion: "failure" }),
  ]) {
    assert.throws(
      () => verifyWorkflowRun(candidate, { workflowId: 456, runId: expected.runId, releaseSha }),
      { name: "ReleaseAttestationError", code: "preflight-run-mismatch" },
    );
  }
});

test("rerun, wrong-branch, and wrong-workflow runs fail closed", () => {
  for (const candidate of [
    workflowRun({ run_attempt: 2 }),
    workflowRun({ head_branch: "feature" }),
    workflowRun({ workflow_id: 457 }),
    workflowRun({ path: ".github/workflows/other.yml@refs/heads/main" }),
  ]) {
    assert.throws(
      () =>
        verifyWorkflowRun(candidate, {
          workflowId: 456,
          runId: expected.runId,
          releaseSha,
        }),
      ReleaseAttestationError,
    );
  }
});

test("automatic resolution selects the latest exact successful preflight", () => {
  const latest = selectLatestPreflightRun(
    {
      workflow_runs: [
        listedWorkflowRun({ id: 121 }),
        listedWorkflowRun({ id: 123 }),
        listedWorkflowRun({ id: 124, head_sha: "b".repeat(40) }),
      ],
    },
    {
      workflowId: 456,
      releaseSha,
      releaseVersion: expected.releaseVersion,
    },
  );
  assert.equal(latest.id, 123);
});

test("newer failed, running, wrong-version, and rerun preflights fail closed", () => {
  const rejectedLatestRuns = [
    listedWorkflowRun({ id: 124, conclusion: "failure" }),
    listedWorkflowRun({ id: 124, conclusion: null, status: "in_progress" }),
    listedWorkflowRun({
      id: 124,
      display_title: `Preflight crates 0.2.0 ${releaseSha}`,
    }),
    listedWorkflowRun({ id: 124, run_attempt: 2 }),
  ];
  for (const rejected of rejectedLatestRuns) {
    assert.throws(
      () =>
        selectLatestPreflightRun(
          { workflow_runs: [listedWorkflowRun({ id: 123 }), rejected] },
          {
            workflowId: 456,
            releaseSha,
            releaseVersion: expected.releaseVersion,
          },
        ),
      ReleaseAttestationError,
    );
  }
});

test("automatic resolution rejects missing and malformed workflow results", () => {
  for (const candidate of [{}, { workflow_runs: [] }, { workflow_runs: [null] }]) {
    assert.throws(
      () =>
        selectLatestPreflightRun(candidate, {
          workflowId: 456,
          releaseSha,
          releaseVersion: expected.releaseVersion,
        }),
      ReleaseAttestationError,
    );
  }
});

test("waiting rejects a zero polling interval before querying GitHub", () => {
  assert.throws(
    () =>
      verifyReleaseAttestation({
        env: {
          GITHUB_REPOSITORY: expected.repository,
          RELEASE_SHA: releaseSha,
          RELEASE_VERSION: expected.releaseVersion,
          GITHUB_SHA: releaseSha,
          GH_TOKEN: "test-placeholder",
          RELEASE_ATTESTATION_WAIT_SECONDS: "60",
          RELEASE_ATTESTATION_POLL_SECONDS: "0",
        },
      }),
    {
      name: "ReleaseAttestationError",
      code: "invalid-release-attestation-poll-seconds",
    },
  );
});
