// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Explicit PostgreSQL transaction and migration policies.

use tokio_postgres::{IsolationLevel, Transaction};

use crate::connector::PostgresPooledConnection;
use crate::error::{PostgresError, PostgresQueryErrorReason, PostgresResult};

include!("generated/native/sdk_transaction.rs");

impl PostgresTransactionPolicy {
    /// Creates an explicit transaction policy.
    pub const fn new(isolation_level: PostgresIsolationLevel, read_only: bool) -> Self {
        Self {
            isolation_level,
            read_only,
        }
    }

    /// Returns the selected isolation level.
    pub const fn isolation_level(self) -> PostgresIsolationLevel {
        self.isolation_level
    }

    /// Returns whether PostgreSQL must reject writes in the transaction.
    pub const fn read_only(self) -> bool {
        self.read_only
    }
}

impl PostgresMigrationLockId {
    /// Creates a migration lock identifier.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the PostgreSQL advisory lock value.
    pub const fn value(self) -> i64 {
        self.0
    }
}

/// Begins a transaction using an explicit isolation and mutability policy.
pub async fn begin_transaction<'connection, 'pool>(
    connection: &'connection mut PostgresPooledConnection<'pool>,
    policy: PostgresTransactionPolicy,
) -> PostgresResult<Transaction<'connection>> {
    connection
        .build_transaction()
        .isolation_level(isolation_level(policy.isolation_level()))
        .read_only(policy.read_only())
        .start()
        .await
        .map_err(|error| PostgresError::from_query_error(&error))
}

/// Begins a migration transaction and obtains its app lock.
///
/// Read committed gives each statement a fresh snapshot after a concurrent
/// migrator releases the advisory lock. Serializable would take its snapshot
/// at the lock statement and could fail a waiting migrator with a stale view.
pub async fn begin_migration_transaction<'connection, 'pool>(
    connection: &'connection mut PostgresPooledConnection<'pool>,
    lock_id: PostgresMigrationLockId,
) -> PostgresResult<Transaction<'connection>> {
    let transaction = begin_transaction(
        connection,
        PostgresTransactionPolicy::new(PostgresIsolationLevel::ReadCommitted, false),
    )
    .await?;
    transaction
        .query_one("SELECT pg_advisory_xact_lock($1)", &[&lock_id.value()])
        .await
        .map_err(|_error| PostgresError::Query {
            reason: PostgresQueryErrorReason::MigrationLockUnavailable,
        })?;
    Ok(transaction)
}

/// Commits a transaction and classifies any PostgreSQL failure without
/// retaining server-provided diagnostic text.
pub async fn commit_transaction(transaction: Transaction<'_>) -> PostgresResult<()> {
    transaction
        .commit()
        .await
        .map_err(|error| PostgresError::from_query_error(&error))
}

/// Explicitly rolls back a transaction and classifies any PostgreSQL failure.
///
/// Dropping a transaction also rolls it back, but this helper is preferable
/// when the caller must know whether the connection accepted the rollback.
pub async fn rollback_transaction(transaction: Transaction<'_>) -> PostgresResult<()> {
    transaction
        .rollback()
        .await
        .map_err(|error| PostgresError::from_query_error(&error))
}

fn isolation_level(value: PostgresIsolationLevel) -> IsolationLevel {
    match value {
        PostgresIsolationLevel::ReadCommitted => IsolationLevel::ReadCommitted,
        PostgresIsolationLevel::RepeatableRead => IsolationLevel::RepeatableRead,
        PostgresIsolationLevel::Serializable => IsolationLevel::Serializable,
    }
}

#[cfg(test)]
#[path = "transaction_tests.rs"]
mod tests;
