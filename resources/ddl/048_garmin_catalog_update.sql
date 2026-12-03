--- New strength exercises of the Garmin catalog

INSERT INTO EXERCISE (category, id, name) VALUES
    (2, 43, 'CROSS_COUNTRY_SKI_MACHINE'),
    (8, 27, 'BARBELL_DEFICIT_DEADLIFT'),
    (18, 29, 'BARBELL_POWER_CLEAN_BLOCK'),
    (29, 21, 'BURPEE_BROAD_JUMP'),
    (45, 6, 'PULL');

INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('abs', 2, 43, 1), ('calves', 2, 43, 1), ('trapezius', 2, 43, 1), ('triceps', 2, 43, 1), ('upper-back', 2, 43, 1), ('quadriceps', 2, 43, 0),
    ('hamstring', 8, 27, 1), ('lower-back', 8, 27, 1), ('adductors', 8, 27, 0), ('forearm', 8, 27, 0), ('gluteal', 8, 27, 0), ('quadriceps', 8, 27, 0), ('trapezius', 8, 27, 0), ('upper-back', 8, 27, 0),
    ('deltoids', 18, 29, 1), ('gluteal', 18, 29, 1), ('hamstring', 18, 29, 1), ('quadriceps', 18, 29, 1), ('trapezius', 18, 29, 1), ('abs', 18, 29, 0), ('calves', 18, 29, 0), ('forearm', 18, 29, 0), ('lower-back', 18, 29, 0),
    ('abs', 29, 21, 1), ('calves', 29, 21, 1), ('chest', 29, 21, 1), ('gluteal', 29, 21, 1), ('quadriceps', 29, 21, 1), ('deltoids', 29, 21, 0), ('hamstring', 29, 21, 0), ('triceps', 29, 21, 0),
    ('deltoids', 45, 6, 1), ('forearm', 45, 6, 1), ('gluteal', 45, 6, 1), ('hamstring', 45, 6, 1), ('quadriceps', 45, 6, 1), ('trapezius', 45, 6, 1), ('calves', 45, 6, 0);
