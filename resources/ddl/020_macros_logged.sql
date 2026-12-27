-- The health of a day tells whether its macronutrients come from the food logged in Connect, so they can't be edited.

ALTER TABLE DAILY_HEALTH ADD COLUMN macros_logged BOOLEAN NOT NULL DEFAULT FALSE;
