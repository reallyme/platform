// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/postgres_sdk_error.proto. Do not edit.

/// PostgreSQL kit error.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum PostgresError {
    /// Configuration failed validation.
    #[error("postgres configuration failed validation")]
    Config {
        /// Invalid configuration field.
        field: PostgresConfigField,
        /// Stable validation reason.
        reason: PostgresConfigErrorReason,
    },
    /// Pool or connection setup failed.
    #[error("postgres setup failed")]
    Setup {
        /// Stable setup reason.
        reason: PostgresSetupErrorReason,
    },
    /// Query execution failed.
    #[error("postgres query failed")]
    Query {
        /// Stable query reason.
        reason: PostgresQueryErrorReason,
    },
}

/// PostgreSQL configuration field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgresConfigField {
    /// Prefix used to derive PostgreSQL environment-variable names.
    EnvironmentPrefix,
    /// PostgreSQL connection URI.
    ConnectionUri,
    /// Application name.
    ApplicationName,
    /// Maximum pool size.
    MaxPoolSize,
    /// Minimum idle pool size.
    MinPoolSize,
    /// Connection timeout.
    ConnectionTimeoutMillis,
    /// Transport security mode.
    TransportSecurity,
    /// Private TLS CA certificate path.
    TlsCaCertificatePath,
    /// Statement timeout.
    StatementTimeoutMillis,
    /// Lock timeout.
    LockTimeoutMillis,
    /// Idle transaction timeout.
    IdleTransactionTimeoutMillis,
}

/// PostgreSQL configuration validation reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgresConfigErrorReason {
    /// Required value was empty.
    Empty,
    /// Numeric value was zero.
    Zero,
    /// Numeric value exceeded the accepted maximum.
    TooLarge,
    /// Value could not be parsed.
    InvalidSyntax,
    /// Value was not valid Unicode at the process environment boundary.
    InvalidEncoding,
    /// Value conflicts with another explicitly selected option.
    Incompatible,
}

/// PostgreSQL setup failure reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgresSetupErrorReason {
    /// Connection URI could not be parsed by the PostgreSQL client.
    InvalidConnectionUri,
    /// Pool construction or first connection acquisition failed.
    PoolUnavailable,
    /// TLS trust roots could not be loaded.
    TlsTrustUnavailable,
    /// A custom TLS trust file was malformed or contained no certificates.
    TlsTrustInvalid,
    /// A custom TLS trust file exceeded the bounded startup policy.
    TlsTrustTooLarge,
    /// TLS client configuration could not be constructed.
    TlsConfigurationUnavailable,
}

/// PostgreSQL query failure reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgresQueryErrorReason {
    /// A pooled connection could not be acquired.
    ConnectionUnavailable,
    /// A query failed.
    QueryFailed,
    /// PostgreSQL rejected the transaction due to a serialization conflict.
    SerializationConflict,
    /// PostgreSQL detected a transaction deadlock.
    DeadlockDetected,
    /// A schema constraint rejected the operation.
    ConstraintViolation,
    /// A requested lock could not be acquired within policy.
    LockUnavailable,
    /// PostgreSQL cancelled the query, including statement-timeout expiry.
    QueryCancelled,
    /// A transaction failed to begin, commit, or roll back.
    TransactionFailed,
    /// The application migration lock could not be acquired.
    MigrationLockUnavailable,
}

/// Bounded guidance for an app-owned retry policy.
///
/// A retry hint never makes an operation safe to retry by itself. Callers must
/// still prove idempotency and enforce bounded attempts, deadlines, and jitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgresRetryHint {
    /// Do not automatically retry this failure.
    DoNotRetry,
    /// Restart the complete transaction from its first statement.
    RestartTransaction,
    /// Retry only when the complete operation is idempotent.
    RetryIdempotentOperation,
    /// Retry an idempotent operation after bounded randomized backoff.
    RetryIdempotentOperationAfterBackoff,
}

/// PostgreSQL kit result.
pub type PostgresResult<T> = Result<T, PostgresError>;

const _: fn(&tokio_postgres::Error) -> PostgresError = PostgresError::from_query_error;

const _: fn(&tokio_postgres::Error) -> PostgresQueryErrorReason =
    PostgresQueryErrorReason::classify;

const _: fn(PostgresQueryErrorReason) -> PostgresRetryHint = PostgresQueryErrorReason::retry_hint;
