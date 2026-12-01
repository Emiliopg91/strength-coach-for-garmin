-- Activities kept and viewable, but left out of the strength stats (records, exercise history,
-- muscle sets, workout volume, progressions, 1RM)

ALTER TABLE ACTIVITY ADD COLUMN hide_stats BOOLEAN NOT NULL DEFAULT FALSE;
