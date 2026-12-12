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
  assertWorkflowRunStep,
  loadTrackedFiles,
  readText,
} = context;

assertReallyMeReleasePackagePolicy({
  scriptPath: "scripts/check_release_readiness.mjs",
  version: "0.9.18",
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
    job: rustJob,
    step: `Test ${packageName} at its MSRV`,
  })),
  dependencyReview: {
    workflow: rustWorkflow,
    job: rustJob,
    step: "Review locked dependencies",
  },
});
assertWorkflowRunStep(
  rustWorkflow,
  "Test reallyme-mcp-kit at its MSRV",
  "cargo +1.100.0 test --locked --package reallyme-mcp-kit --all-features",
  rustJob,
);
assertRustSourcePolicy({
  roots: ["."],
  generatedPrefixes: [
    "apps/example/contract/src/generated",
    "kits/app/src/generated",
    "kits/foundationdb/src/generated",
    "apps/hsm-signing/contract/src/generated",
    "conformance/contracts/vendor/connectrpc/src/generated",
  ],
  baselinePath: null,
  productionTargetLines: 500,
  productionHardLines: 500,
  testTargetLines: 800,
  testHardLines: 800,
  moduleHardLines: 200,
  forbidWildcardImports: true,
  forbidInlineTests: true,
  forbidSubstantiveFacades: true,
  forbidPanickingProductionCode: true,
  forbidDynamicErrorSurfaces: true,
});
assertTypeScriptSourcePolicy({
  roots: ["workers/example/src", "kits/mcp/worker"],
  generatedPrefixes: ["kits/mcp/worker/src/generated"],
  tsconfigPaths: ["workers/example/tsconfig.json", "kits/mcp/worker/tsconfig.json"],
  staticAnalysis: {
    files: [
      { path: "workers/example/biome.json", required: ['"preset": "recommended"'] },
      { path: "kits/mcp/worker/biome.json", required: ['"preset": "recommended"'] },
    ],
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
  // These files use the licenses checked below.
  excludedPrefixes: [
    "conformance/contracts/guarded-connect-codegen",
    "kits/mcp/worker/index.ts",
    "kits/mcp/worker/serve_stateless_mcp.ts",
  ],
  exclusions: [
    {
      path: "apps/example/contract/src/generated",
      reason: "generated",
    },
    { path: "kits/app/src/generated", reason: "generated" },
    { path: "kits/mcp/worker/src/generated/package", reason: "generated" },
    { path: "kits/foundationdb/src/generated", reason: "generated" },
    { path: "apps/hsm-signing/contract/src/generated", reason: "generated" },
    {
      path: "conformance/contracts/vendor/connectrpc",
      reason: "vendored",
    },
  ],
  requireExclusionsMatched: true,
});
for (const path of loadTrackedFiles()) {
  if (path === "kits/mcp/worker/index.ts" ||
      path === "kits/mcp/worker/serve_stateless_mcp.ts") {
    const [copyright, license] = readText(path).split("\n", 2);
    if (copyright !== "// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited" ||
        license !== "// SPDX-License-Identifier: Proprietary") {
      fail(`${path} must carry the Worker transport's SPDX headers`);
    }
  }
  if (path.startsWith("conformance/contracts/guarded-connect-codegen/") &&
      (path.endsWith(".rs") || path.endsWith("/Cargo.toml"))) {
    const [copyright, license] = readText(path).split("\n", 2);
    if (!copyright.endsWith("SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited") ||
        !license.endsWith("SPDX-License-Identifier: AGPL-3.0-only")) {
      fail(`${path} must carry the generator's SPDX headers`);
    }
  }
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
    "apps/platform/contract/proto/reallyme/platform/http/v1/http.proto",
    "apps/platform/contract/proto/reallyme/platform/mcp/v1/oauth.proto",
    "apps/platform/contract/proto/reallyme/platform/mcp/v1/request_validation.proto",
    "apps/platform/contract/proto/reallyme/platform/storage/v1/tenant.proto",
  ],
  verification: {
    workflow: ".github/workflows/protobuf-ci.yml",
    job: "contracts",
    step: "Verify protobuf contracts",
    run: "scripts/conformance/verify-protobuf-contract.sh",
  },
});
