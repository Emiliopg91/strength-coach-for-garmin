-- Deleted workouts and plans are flagged until their copies are gone, each workout copy tells whether to upload or delete it, the equipment belongs to training zones, and the health of a day has its latest Body Battery.

ALTER TABLE WORKOUT ADD COLUMN deleted BOOLEAN NOT NULL DEFAULT FALSE;

-- The name of a deleted workout can be used again
DROP INDEX WORKOUT_NAME;
CREATE UNIQUE INDEX WORKOUT_NAME ON WORKOUT(name) WHERE NOT deleted;

-- 0: nothing to do, 1: pending of upload, 2: pending of deletion
ALTER TABLE WORKOUT_DEVICE ADD COLUMN status INTEGER NOT NULL DEFAULT 1 CHECK (status IN (0, 1, 2));
-- What was pending of a disabled workout was its removal, but on Connect, where they are kept
UPDATE WORKOUT_DEVICE SET status = CASE
    WHEN NOT pending THEN 0
    WHEN device <> 'connect' AND workout IN (SELECT id FROM WORKOUT WHERE NOT enabled) THEN 2
    ELSE 1
END;
ALTER TABLE WORKOUT_DEVICE DROP COLUMN pending;

ALTER TABLE WORKOUT_PLANNING ADD COLUMN deleted BOOLEAN NOT NULL DEFAULT FALSE;
-- Of the schedules still to be removed from Connect only their id was kept, all their removal needs: any
-- workout and a day never planned do for the rest
INSERT INTO WORKOUT_PLANNING (date, workout, connect_id, deleted)
SELECT ROW_NUMBER() OVER (ORDER BY connect_id), (SELECT MIN(id) FROM WORKOUT), connect_id, TRUE
FROM WORKOUT_PLANNING_DELETED
WHERE EXISTS (SELECT 1 FROM WORKOUT);
DROP TABLE WORKOUT_PLANNING_DELETED;

-- Places to train at, such as home or the gym, each with its own equipment
CREATE TABLE EQUIPMENT_ZONE (
    id   INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,

    -- Mapped to a u16
    CHECK (id <= 65535)
);
-- What there was goes to a single zone
INSERT INTO EQUIPMENT_ZONE (name) SELECT 'Home' WHERE EXISTS (SELECT 1 FROM EQUIPMENT);

-- Never NULL, which can't be told when adding a column that references another table
ALTER TABLE EQUIPMENT ADD COLUMN zone INTEGER REFERENCES EQUIPMENT_ZONE(id) ON DELETE CASCADE;
UPDATE EQUIPMENT SET zone = (SELECT id FROM EQUIPMENT_ZONE);
CREATE INDEX EQUIPMENT_BY_ZONE ON EQUIPMENT(zone);

-- An exercise is loaded in its own way in each zone
CREATE TABLE EXERCISE_EQUIPMENT_OLD AS SELECT * FROM EXERCISE_EQUIPMENT;
DROP TABLE EXERCISE_EQUIPMENT;
CREATE TABLE EXERCISE_EQUIPMENT (
    exercise_category INTEGER NOT NULL,
    exercise_id       INTEGER NOT NULL,
    zone              INTEGER NOT NULL,
    bar               INTEGER, -- A dumbbell is held in pairs unless the exercise is unilateral
    ballast           INTEGER, -- Worn, and counted in the exercise weight
    dumbbells         INTEGER CHECK (dumbbells IN (1, 2)), -- NULL to follow the rule above
    bands             BOOLEAN NOT NULL DEFAULT FALSE, -- Loaded with the bands alone, no bar nor ballast
    -- Loaded with plates held as they are, without a bar: no bar nor bands along with them
    plates            BOOLEAN NOT NULL DEFAULT FALSE,

    PRIMARY KEY (exercise_category, exercise_id, zone),
    FOREIGN KEY (exercise_category, exercise_id) REFERENCES EXERCISE(category, id) ON DELETE CASCADE,
    FOREIGN KEY (zone) REFERENCES EQUIPMENT_ZONE(id) ON DELETE CASCADE,
    FOREIGN KEY (bar) REFERENCES EQUIPMENT(id) ON DELETE CASCADE,
    FOREIGN KEY (ballast) REFERENCES EQUIPMENT(id) ON DELETE CASCADE
);
CREATE INDEX EXERCISE_EQUIPMENT_ZONE ON EXERCISE_EQUIPMENT(zone);
CREATE INDEX EXERCISE_EQUIPMENT_BAR ON EXERCISE_EQUIPMENT(bar);
CREATE INDEX EXERCISE_EQUIPMENT_BALLAST ON EXERCISE_EQUIPMENT(ballast);
INSERT INTO EXERCISE_EQUIPMENT (exercise_category, exercise_id, zone, bar, ballast, dumbbells, bands, plates)
SELECT o.exercise_category, o.exercise_id, z.id, o.bar, o.ballast, o.dumbbells, o.bands, o.plates
FROM EXERCISE_EQUIPMENT_OLD o, EQUIPMENT_ZONE z;
DROP TABLE EXERCISE_EQUIPMENT_OLD;

-- The notes are generated for the zone of the workout, and aren't without one
ALTER TABLE WORKOUT ADD COLUMN zone INTEGER REFERENCES EQUIPMENT_ZONE(id) ON DELETE SET NULL;
UPDATE WORKOUT SET zone = (SELECT id FROM EQUIPMENT_ZONE) WHERE auto_notes;
ALTER TABLE WORKOUT DROP COLUMN auto_notes;
CREATE INDEX WORKOUT_ZONE ON WORKOUT(zone);

-- The latest Body Battery of each day. A pending day is downloaded again with all those after it, which
-- fills it in the days already stored. Those without the one at wake are too old for Connect to tell
ALTER TABLE DAILY_HEALTH ADD COLUMN body_battery_latest INTEGER;
UPDATE DAILY_HEALTH SET pending = TRUE
WHERE date = (SELECT MIN(date) FROM DAILY_HEALTH WHERE body_battery_at_wake IS NOT NULL);
