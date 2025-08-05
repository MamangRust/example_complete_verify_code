-- Add up migration script here
CREATE TABLE IF NOT EXISTS reset_tokens (
    reset_token_id SERIAL PRIMARY KEY,
    user_id INTEGER NOT NULL UNIQUE,
    token TEXT NOT NULL UNIQUE,
    expired_date TIMESTAMP NOT NULL,
    CONSTRAINT fk_reset_tokens_user_id FOREIGN KEY (user_id) REFERENCES users (user_id) ON DELETE CASCADE
);

-- Indeks
CREATE INDEX IF NOT EXISTS idx_reset_tokens_user_id ON reset_tokens (user_id);

CREATE INDEX IF NOT EXISTS idx_reset_tokens_token ON reset_tokens (token);