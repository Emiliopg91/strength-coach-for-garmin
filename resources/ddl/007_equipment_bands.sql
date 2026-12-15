-- Elastic bands and plates held without a bar in the equipment
-- Elastic bands, told apart by their resistance as plates by their weight, and exercises loaded
-- with them alone. SQLite can't change a CHECK constraint, so both tables are rebuilt with their
-- data and the ids of the equipment, without those on the kinds of equipment and of loading: the
-- logic validates them, and new ones need no rebuild.

CREATE TABLE EQUIPMENT_OLD AS SELECT * FROM EQUIPMENT;
CREATE TABLE EXERCISE_EQUIPMENT_OLD AS SELECT * FROM EXERCISE_EQUIPMENT;
-- Dropping the table drops its sequence, which deleted equipment may have left above the last id
CREATE TABLE EQUIPMENT_SEQUENCE_OLD AS SELECT seq FROM sqlite_sequence WHERE name = 'EQUIPMENT';

-- The one referencing the other first, so no cascade deletes the loading of the exercises
DROP TABLE EXERCISE_EQUIPMENT;
DROP TABLE EQUIPMENT;

CREATE TABLE EQUIPMENT (
    id     INTEGER PRIMARY KEY AUTOINCREMENT,
    kind   TEXT NOT NULL, -- Barbell, Dumbbell, Plate, Ballast or Band
    name   TEXT NOT NULL DEFAULT '', -- Empty for plates and bands, told apart by their weight
    -- Hundredths of a kg, as there are plates of 1.25 kg. Of each ingot for ballast, the
    -- resistance for bands
    weight INTEGER NOT NULL CHECK (weight > 0),
    count  INTEGER NOT NULL CHECK (count BETWEEN 1 AND 255), -- Units, not pairs. Ingots for ballast

    -- Mapped to a u16
    CHECK (id <= 65535)
);
INSERT INTO EQUIPMENT (id, kind, name, weight, count)
    SELECT id, kind, name, weight, count FROM EQUIPMENT_OLD;

INSERT OR REPLACE INTO sqlite_sequence (name, seq)
    SELECT 'EQUIPMENT', MAX(seq) FROM (
        SELECT seq FROM EQUIPMENT_SEQUENCE_OLD
        UNION ALL SELECT seq FROM sqlite_sequence WHERE name = 'EQUIPMENT'
    )
    HAVING MAX(seq) IS NOT NULL;
-- `INSERT OR REPLACE` can't replace by name, which isn't unique
DELETE FROM sqlite_sequence WHERE name = 'EQUIPMENT' AND rowid NOT IN (
    SELECT MAX(rowid) FROM sqlite_sequence WHERE name = 'EQUIPMENT'
);

CREATE TABLE EXERCISE_EQUIPMENT (
    exercise_category INTEGER NOT NULL,
    exercise_id       INTEGER NOT NULL,
    bar               INTEGER, -- A dumbbell is held in pairs unless the exercise is unilateral
    ballast           INTEGER, -- Worn, and counted in the exercise weight
    dumbbells         INTEGER CHECK (dumbbells IN (1, 2)), -- NULL to follow the rule above
    bands             BOOLEAN NOT NULL DEFAULT FALSE, -- Loaded with the bands alone, no bar nor ballast
    -- Loaded with plates held as they are, without a bar: no bar nor bands along with them
    plates            BOOLEAN NOT NULL DEFAULT FALSE,

    PRIMARY KEY (exercise_category, exercise_id),
    FOREIGN KEY (exercise_category, exercise_id) REFERENCES EXERCISE(category, id) ON DELETE CASCADE,
    FOREIGN KEY (bar) REFERENCES EQUIPMENT(id) ON DELETE CASCADE,
    FOREIGN KEY (ballast) REFERENCES EQUIPMENT(id) ON DELETE CASCADE
);
CREATE INDEX EXERCISE_EQUIPMENT_BAR ON EXERCISE_EQUIPMENT(bar);
CREATE INDEX EXERCISE_EQUIPMENT_BALLAST ON EXERCISE_EQUIPMENT(ballast);
INSERT INTO EXERCISE_EQUIPMENT (exercise_category, exercise_id, bar, ballast, dumbbells)
    SELECT exercise_category, exercise_id, bar, ballast, dumbbells FROM EXERCISE_EQUIPMENT_OLD;

DROP TABLE EQUIPMENT_OLD;
DROP TABLE EXERCISE_EQUIPMENT_OLD;
DROP TABLE EQUIPMENT_SEQUENCE_OLD;
