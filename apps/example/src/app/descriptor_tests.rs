// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_app_kit::{AppAdapterKind, AppName};

use super::{EXAMPLE_APP_NAME, example_app_descriptor};

#[test]
fn descriptor_declares_connect_http_server_and_worker_adapters() {
    let descriptor = example_app_descriptor().expect("valid example descriptor fixture");

    let name = AppName::new(EXAMPLE_APP_NAME).expect("valid example app name");
    assert_eq!(descriptor.metadata().name().as_str(), name.as_str());
    assert_eq!(
        descriptor.adapters(),
        &[
            AppAdapterKind::ConnectRpc,
            AppAdapterKind::Http,
            AppAdapterKind::Server,
            AppAdapterKind::Worker,
        ],
    );
    assert_eq!(descriptor.startup_checks().len(), 1);
    assert_eq!(descriptor.background_tasks().len(), 1);
    assert_eq!(descriptor.cleanup_hooks().len(), 1);
}
