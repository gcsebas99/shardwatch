//! Investigation cases, persisted in SQLite with sqlx.
//!
//! TODO: connect, create the `cases` table if it doesn't exist, and implement the queries
//! the case endpoints need (insert, get by id, list with optional status filter, update).
//!
//! Use the *runtime-checked* query functions (`sqlx::query`, `sqlx::query_as`), not the
//! compile-time macros (`query!`), which would need a live database while compiling.
