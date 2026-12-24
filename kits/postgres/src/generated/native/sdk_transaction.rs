// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/postgres_sdk_transaction.proto. Do not edit.

/// Explicit policy used when beginning a PostgreSQL transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostgresTransactionPolicy {
    isolation_level: PostgresIsolationLevel,
    read_only: bool,
}

/// Stable application-owned advisory lock identifier for schema migrations.
///
/// Each application must use a distinct, version-stable value. PostgreSQL
/// holds this lock only for the surrounding transaction, preventing two app
/// instances from racing the same idempotent schema migration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostgresMigrationLockId(i64);

/// PostgreSQL transaction isolation selected by application semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgresIsolationLevel {
    /// PostgreSQL's default isolation, suitable for independent writes.
    ReadCommitted,
    /// A stable transaction snapshot, with serialization still enforced by the app.
    RepeatableRead,
    /// PostgreSQL serialization with explicit retry required on conflicts.
    Serializable,
}

const _: fn(PostgresIsolationLevel, bool) -> PostgresTransactionPolicy =
    PostgresTransactionPolicy::new;

const _: fn(PostgresTransactionPolicy) -> PostgresIsolationLevel =
    PostgresTransactionPolicy::isolation_level;

const _: fn(PostgresTransactionPolicy) -> bool = PostgresTransactionPolicy::read_only;

const _: fn(i64) -> PostgresMigrationLockId = PostgresMigrationLockId::new;

const _: fn(PostgresMigrationLockId) -> i64 = PostgresMigrationLockId::value;
