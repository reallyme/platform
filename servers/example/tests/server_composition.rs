// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::process::Command;

#[test]
fn invalid_configuration_exits_without_exposing_inputs() -> std::io::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("private-config-marker.jsonc");
    std::fs::write(&path, br#"{"unknown":"private-content-marker"}"#)?;
    let output = Command::new(env!("CARGO_BIN_EXE_example-server"))
        .arg("--config")
        .arg(&path)
        .output()?;

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let diagnostic = std::str::from_utf8(&output.stderr).map_err(std::io::Error::other)?;
    assert!(diagnostic.contains("ServerConfigDocumentInvalid"));
    assert!(!diagnostic.contains("private-config-marker"));
    assert!(!diagnostic.contains("private-content-marker"));
    Ok(())
}
