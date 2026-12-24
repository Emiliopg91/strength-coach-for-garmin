-- Renames the body metrics to body composition and adds the body measurements the user takes with a tape

ALTER TABLE BODY_METRIC RENAME TO BODY_COMPOSITION;
ALTER TABLE DEVICE RENAME COLUMN last_body_metric_sync TO last_body_composition_sync;

CREATE TABLE BODY_MEASUREMENT (
    date  INTEGER NOT NULL PRIMARY KEY, -- Local midnight of the day, UTC timestamp in seconds
    -- In millimeters, NULL those not measured that day
    neck  INTEGER,
    chest INTEGER,
    waist INTEGER,
    hips  INTEGER,
    arm   INTEGER,
    thigh INTEGER
);
