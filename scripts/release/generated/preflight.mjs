// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

const keys = Object.freeze(["schema", "repository", "workflow", "run_id", "run_attempt", "release_sha", "version"]);

export const validPreflight = (value) =>
  value !== null && typeof value === "object" && !Array.isArray(value) &&
  Object.keys(value).length === keys.length && keys.every((key) => Object.hasOwn(value, key)) &&
  typeof value.schema === "string" &&
  typeof value.repository === "string" &&
  typeof value.workflow === "string" &&
  Number.isSafeInteger(value.run_id) &&
  value.run_id > 0 &&
  Number.isSafeInteger(value.run_attempt) &&
  value.run_attempt > 0 &&
  value.run_attempt <= 0xffff_ffff &&
  typeof value.release_sha === "string" &&
  typeof value.version === "string";

export const encodePreflight = (value) =>
  validPreflight(value) ? JSON.stringify(value, keys, 2) + "\n" : undefined;

export const decodePreflight = (contents) => {
  if (typeof contents !== "string") return undefined;
  try {
    const value = JSON.parse(contents);
    return encodePreflight(value) === contents ? value : undefined;
  } catch {
    return undefined;
  }
};
