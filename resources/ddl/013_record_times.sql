-- Time of each record of the activities and start of each of their sets and laps, to match them

-- Seconds since the start of the activity of each record, as big-endian u32, aligned with the
-- other series of the record
ALTER TABLE ACTIVITY_DATA ADD COLUMN record_times BLOB;

-- Seconds since the start of the activity the set started at
ALTER TABLE ACTIVITY_STEP ADD COLUMN start_offset INTEGER;

-- Seconds since the start of the activity the lap started at, and those the timer ran before it
ALTER TABLE ACTIVITY_LAP ADD COLUMN start_offset INTEGER;
ALTER TABLE ACTIVITY_LAP ADD COLUMN timer_offset INTEGER;
