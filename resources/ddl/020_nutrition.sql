-- The nutrition of a day has a table of its own, downloaded apart from the health metrics, whose table is now HEALTH.

CREATE TABLE NUTRITION (
    -- Local midnight of the day
    date              INTEGER NOT NULL PRIMARY KEY,
    -- Macronutrients the user entered, in grams, which prevail over the logged ones
    protein           INTEGER,
    carbs             INTEGER,
    fat               INTEGER,
    -- Macronutrients of the food logged in Connect, in grams
    logged_protein    INTEGER,
    logged_carbs      INTEGER,
    logged_fat        INTEGER,
    -- Calories eaten, burned by activity and burned in all according to Connect, in kcal
    calories_consumed INTEGER,
    calories_active   INTEGER,
    calories_total    INTEGER,
    -- Whether the day wasn't over when downloaded, so it's downloaded again; NULL if it never was
    pending           BOOLEAN
);

-- Until now, all the macronutrients were entered by the user
INSERT INTO NUTRITION
    (date, protein, carbs, fat, calories_consumed, calories_active, calories_total, pending)
SELECT date, protein, carbs, fat, calories_consumed, calories_active, calories_total, pending
FROM DAILY_HEALTH;

ALTER TABLE DAILY_HEALTH DROP COLUMN calories_consumed;
ALTER TABLE DAILY_HEALTH DROP COLUMN calories_active;
ALTER TABLE DAILY_HEALTH DROP COLUMN calories_total;
ALTER TABLE DAILY_HEALTH DROP COLUMN protein;
ALTER TABLE DAILY_HEALTH DROP COLUMN carbs;
ALTER TABLE DAILY_HEALTH DROP COLUMN fat;

ALTER TABLE DAILY_HEALTH RENAME TO HEALTH;

-- The weight goal and the daily activity of the user are gone
DELETE FROM USER WHERE name IN ('WeightGoal', 'DailyActivity');
