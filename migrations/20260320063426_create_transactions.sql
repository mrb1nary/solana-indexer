-- Add migration script here
CREATE TABLE IF NOT EXISTS transactions(
    signature TEXT PRIMARY KEY NOT NULL,
    slot INTEGER NOT NULL,
    timestamp INTEGER NOT NULL,
    indexed_at INTEGER NOT NULL DEFAULT (unixepoch()),
    status INTEGER NOT NULL
)