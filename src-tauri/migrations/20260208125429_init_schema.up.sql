-- Add up migration
-- =========================
-- LLM PROVIDERS
-- =========================
CREATE TABLE llm_providers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    provider_name TEXT NOT NULL UNIQUE
);

-- =========================
-- LLM MODELS
-- =========================
CREATE TABLE llm_models (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    model_name TEXT NOT NULL,
    provider_id INTEGER NOT NULL,
    is_default BOOLEAN NOT NULL DEFAULT 0,

    FOREIGN KEY (provider_id)
        REFERENCES llm_providers(id)
        ON DELETE CASCADE,

    UNIQUE (model_name, provider_id)
);

-- =========================
-- CONVERSATIONS
-- =========================
CREATE TABLE conversations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    llm_model_id INTEGER NOT NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,

    FOREIGN KEY (llm_model_id)
        REFERENCES llm_models(id)
        ON DELETE RESTRICT
);

-- =========================
-- MESSAGES
-- =========================
CREATE TABLE messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    conversation_id INTEGER NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,

    FOREIGN KEY (conversation_id)
        REFERENCES conversations(id)
        ON DELETE CASCADE
);

-- =========================
-- SEED DATA
-- =========================

-- Providers
INSERT INTO llm_providers (provider_name) VALUES
('openai');

-- Models
INSERT INTO llm_models (model_name, provider_id, is_default)
SELECT
    m.model_name,
    p.id,
    m.is_default
FROM llm_providers p
JOIN (
    SELECT 'gpt-4o'        AS model_name, 1 AS is_default UNION ALL
    SELECT 'gpt-4o-mini',  0 UNION ALL
    SELECT 'gpt-4-turbo',  0 UNION ALL
    SELECT 'gpt-3.5-turbo',0
) m
WHERE p.provider_name = 'openai';
