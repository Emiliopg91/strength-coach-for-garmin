-- Gym equipment of the profile, and the one each exercise is loaded with.

CREATE TABLE EQUIPMENT (
    id     INTEGER PRIMARY KEY AUTOINCREMENT,
    kind   TEXT NOT NULL CHECK (kind IN ('Barbell', 'Dumbbell', 'Plate', 'Ballast')),
    name   TEXT NOT NULL DEFAULT '', -- Empty for plates, told apart by their weight
    -- Hundredths of a kg, as there are plates of 1.25 kg. Of each ingot for ballast
    weight INTEGER NOT NULL CHECK (weight > 0),
    count  INTEGER NOT NULL CHECK (count BETWEEN 1 AND 255), -- Units, not pairs. Ingots for ballast

    -- Mapped to a u16
    CHECK (id <= 65535)
);

CREATE TABLE EXERCISE_EQUIPMENT (
    exercise_category INTEGER NOT NULL,
    exercise_id       INTEGER NOT NULL,
    bar               INTEGER, -- A dumbbell is held in pairs unless the exercise is unilateral
    ballast           INTEGER, -- Worn, and counted in the exercise weight

    PRIMARY KEY (exercise_category, exercise_id),
    FOREIGN KEY (exercise_category, exercise_id) REFERENCES EXERCISE(category, id) ON DELETE CASCADE,
    FOREIGN KEY (bar) REFERENCES EQUIPMENT(id) ON DELETE CASCADE,
    FOREIGN KEY (ballast) REFERENCES EQUIPMENT(id) ON DELETE CASCADE,

    CHECK (bar IS NOT NULL OR ballast IS NOT NULL)
);
CREATE INDEX EXERCISE_EQUIPMENT_BAR ON EXERCISE_EQUIPMENT(bar);
CREATE INDEX EXERCISE_EQUIPMENT_BALLAST ON EXERCISE_EQUIPMENT(ballast);

-- Whether the plate notes of the exercise are generated
ALTER TABLE EXERCISE ADD COLUMN auto_notes BOOLEAN NOT NULL DEFAULT FALSE;
