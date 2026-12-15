-- Exercises loaded with plates held as they are, without a bar: no bar nor bands along with them
ALTER TABLE EXERCISE_EQUIPMENT ADD COLUMN plates BOOLEAN NOT NULL DEFAULT FALSE;
