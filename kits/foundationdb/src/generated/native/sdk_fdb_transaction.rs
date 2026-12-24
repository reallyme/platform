// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_fdb_transaction.proto. Do not edit.

/// Typed read-optimized transaction behavior.
///
/// Reads usually benefit from smaller deadlines and lower retry pressure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadTxnPolicy {
    retry_limit: u32,
    time_out: Duration,
}

/// Typed mutation-optimized transaction behavior.
///
/// Write paths should keep the higher timeout and retries needed for fan-out
/// and conflict chains on contended keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteTxnPolicy {
    retry_limit: u32,
    time_out: Duration,
}

/// Bounded transaction policy accepted by tenant operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenantTransactionPolicy {
    /// Read with a validated retry and timeout budget.
    Read(ReadTxnPolicy),
    /// Mutation with a validated retry and timeout budget.
    Write(WriteTxnPolicy),
}

/// Transaction policy construction that failed validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum TransactionPolicyError {
    /// Retry budget must be within safe operating range.
    #[error("retry limit must be between {min} and {max}")]
    InvalidRetryLimit {
        /// The minimum allowed retry attempts.
        min: u32,
        /// The maximum allowed retry attempts.
        max: u32,
        /// Caller-provided value.
        value: u32,
    },
    /// Timeout must be in the configured policy window.
    #[error("transaction timeout must be between {min_ms}ms and {max_ms}ms")]
    InvalidTimeout {
        /// Minimum timeout in milliseconds.
        min_ms: u64,
        /// Maximum timeout in milliseconds.
        max_ms: u64,
        /// Caller-provided timeout in milliseconds.
        value_ms: u64,
    },
}

const _: fn(u32, Duration) -> Result<ReadTxnPolicy, TransactionPolicyError> =
    ReadTxnPolicy::try_new;

const _: fn() -> ReadTxnPolicy = ReadTxnPolicy::default;

const _: fn(&ReadTxnPolicy) -> u32 = ReadTxnPolicy::retry_limit;

const _: fn(&ReadTxnPolicy) -> Duration = ReadTxnPolicy::time_out;

const _: fn(ReadTxnPolicy) -> foundationdb::TransactOption = ReadTxnPolicy::to_transact_option;

const _: fn(u32, Duration) -> Result<WriteTxnPolicy, TransactionPolicyError> =
    WriteTxnPolicy::try_new;

const _: fn() -> WriteTxnPolicy = WriteTxnPolicy::default;

const _: fn(&WriteTxnPolicy) -> u32 = WriteTxnPolicy::retry_limit;

const _: fn(&WriteTxnPolicy) -> Duration = WriteTxnPolicy::time_out;

const _: fn(WriteTxnPolicy) -> foundationdb::TransactOption = WriteTxnPolicy::to_transact_option;

const _: fn() -> foundationdb::TransactOption = self::idempotent_read_option;

const _: fn() -> foundationdb::TransactOption = self::mutation_option;
