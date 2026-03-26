-- Add migration script here
CREATE TABLE IF NOT EXISTS cursor(
    id INTEGER PRIMARY KEY CHECK (id = 1),
    last_signature TEXT
)