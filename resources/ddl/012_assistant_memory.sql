-- Facts about the user the assistant remembers between conversations

CREATE TABLE ASSISTANT_MEMORY (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    text    TEXT NOT NULL CHECK (length(text) BETWEEN 1 AND 500),
    created INTEGER NOT NULL -- UTC timestamp in seconds
);
