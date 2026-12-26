-- The health of a day has the macronutrients eaten, in grams, that the user enters.

ALTER TABLE DAILY_HEALTH ADD COLUMN protein INTEGER;
ALTER TABLE DAILY_HEALTH ADD COLUMN carbs INTEGER;
ALTER TABLE DAILY_HEALTH ADD COLUMN fat INTEGER;
