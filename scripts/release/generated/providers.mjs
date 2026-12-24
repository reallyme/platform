// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

const record = (value) => value !== null && typeof value === "object" && !Array.isArray(value);

function decode(contents, validate) {
  if (typeof contents !== "string") return undefined;
  try {
    const value = JSON.parse(contents);
    return validate(value) ? value : undefined;
  } catch {
    return undefined;
  }
}

function validCargoMetadata(value) {
  return record(value) &&
    typeof value.target_directory === "string" &&
    Array.isArray(value.packages) && value.packages.every((item) => validCargoPackage(item));
}

function validCargoPackage(value) {
  return record(value) &&
    typeof value.name === "string" &&
    typeof value.version === "string" &&
    Array.isArray(value.publish) && value.publish.every((item) => typeof item === "string") &&
    (value.description === undefined || value.description === null || typeof value.description === "string") &&
    (value.repository === undefined || value.repository === null || typeof value.repository === "string") &&
    (value.license === undefined || value.license === null || typeof value.license === "string") &&
    Array.isArray(value.dependencies) && value.dependencies.every((item) => validCargoDependency(item));
}

function validCargoDependency(value) {
  return record(value) &&
    typeof value.name === "string" &&
    typeof value.req === "string" &&
    (value.package === undefined || value.package === null || typeof value.package === "string") &&
    (value.path === undefined || value.path === null || typeof value.path === "string") &&
    (value.source === null || typeof value.source === "string");
}

function validGithubWorkflow(value) {
  return record(value) &&
    Number.isSafeInteger(value.id) && value.id > 0;
}

function validGithubWorkflowRuns(value) {
  return record(value) &&
    Array.isArray(value.workflow_runs) && value.workflow_runs.every((item) => validGithubWorkflowRun(item));
}

function validGithubWorkflowRun(value) {
  return record(value) &&
    Number.isSafeInteger(value.id) && value.id > 0 &&
    Number.isSafeInteger(value.workflow_id) && value.workflow_id > 0 &&
    Number.isSafeInteger(value.run_attempt) && value.run_attempt > 0 && value.run_attempt <= 0xffff_ffff &&
    typeof value.display_title === "string" &&
    typeof value.event === "string" &&
    typeof value.head_branch === "string" &&
    typeof value.head_sha === "string" &&
    typeof value.path === "string" &&
    typeof value.status === "string" &&
    (value.conclusion === null || typeof value.conclusion === "string");
}

function validGithubRef(value) {
  return record(value) &&
    validGithubObject(value.object);
}

function validGithubObject(value) {
  return record(value) &&
    typeof value.sha === "string";
}

export const decodeCargoMetadata = (contents) => decode(contents, validCargoMetadata);
export const decodeGithubWorkflow = (contents) => decode(contents, validGithubWorkflow);
export const decodeGithubWorkflowRuns = (contents) => decode(contents, validGithubWorkflowRuns);
export const decodeGithubWorkflowRun = (contents) => decode(contents, validGithubWorkflowRun);
export const decodeGithubRef = (contents) => decode(contents, validGithubRef);
