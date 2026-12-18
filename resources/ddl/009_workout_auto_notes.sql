-- The automatic notes are chosen per workout, on by default, instead of per exercise.

ALTER TABLE WORKOUT ADD COLUMN auto_notes BOOLEAN NOT NULL DEFAULT TRUE;
ALTER TABLE EXERCISE DROP COLUMN auto_notes;
