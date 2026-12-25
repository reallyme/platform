#!/usr/bin/env node
// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import { existsSync } from "node:fs";

const coreUrl = process.env.RELEASE_READINESS_CORE_URL;
if (typeof coreUrl !== "string" || coreUrl.length === 0) {
  console.error("release readiness check failed: pinned core URL is unavailable");
  process.exit(1);
}
const { createReleaseReadinessContext } = await import(coreUrl);

const requireTrackedFiles =
  process.env.REALLYME_RELEASE_READINESS_REQUIRE_TRACKED === "1";
const context = createReleaseReadinessContext({
  scriptUrl: import.meta.url,
  requireTrackedFiles,
});

const {
  fail,
  assertCargoWorkspacePolicy,
  assertContains,
  assertNodeWorkflowJobsPinNode,
  assertProtobufFirstPolicy,
  assertRepositoryShapePolicy,
  assertReallyMeReleasePackagePolicy,
  assertRustReleasePolicy,
  assertRustSourcePolicy,
  assertTypeScriptSourcePolicy,
  assertSpdxHeaders,
  assertTextPolicy,
  assertWorkflowActionsPinned,
  loadTrackedFiles,
  readJson,
  readText,
} = context;

assertReallyMeReleasePackagePolicy({
  scriptPath: "scripts/check_release_readiness.mjs",
  version: "0.10.0",
});
assertWorkflowActionsPinned();
assertNodeWorkflowJobsPinNode({ nodeVersion: "26" });
assertCargoWorkspacePolicy({
  requireWorkspaceLints: true,
  requirePublishInclude: true,
  validatePublishablePathDependencies: true,
});
const rustWorkflow = ".github/workflows/rust-ci.yml";
const rustJob = "rust-fast";
const publishableCrates = [
  "reallyme-app-kit",
  "reallyme-foundationdb-kit",
  "reallyme-hsm-kit",
  "reallyme-mcp-kit",
  "reallyme-nats-kit",
  "reallyme-platform",
  "reallyme-postgres-kit",
  "reallyme-s3-kit",
  "reallyme-server-kit",
  "reallyme-typesense-kit",
  "reallyme-valkey-kit",
];
assertRustReleasePolicy({
  release: { workflow: rustWorkflow, job: rustJob, step: "Cargo test" },
  msrv: publishableCrates.map((packageName) => ({
    package: packageName,
    workflow: rustWorkflow,
    job: "rust-msrv",
    step: `Test ${packageName} at its MSRV`,
  })),
  dependencyReview: {
    workflow: rustWorkflow,
    job: rustJob,
    step: "Review locked dependencies",
  },
});
assertRustSourcePolicy({
  roots: ["."],
  generatedPrefixes: [
    "apps/example/contract/src/generated",
    "kits/app/src/generated",
    "kits/foundationdb/src/generated",
    "kits/hsm/src/generated/native",
    "kits/hsm/connect/src/generated/native",
    "kits/mcp/src/generated/native",
    "workers/example/src/generated/native",
    "crates/platform/src/generated/native",
    "conformance/contracts/vendor/connectrpc/src/guarded/generated",
    "kits/nats/src/generated/native",
    "kits/postgres/src/generated/native",
    "kits/s3/src/generated/native",
    "kits/server/src/generated/documents",
    "kits/server/src/generated/native",
    "kits/typesense/src/generated",
    "kits/valkey/src/generated/native",
    "servers/example/src/generated/documents",
    "apps/hsm-signing/contract/src/generated",
    "conformance/contracts/transport/src/generated",
    "conformance/contracts/vendor/connectrpc/src/generated",
  ],
  baselinePath: null,
  productionTargetLines: 500,
  productionHardLines: 500,
  testTargetLines: 800,
  testHardLines: 800,
  moduleHardLines: 100,
  forbidWildcardImports: true,
  forbidInlineTests: true,
  forbidSubstantiveFacades: true,
  forbidPanickingProductionCode: true,
  forbidDynamicErrorSurfaces: true,
});
const biomeConfigs = ["workers/example/biome.json", "kits/mcp/worker/biome.json"];
for (const path of biomeConfigs) {
  // A matching string elsewhere in the document cannot enable lint rules.
  const linter = readJson(path)?.linter;
  if (linter?.rules?.preset !== "recommended" || (linter.enabled !== undefined && linter.enabled !== true)) {
    fail(`${path} must enable the recommended Biome lint rules`);
  }
}
assertTypeScriptSourcePolicy({
  roots: ["workers/example/src", "kits/mcp/worker"],
  generatedPrefixes: ["kits/mcp/worker/src/generated", "workers/example/src/generated"],
  tsconfigPaths: ["workers/example/tsconfig.json", "kits/mcp/worker/tsconfig.json"],
  staticAnalysis: {
    files: biomeConfigs.map((path) => ({
      path,
      required: ["recommended"],
    })),
  },
  verification: [{
    roles: ["typecheck", "lint", "test"],
    command: "bash",
    args: ["scripts/build/check-worker.sh"],
  }],
});
assertSpdxHeaders({
  copyright: "SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited",
  license: "SPDX-License-Identifier: MIT OR Apache-2.0",
  exclusions: [
    {
      path: "apps/example/contract/src/generated",
      reason: "generated",
    },
    { path: "kits/app/src/generated", reason: "generated" },
    { path: "kits/mcp/worker/src/generated/package", reason: "generated" },
    { path: "kits/foundationdb/src/generated", reason: "generated" },
    { path: "apps/hsm-signing/contract/src/generated", reason: "generated" },
    { path: "conformance/contracts/transport/src/generated", reason: "generated" },
    {
      path: "conformance/contracts/vendor/connectrpc",
      reason: "vendored",
    },
  ],
  requireExclusionsMatched: true,
});
for (const path of loadTrackedFiles()) {
  if (
    (!path.endsWith(".md") && !path.endsWith(".txt")) ||
    !existsSync(path)
  ) {
    continue;
  }
  const text = readText(path);
  if (text.includes("SPDX-FileCopyrightText:") || text.includes("SPDX-License-Identifier:")) {
    fail(`${path} must not contain SPDX headers`);
  }
}
assertContains("LICENSE-MIT", "MIT License");
assertContains("LICENSE-APACHE", "Apache License");
assertContains("conformance/contracts/guarded-connect-codegen/LICENSE-MIT", "MIT License");
assertContains("conformance/contracts/guarded-connect-codegen/LICENSE-APACHE", "Apache License");
assertRepositoryShapePolicy({
  archetype: "platform-workspace",
  requiredLanes: [
    "crates",
    "kits",
    "apps",
    "servers",
    "workers",
    "conformance",
    "docs",
    "scripts",
    ".github",
  ],
  optionalLanes: [],
  exceptions: [],
  crates: [{ path: "crates/platform", role: "facade" }],
  subLanes: {
    apps: ["example", "hsm-signing", "platform"],
    kits: [
      "app",
      "foundationdb",
      "hsm",
      "mcp",
      "nats",
      "postgres",
      "s3",
      "server",
      "typesense",
      "valkey",
    ],
    servers: ["example"],
    workers: ["example"],
  },
  forbiddenPaths: [
    "src",
    "components",
    "apps/reallyme-domain",
    "kits/app/worker-mcp",
    "kits/reallyme-app-kit",
    "kits/reallyme-server-kit",
    "kits/reallyme-foundationdb-kit",
    "kits/reallyme-nats-kit",
    "kits/reallyme-postgres-kit",
    "kits/reallyme-s3-kit",
    "kits/reallyme-typesense-kit",
    "kits/reallyme-valkey-kit",
    "servers/example-server",
    "workers/example-worker",
  ],
  requireReleaseReadiness: true,
});
assertTextPolicy({
  files: [
    {
      path: "Cargo.toml",
      required: [
        "[workspace]",
        'license = "MIT OR Apache-2.0"',
        "overflow-checks = true",
      ],
      forbidden: ["[package]", "[patch.crates-io]"],
    },
    {
      path: "crates/platform/Cargo.toml",
      required: ['default = []', 'publish = ["crates-io"]'],
      forbidden: ['default = ["native-server"]'],
    },
  ],
});

