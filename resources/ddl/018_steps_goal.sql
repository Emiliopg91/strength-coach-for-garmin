-- The health of a day has its steps goal, downloaded again for the whole history, and the activities their Body Battery.

ALTER TABLE DAILY_HEALTH ADD COLUMN steps_goal INTEGER;
-- A pending day is downloaded again with all those after it, which fills the goal in the days already stored
UPDATE DAILY_HEALTH SET pending = TRUE WHERE date = (SELECT MIN(date) FROM DAILY_HEALTH);

ALTER TABLE ACTIVITY ADD COLUMN body_battery_start INTEGER;
ALTER TABLE ACTIVITY ADD COLUMN body_battery_end INTEGER;
