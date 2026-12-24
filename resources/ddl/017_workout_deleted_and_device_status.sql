-- Deleted workouts and plans are flagged until their copies are gone, and each workout copy tells whether to upload or delete it.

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
