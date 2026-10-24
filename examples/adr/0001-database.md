# 1. Use PostgreSQL for service data

## Status

Accepted

## Context

Service data need joins, constraints, and safe writes.

## Decision

Use PostgreSQL when adding tables, migrations, SQL queries, or service data stores. Use transactions for writes that must succeed together.

## Consequences

Keep schema changes in versioned migrations.
