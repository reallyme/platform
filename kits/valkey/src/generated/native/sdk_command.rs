// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/valkey_sdk_command.proto. Do not edit.

/// A command constructed with an app-owned, compile-time command name.
pub struct ValkeyCommand {
    inner: Cmd,
}

/// A pipeline containing only commands constructed through [`valkey_command`].
pub struct ValkeyPipeline {
    inner: Pipeline,
}

impl ValkeyCommand {
    /// Appends an encoded argument without changing the selected command.
    pub fn arg<T: ToRedisArgs>(&mut self, value: T) -> &mut Self {
        self.arg_impl::<T>(value)
    }
}

const _: fn(&mut ValkeyPipeline, ValkeyCommand) -> &mut ValkeyPipeline =
    ValkeyPipeline::add_command;

const _: fn(&mut ValkeyPipeline) -> &mut ValkeyPipeline = ValkeyPipeline::atomic;

const _: fn(&'static str) -> ValkeyCommand = self::valkey_command;

const _: fn() -> ValkeyPipeline = self::valkey_pipeline;
