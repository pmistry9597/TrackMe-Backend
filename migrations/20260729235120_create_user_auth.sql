CREATE TABLE user_auth (
    id            UUID PRIMARY KEY,
    username      TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Case-insensitive uniqueness without needing the citext extension
CREATE UNIQUE INDEX users_username_lower_idx ON user_auth (lower(username));