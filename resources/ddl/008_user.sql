-- Data of the user of the profile, out of the settings and stored like them, and the names of the
-- settings in PascalCase.

CREATE TABLE USER (
    name  TEXT NOT NULL PRIMARY KEY,
    value TEXT NOT NULL
);

INSERT INTO USER (name, value)
    SELECT
        CASE name WHEN 'gender' THEN 'Gender' WHEN 'birth_date' THEN 'BirthDate' ELSE 'Height' END,
        value
    FROM SETTINGS WHERE name IN ('gender', 'birth_date', 'height');
DELETE FROM SETTINGS WHERE name IN ('gender', 'birth_date', 'height');

UPDATE SETTINGS SET name = CASE name
    WHEN 'distance_unit' THEN 'DistanceUnit'
    WHEN 'language' THEN 'Language'
    WHEN 'start_boot' THEN 'StartOnBoot'
    WHEN 'sync_on_start' THEN 'SyncOnStart'
    WHEN 'weight_unit' THEN 'WeightUnit'
    WHEN 'version' THEN 'Version'
    ELSE name
END;
