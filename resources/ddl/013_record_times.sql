-- Time of each record of the activities and start of each of their sets and laps, and daily health metrics from Connect

-- Seconds since the start of the activity of each record, as big-endian u32, aligned with the
-- other series of the record
ALTER TABLE ACTIVITY_DATA ADD COLUMN record_times BLOB;

-- Seconds since the start of the activity the set started at
ALTER TABLE ACTIVITY_STEP ADD COLUMN start_offset INTEGER;

-- Seconds since the start of the activity the lap started at, and those the timer ran before it
ALTER TABLE ACTIVITY_LAP ADD COLUMN start_offset INTEGER;
ALTER TABLE ACTIVITY_LAP ADD COLUMN timer_offset INTEGER;

-- Health metrics of each day from Garmin Connect; each is NULL when Connect has no value for it.
-- The sleep and HRV are those of the night ending that morning
CREATE TABLE DAILY_HEALTH (
    -- Local midnight of the day
    date                 INTEGER NOT NULL PRIMARY KEY,
    -- Average HRV of the night and the range of the balanced baseline, in ms
    hrv                  INTEGER,
    hrv_baseline_low     INTEGER,
    hrv_baseline_high    INTEGER,
    sleep_score          INTEGER,
    -- Average stress level during the sleep, 0-100
    sleep_stress         INTEGER,
    -- Time in each stage of the sleep and awake during it, in seconds; their sum is the time asleep
    deep_sleep_seconds   INTEGER,
    light_sleep_seconds  INTEGER,
    rem_sleep_seconds    INTEGER,
    awake_seconds        INTEGER,
    -- Falling asleep and waking up, Unix seconds
    sleep_start          INTEGER,
    sleep_end            INTEGER,
    steps                INTEGER,
    -- Average stress level of the day, 0-100
    stress               INTEGER,
    resting_hr           INTEGER,
    body_battery_charged INTEGER,
    body_battery_drained INTEGER,
    body_battery_at_wake INTEGER,
    moderate_minutes     INTEGER,
    vigorous_minutes     INTEGER,
    -- Calories eaten, as logged in Connect, burned by activity and burned in all, in kcal
    calories_consumed    INTEGER,
    calories_active      INTEGER,
    calories_total       INTEGER,
    -- Whether the day wasn't over when downloaded, so its totals are partial and it's downloaded again
    pending              BOOLEAN NOT NULL DEFAULT false
);
