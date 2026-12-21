-- Weekly weight goal of the user in place of the target weight

-- A target weight becomes the goal its calories aimed at: losing about half a kilo a week below the
-- latest weight (in tenths of a kg), gaining a quarter above it and maintaining within half a kilo.
-- Without a weight to compare with, the goal is the default one, maintaining.
UPDATE USER SET
    name = 'WeightGoal',
    value = (
        SELECT CASE
            WHEN CAST(USER.value AS REAL) * 10 < weight - 5 THEN 'LoseHalf'
            WHEN CAST(USER.value AS REAL) * 10 > weight + 5 THEN 'GainQuarter'
            ELSE 'Maintain'
        END
        FROM BODY_METRIC WHERE weight > 0 ORDER BY date DESC LIMIT 1
    )
WHERE name = 'TargetWeight' AND value <> ''
    AND EXISTS (SELECT 1 FROM BODY_METRIC WHERE weight > 0);
DELETE FROM USER WHERE name = 'TargetWeight';