assertProtobufFirstPolicy({
  contractPath: "docs/concepts/architecture.md",
  schemaPaths: [
    "apps/example/contract/proto/reallyme/example/v1/example.proto",
    "apps/example/contract/proto/reallyme/example/v1/failure.proto",
    "apps/hsm-signing/contract/proto/reallyme/platform/hsm/v1/signing.proto",
    "apps/platform/contract/proto/reallyme/platform/app/v1/app.proto",
    "apps/platform/contract/proto/reallyme/platform/documents/v1/documents.proto",
    "apps/platform/contract/proto/reallyme/platform/http/v1/http.proto",
    "apps/platform/contract/proto/reallyme/platform/mcp/v1/oauth.proto",
    "apps/platform/contract/proto/reallyme/platform/mcp/v1/request_validation.proto",
    "apps/platform/contract/proto/reallyme/platform/native/v1/native.proto",
    "apps/platform/contract/proto/reallyme/platform/sdk/v1/surface.proto",
    "apps/platform/contract/proto/reallyme/platform/storage/v1/tenant.proto",
    "apps/platform/contract/proto/reallyme/platform/typesense/v1/typesense.proto",
    "apps/platform/contract/proto/reallyme/conformance/v1/transport.proto",
  ],
  verification: {
    workflow: ".github/workflows/protobuf-ci.yml",
    job: "contracts",
    step: "Verify protobuf contracts",
    run: "scripts/conformance/verify-protobuf-contract.sh",
  },
});
