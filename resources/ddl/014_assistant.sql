-- AI providers of the assistant with the model and effort chosen for each, out of the settings

CREATE TABLE ASSISTANT (
    provider TEXT NOT NULL PRIMARY KEY,
    -- NULL for the default model of the provider
    model    TEXT,
    effort   TEXT NOT NULL DEFAULT 'Low',
    -- Whether the assistant uses it: one at most, none while the assistant is off
    active   BOOLEAN NOT NULL DEFAULT false
);
CREATE UNIQUE INDEX IDX_ASSISTANT_ACTIVE ON ASSISTANT (active) WHERE active;

-- Claude Code was the only provider so far
INSERT INTO ASSISTANT (provider, model, effort, active)
SELECT
    'ClaudeCode',
    (SELECT NULLIF(value, '') FROM SETTINGS WHERE name = 'AiModel'),
    COALESCE((SELECT value FROM SETTINGS WHERE name = 'AiEffort'), 'Low'),
    EXISTS (SELECT 1 FROM SETTINGS WHERE name = 'AiProvider' AND value = 'ClaudeCode')
WHERE EXISTS (SELECT 1 FROM SETTINGS WHERE name IN ('AiProvider', 'AiModel', 'AiEffort'));
DELETE FROM SETTINGS WHERE name IN ('AiProvider', 'AiModel', 'AiEffort');
