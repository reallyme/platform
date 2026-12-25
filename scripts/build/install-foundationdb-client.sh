#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail

# Only install the pinned Linux client after verifying the downloaded package.
[[ "${FDB_VERSION:?}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
[[ "${FDB_CLIENT_SHA256:?}" =~ ^[0-9a-f]{64}$ ]]
package_name="foundationdb-clients_${FDB_VERSION}-1_amd64.deb"
package_path="${RUNNER_TEMP:?}/$package_name"
curl --fail-with-body --location --proto '=https' --tlsv1.2 \
  --retry 5 --retry-all-errors \
  --output "$package_path" \
  "https://github.com/apple/foundationdb/releases/download/${FDB_VERSION}/${package_name}"
printf '%s  %s\n' "$FDB_CLIENT_SHA256" "$package_path" | sha256sum --check --strict
sudo dpkg -i "$package_path"
