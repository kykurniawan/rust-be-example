-- Create refresh_tokens table
CREATE TABLE refresh_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    token VARCHAR(255) NOT NULL UNIQUE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_used_at TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    device_info TEXT
);

-- Create index for token lookups (most critical for performance)
CREATE UNIQUE INDEX idx_refresh_tokens_token ON refresh_tokens (token);

-- Create index for user-based queries (find all tokens for a user)
CREATE INDEX idx_refresh_tokens_user_id ON refresh_tokens (user_id);

-- Create index for expiration cleanup queries
CREATE INDEX idx_refresh_tokens_expires_at ON refresh_tokens (expires_at);

-- Create index for active tokens (not revoked)
CREATE INDEX idx_refresh_tokens_active ON refresh_tokens (user_id, revoked_at) WHERE revoked_at IS NULL;

-- Create index for cleanup of old revoked tokens
CREATE INDEX idx_refresh_tokens_revoked_at ON refresh_tokens (revoked_at) WHERE revoked_at IS NOT NULL;

-- Add comment to table
COMMENT ON TABLE refresh_tokens IS 'Stores refresh tokens for user authentication';
COMMENT ON COLUMN refresh_tokens.token IS 'Random base64-encoded token string';
COMMENT ON COLUMN refresh_tokens.device_info IS 'Optional device information extracted from request headers';