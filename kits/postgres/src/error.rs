// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typed PostgreSQL kit errors.

use std::error::Error as StdError;
use std::io;

use thiserror::Error;

const MAX_ERROR_SOURCE_DEPTH: usize = 8;

include!("generated/native/sdk_error.rs");

impl PostgresError {
    /// Converts a driver query error into the stable, non-sensitive kit error.
    pub fn from_query_error(error: &tokio_postgres::Error) -> Self {
        Self::Query {
            reason: PostgresQueryErrorReason::classify(error),
        }
    }
}

impl PostgresQueryErrorReason {
    /// Classifies a driver error without retaining server messages, SQL text,
    /// identifiers, or other potentially sensitive diagnostic fields.
    pub fn classify(error: &tokio_postgres::Error) -> Self {
        if error.code().is_none() && has_transport_failure(error) {
            return Self::ConnectionUnavailable;
        }
        classify_sqlstate(
            error.code().map(tokio_postgres::error::SqlState::code),
            error.is_closed(),
        )
    }

    /// Returns conservative retry guidance for this stable error category.
    pub const fn retry_hint(self) -> PostgresRetryHint {
        match self {
            Self::SerializationConflict | Self::DeadlockDetected => {
                PostgresRetryHint::RestartTransaction
            }
            Self::ConnectionUnavailable => PostgresRetryHint::RetryIdempotentOperation,
            Self::LockUnavailable => PostgresRetryHint::RetryIdempotentOperationAfterBackoff,
            Self::QueryFailed
            | Self::ConstraintViolation
            | Self::QueryCancelled
            | Self::TransactionFailed
            | Self::MigrationLockUnavailable => PostgresRetryHint::DoNotRetry,
        }
    }
}

fn has_transport_failure(error: &(dyn StdError + 'static)) -> bool {
    let mut source = Some(error);
    for _ in 0..MAX_ERROR_SOURCE_DEPTH {
        let Some(current) = source else {
            return false;
        };
        if current.is::<tokio::time::error::Elapsed>() {
            return true;
        }
        if let Some(io_error) = current.downcast_ref::<io::Error>()
            && matches!(
                io_error.kind(),
                io::ErrorKind::BrokenPipe
                    | io::ErrorKind::ConnectionAborted
                    | io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::NotConnected
                    | io::ErrorKind::TimedOut
                    | io::ErrorKind::UnexpectedEof
                    | io::ErrorKind::WouldBlock
            )
        {
            return true;
        }
        source = current.source();
    }
    false
}

fn classify_sqlstate(code: Option<&str>, connection_closed: bool) -> PostgresQueryErrorReason {
    if connection_closed {
        return PostgresQueryErrorReason::ConnectionUnavailable;
    }

    match code {
        Some("40001") => PostgresQueryErrorReason::SerializationConflict,
        Some("40P01") => PostgresQueryErrorReason::DeadlockDetected,
        Some("55P03") => PostgresQueryErrorReason::LockUnavailable,
        Some("57014") => PostgresQueryErrorReason::QueryCancelled,
        Some("53300" | "57P01" | "57P02" | "57P03") => {
            PostgresQueryErrorReason::ConnectionUnavailable
        }
        Some(value) if value.starts_with("08") => PostgresQueryErrorReason::ConnectionUnavailable,
        Some(value) if value.starts_with("23") => PostgresQueryErrorReason::ConstraintViolation,
        Some(_) | None => PostgresQueryErrorReason::QueryFailed,
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
