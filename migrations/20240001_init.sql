
-- =========================================================
-- URL SHORTENER DATABASE SCHEMA
-- PostgreSQL
-- =========================================================

-- UUID generation
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";


-- =========================================================
-- 1. USERS
-- =========================================================

CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    username VARCHAR(50) NOT NULL,
    email VARCHAR(255) NOT NULL,
    normalized_email VARCHAR(255) NOT NULL UNIQUE,

    password_hash TEXT NOT NULL,

    is_email_verified BOOLEAN NOT NULL DEFAULT FALSE,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_users_normalized_email
ON users(normalized_email);


-- =========================================================
-- 2. REFRESH TOKENS
-- =========================================================

CREATE TABLE IF NOT EXISTS refresh_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    user_id UUID NOT NULL
        REFERENCES users(id)
        ON DELETE CASCADE,

    token_hash TEXT NOT NULL,

    expires_at_utc TIMESTAMPTZ NOT NULL,
    revoked_at_utc TIMESTAMPTZ,

    revoked_by_ip VARCHAR(45),

    created_by_ip VARCHAR(45) NOT NULL DEFAULT '',

    replaced_by_token_hash TEXT,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_refresh_tokens_user_id
ON refresh_tokens(user_id);


-- =========================================================
-- 3. SHORT LINKS
-- =========================================================

CREATE TABLE IF NOT EXISTS short_links (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    code VARCHAR(20) NOT NULL UNIQUE,

    user_id UUID NOT NULL
        REFERENCES users(id)
        ON DELETE CASCADE,

    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    is_ab_test BOOLEAN NOT NULL DEFAULT FALSE,

    expires_at TIMESTAMPTZ,

    -- NULL or 0 means unlimited
    max_clicks INT,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_short_links_max_clicks
        CHECK (max_clicks IS NULL OR max_clicks >= 0)
);

CREATE INDEX IF NOT EXISTS idx_short_links_code
ON short_links(code);

CREATE INDEX IF NOT EXISTS idx_short_links_user_id
ON short_links(user_id);


-- =========================================================
-- 4. LINK VARIANTS
-- Supports both normal links and A/B testing.
-- Normal links should have one default variant (100%).
-- A/B tests should have at least two variants.
-- =========================================================

CREATE TABLE IF NOT EXISTS link_variants (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    short_link_id UUID NOT NULL
        REFERENCES short_links(id)
        ON DELETE CASCADE,

    label VARCHAR(100) NOT NULL,

    destination_url TEXT NOT NULL,

    traffic_percentage INT NOT NULL DEFAULT 100,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_link_variant_traffic_percentage
        CHECK (traffic_percentage BETWEEN 0 AND 100)
);

CREATE INDEX IF NOT EXISTS idx_link_variants_short_link_id
ON link_variants(short_link_id);


-- =========================================================
-- 5. CLICK EVENTS
-- Stores individual redirect click events.
-- =========================================================

CREATE TABLE IF NOT EXISTS click_events (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    short_link_id UUID NOT NULL
        REFERENCES short_links(id)
        ON DELETE CASCADE,

    variant_id UUID
        REFERENCES link_variants(id)
        ON DELETE SET NULL,

    clicked_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    ip_address VARCHAR(45) NOT NULL DEFAULT '',

    user_agent TEXT NOT NULL DEFAULT '',

    referer TEXT NOT NULL DEFAULT ''
);

-- Basic lookup indexes
CREATE INDEX IF NOT EXISTS idx_click_events_short_link_id
ON click_events(short_link_id);

CREATE INDEX IF NOT EXISTS idx_click_events_clicked_at
ON click_events(clicked_at);

-- Analytics indexes
CREATE INDEX IF NOT EXISTS idx_click_events_link_clicked
ON click_events(short_link_id, clicked_at DESC);

CREATE INDEX IF NOT EXISTS idx_click_events_variant_clicked
ON click_events(variant_id, clicked_at DESC);


-- =========================================================
-- END OF SCHEMA
-- =========================================================
