-- Moves the settings to the data of the user and drops their table, without the start on boot, which is gone

-- Without the version of the app, which nothing read
INSERT OR IGNORE INTO USER (name, value)
    SELECT name, value FROM SETTINGS
    WHERE name IN ('DistanceUnit', 'Language', 'SyncOnStart', 'WeightUnit');
DROP TABLE SETTINGS;
