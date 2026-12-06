--- Muscles of every exercise reviewed again, muscle by muscle instead of by group

-- Each exercise was assigned its anatomical muscles, from the electromyography and hypertrophy literature,
-- and those were mapped to the region of the body model where they are drawn. The comment of each exercise
-- has its muscles, primary / secondary, with these abbreviations:
--
--   abs: rectus abdominis (ra)
--   adductors: adductors (add)
--   biceps: biceps brachii (bb), brachialis (br)
--   calves: gastrocnemius (gas), soleus (sol)
--   chest: sternal pectoralis major (pms), clavicular pectoralis major (pmc), pectoralis minor (pmi)
--   deltoids: anterior deltoid (ad), lateral deltoid (md), posterior deltoid (pd)
--   forearm: brachioradialis (brd), wrist and finger flexors (wf), wrist extensors (we)
--   gluteal: gluteus maximus (gmax), gluteus medius and minimus, hip rotators (gmed)
--   hamstring: hamstrings (ham)
--   lower-back: erector spinae (es), quadratus lumborum (ql)
--   neck: levator scapulae (lev)
--   obliques: external and internal obliques (eo), serratus anterior (sa)
--   quadriceps: vasti (vas), rectus femoris (rf)
--   tibialis: tibialis anterior (ta)
--   trapezius: upper trapezius (ut), middle trapezius (mt), lower trapezius (lt), rhomboids (rh)
--   triceps: triceps brachii (tb)
--   upper-back: latissimus dorsi (ld), teres major (tm), teres minor (tmi), infraspinatus (inf), subscapularis (sub)
--
-- So the upper back is the latissimus, the teres and the rotator cuff, while the rhomboids belong to the trapezius,
-- which covers them, and the serratus to the obliques, which include its digitations. The iliopsoas and the
-- supraspinatus have no region.
--
-- Primary muscles move the load. Secondary ones assist with a relevant activation (around 40% of the maximum or
-- more where it was measured), or hold the posture when that is what limits the exercise. Exercises with no
-- published measurements follow the closest measured one with the same joint actions.
--
-- Main sources (PubMed id):
--   pull-ups 21068680, 28011412; pulldowns 20543740; rows 26422610; band pull-aparts 35391860
--   external rotations 15296366, 26740950; trapezius and serratus 12774999; shrugs 26409441
--   shoulder 33312291; upright row 22362088; bench press 28170449; dips 36293792; curls 36976950
--   deadlifts 32107499, 28151780; back extensions 33948095, 34027916; kettlebells 28394829
--   squats 31230110; hip thrust 37877099; glutes 32132843, 33344003; unilateral legs 29870422; sled 25226330
--   trunk 18560185, 20436242, 27302152, 16649890, 9118976; carries and tire 19528856; running 20691972

DELETE FROM MUSCLE_EXERCISE;

-- BENCH_PRESS
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('chest', 0, 0, 1), ('deltoids', 0, 0, 0), ('triceps', 0, 0, 0), -- ALTERNATING_DUMBBELL_CHEST_PRESS_ON_SWISS_BALL: pms pmc / ad tb
    ('chest', 0, 1, 1), ('deltoids', 0, 1, 0), ('triceps', 0, 1, 0), -- BARBELL_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 2, 1), ('triceps', 0, 2, 1), ('deltoids', 0, 2, 0), -- BARBELL_BOARD_BENCH_PRESS: pms tb / pmc ad
    ('chest', 0, 3, 1), ('deltoids', 0, 3, 0), ('triceps', 0, 3, 0), -- BARBELL_FLOOR_PRESS: pms pmc / ad tb
    ('chest', 0, 4, 1), ('triceps', 0, 4, 1), ('deltoids', 0, 4, 0), -- CLOSE_GRIP_BARBELL_BENCH_PRESS: pms tb / pmc ad
    ('chest', 0, 5, 1), ('deltoids', 0, 5, 0), ('triceps', 0, 5, 0), -- DECLINE_DUMBBELL_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 6, 1), ('deltoids', 0, 6, 0), ('triceps', 0, 6, 0), -- DUMBBELL_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 7, 1), ('deltoids', 0, 7, 0), ('triceps', 0, 7, 0), -- DUMBBELL_FLOOR_PRESS: pms pmc / ad tb
    ('chest', 0, 8, 1), ('deltoids', 0, 8, 0), ('triceps', 0, 8, 0), -- INCLINE_BARBELL_BENCH_PRESS: pmc pms / ad tb
    ('chest', 0, 9, 1), ('deltoids', 0, 9, 0), ('triceps', 0, 9, 0), -- INCLINE_DUMBBELL_BENCH_PRESS: pmc pms / ad tb
    ('chest', 0, 10, 1), ('deltoids', 0, 10, 0), ('triceps', 0, 10, 0), -- INCLINE_SMITH_MACHINE_BENCH_PRESS: pmc pms / ad tb
    ('chest', 0, 11, 1), ('deltoids', 0, 11, 0), ('triceps', 0, 11, 0), -- ISOMETRIC_BARBELL_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 12, 1), ('deltoids', 0, 12, 0), ('triceps', 0, 12, 0), -- KETTLEBELL_CHEST_PRESS: pms pmc / ad tb
    ('chest', 0, 13, 1), ('deltoids', 0, 13, 0), ('triceps', 0, 13, 0), -- NEUTRAL_GRIP_DUMBBELL_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 14, 1), ('deltoids', 0, 14, 0), ('triceps', 0, 14, 0), -- NEUTRAL_GRIP_DUMBBELL_INCLINE_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 15, 1), ('deltoids', 0, 15, 0), ('obliques', 0, 15, 0), ('triceps', 0, 15, 0), -- ONE_ARM_FLOOR_PRESS: pms pmc / ad tb eo
    ('chest', 0, 16, 1), ('deltoids', 0, 16, 0), ('obliques', 0, 16, 0), ('triceps', 0, 16, 0), -- WEIGHTED_ONE_ARM_FLOOR_PRESS: pms pmc / ad tb eo
    ('chest', 0, 17, 1), ('triceps', 0, 17, 1), ('deltoids', 0, 17, 0), -- PARTIAL_LOCKOUT: pms tb / pmc ad
    ('chest', 0, 18, 1), ('deltoids', 0, 18, 0), ('triceps', 0, 18, 0), -- REVERSE_GRIP_BARBELL_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 19, 1), ('deltoids', 0, 19, 0), ('triceps', 0, 19, 0), -- REVERSE_GRIP_INCLINE_BENCH_PRESS: pmc pms / ad tb
    ('chest', 0, 20, 1), ('deltoids', 0, 20, 0), ('obliques', 0, 20, 0), ('triceps', 0, 20, 0), -- SINGLE_ARM_CABLE_CHEST_PRESS: pms pmc / ad tb eo
    ('chest', 0, 21, 1), ('deltoids', 0, 21, 0), ('obliques', 0, 21, 0), ('triceps', 0, 21, 0), -- SINGLE_ARM_DUMBBELL_BENCH_PRESS: pms pmc / ad tb eo
    ('chest', 0, 22, 1), ('deltoids', 0, 22, 0), ('triceps', 0, 22, 0), -- SMITH_MACHINE_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 23, 1), ('deltoids', 0, 23, 0), ('triceps', 0, 23, 0), -- SWISS_BALL_DUMBBELL_CHEST_PRESS: pms pmc / ad tb
    ('chest', 0, 24, 1), ('deltoids', 0, 24, 0), ('triceps', 0, 24, 0), -- TRIPLE_STOP_BARBELL_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 25, 1), ('deltoids', 0, 25, 0), ('triceps', 0, 25, 0), -- WIDE_GRIP_BARBELL_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 26, 1), ('deltoids', 0, 26, 0), ('triceps', 0, 26, 0), -- ALTERNATING_DUMBBELL_CHEST_PRESS: pms pmc / ad tb
    ('chest', 0, 27, 1), ('deltoids', 0, 27, 0), ('triceps', 0, 27, 0), -- DECLINE_BARBELL_BENCH_PRESS: pms pmc / ad tb
    ('chest', 0, 65535, 1), ('deltoids', 0, 65535, 0), ('triceps', 0, 65535, 0); -- generic: pms pmc / ad tb

-- CALF_RAISE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('calves', 1, 0, 1), -- _3_WAY_CALF_RAISE: gas sol
    ('calves', 1, 1, 1), -- _3_WAY_WEIGHTED_CALF_RAISE: gas sol
    ('calves', 1, 2, 1), -- _3_WAY_SINGLE_LEG_CALF_RAISE: gas sol
    ('calves', 1, 3, 1), -- _3_WAY_WEIGHTED_SINGLE_LEG_CALF_RAISE: gas sol
    ('calves', 1, 4, 1), -- DONKEY_CALF_RAISE: gas sol
    ('calves', 1, 5, 1), -- WEIGHTED_DONKEY_CALF_RAISE: gas sol
    ('calves', 1, 6, 1), -- SEATED_CALF_RAISE: sol / gas
    ('calves', 1, 7, 1), -- WEIGHTED_SEATED_CALF_RAISE: sol / gas
    ('calves', 1, 8, 1), -- SEATED_DUMBBELL_TOE_RAISE: sol / gas
    ('calves', 1, 9, 1), -- SINGLE_LEG_BENT_KNEE_CALF_RAISE: sol / gas
    ('calves', 1, 10, 1), -- WEIGHTED_SINGLE_LEG_BENT_KNEE_CALF_RAISE: sol / gas
    ('chest', 1, 11, 1), ('deltoids', 1, 11, 0), ('triceps', 1, 11, 0), -- SINGLE_LEG_DECLINE_PUSH_UP: pmc pms / ad tb
    ('calves', 1, 12, 1), -- SINGLE_LEG_DONKEY_CALF_RAISE: gas sol
    ('calves', 1, 13, 1), -- WEIGHTED_SINGLE_LEG_DONKEY_CALF_RAISE: gas sol
    ('gluteal', 1, 14, 1), ('hamstring', 1, 14, 0), -- SINGLE_LEG_HIP_RAISE_WITH_KNEE_HOLD: gmax / ham
    ('calves', 1, 15, 1), -- SINGLE_LEG_STANDING_CALF_RAISE: gas sol
    ('calves', 1, 16, 1), -- SINGLE_LEG_STANDING_DUMBBELL_CALF_RAISE: gas sol
    ('calves', 1, 17, 1), -- STANDING_BARBELL_CALF_RAISE: gas sol
    ('calves', 1, 18, 1), -- STANDING_CALF_RAISE: gas sol
    ('calves', 1, 19, 1), -- WEIGHTED_STANDING_CALF_RAISE: gas sol
    ('calves', 1, 20, 1), -- STANDING_DUMBBELL_CALF_RAISE: gas sol
    ('calves', 1, 65535, 1); -- generic: gas sol

-- CARDIO
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('abs', 2, 0, 1), ('obliques', 2, 0, 1), -- BOB_AND_WEAVE_CIRCLE: eo ra
    ('abs', 2, 1, 1), ('obliques', 2, 1, 1), -- WEIGHTED_BOB_AND_WEAVE_CIRCLE: eo ra
    ('abs', 2, 2, 1), ('deltoids', 2, 2, 0), ('obliques', 2, 2, 0), ('quadriceps', 2, 2, 0), -- CARDIO_CORE_CRAWL: ra / eo ad vas
    ('abs', 2, 3, 1), ('deltoids', 2, 3, 0), ('obliques', 2, 3, 0), ('quadriceps', 2, 3, 0), -- WEIGHTED_CARDIO_CORE_CRAWL: ra / eo ad vas
    ('calves', 2, 4, 1), ('quadriceps', 2, 4, 0), -- DOUBLE_UNDER: gas sol / vas
    ('calves', 2, 5, 1), ('quadriceps', 2, 5, 0), -- WEIGHTED_DOUBLE_UNDER: gas sol / vas
    ('calves', 2, 6, 1), ('quadriceps', 2, 6, 0), -- JUMP_ROPE: gas sol / vas
    ('calves', 2, 7, 1), ('quadriceps', 2, 7, 0), -- WEIGHTED_JUMP_ROPE: gas sol / vas
    ('calves', 2, 8, 1), ('quadriceps', 2, 8, 0), -- JUMP_ROPE_CROSSOVER: gas sol / vas
    ('calves', 2, 9, 1), ('quadriceps', 2, 9, 0), -- WEIGHTED_JUMP_ROPE_CROSSOVER: gas sol / vas
    ('calves', 2, 10, 1), ('quadriceps', 2, 10, 0), -- JUMP_ROPE_JOG: gas sol / vas
    ('calves', 2, 11, 1), ('quadriceps', 2, 11, 0), -- WEIGHTED_JUMP_ROPE_JOG: gas sol / vas
    ('calves', 2, 12, 1), ('adductors', 2, 12, 0), ('deltoids', 2, 12, 0), ('gluteal', 2, 12, 0), ('quadriceps', 2, 12, 0), -- JUMPING_JACKS: gas sol / gmed add vas md
    ('calves', 2, 13, 1), ('adductors', 2, 13, 0), ('deltoids', 2, 13, 0), ('gluteal', 2, 13, 0), ('quadriceps', 2, 13, 0), -- WEIGHTED_JUMPING_JACKS: gas sol / gmed add vas md
    ('calves', 2, 14, 1), ('quadriceps', 2, 14, 1), ('gluteal', 2, 14, 0), ('obliques', 2, 14, 0), -- SKI_MOGULS: vas gas sol / gmax gmed eo
    ('calves', 2, 15, 1), ('quadriceps', 2, 15, 1), ('gluteal', 2, 15, 0), ('obliques', 2, 15, 0), -- WEIGHTED_SKI_MOGULS: vas gas sol / gmax gmed eo
    ('calves', 2, 16, 1), ('gluteal', 2, 16, 1), ('quadriceps', 2, 16, 1), ('hamstring', 2, 16, 0), -- SPLIT_JACKS: gas sol vas gmax / ham
    ('calves', 2, 17, 1), ('gluteal', 2, 17, 1), ('quadriceps', 2, 17, 1), ('hamstring', 2, 17, 0), -- WEIGHTED_SPLIT_JACKS: gas sol vas gmax / ham
    ('calves', 2, 18, 1), ('gluteal', 2, 18, 1), ('quadriceps', 2, 18, 1), ('adductors', 2, 18, 0), -- SQUAT_JACKS: vas gmax gas sol / add
    ('calves', 2, 19, 1), ('gluteal', 2, 19, 1), ('quadriceps', 2, 19, 1), ('adductors', 2, 19, 0), -- WEIGHTED_SQUAT_JACKS: vas gmax gas sol / add
    ('calves', 2, 20, 1), ('quadriceps', 2, 20, 0), -- TRIPLE_UNDER: gas sol / vas
    ('calves', 2, 21, 1), ('quadriceps', 2, 21, 0), -- WEIGHTED_TRIPLE_UNDER: gas sol / vas
    ('abs', 2, 43, 1), ('triceps', 2, 43, 1), ('upper-back', 2, 43, 1), ('calves', 2, 43, 0), ('deltoids', 2, 43, 0), ('obliques', 2, 43, 0), ('quadriceps', 2, 43, 0); -- CROSS_COUNTRY_SKI_MACHINE: ld tm tb ra / eo pd vas gas

-- CARRY
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('forearm', 3, 0, 1), -- BAR_HOLDS: wf
    ('forearm', 3, 1, 1), ('trapezius', 3, 1, 1), ('lower-back', 3, 1, 0), ('obliques', 3, 1, 0), -- FARMERS_WALK: wf ut / es ql eo
    ('calves', 3, 2, 1), ('forearm', 3, 2, 1), ('trapezius', 3, 2, 1), ('lower-back', 3, 2, 0), ('obliques', 3, 2, 0), -- FARMERS_WALK_ON_TOES: wf ut gas sol / es ql eo
    ('forearm', 3, 3, 1), -- HEX_DUMBBELL_HOLD: wf
    ('deltoids', 3, 4, 1), ('obliques', 3, 4, 0), ('trapezius', 3, 4, 0), -- OVERHEAD_CARRY: ad md / ut lt eo
    ('deltoids', 3, 5, 1), ('obliques', 3, 5, 0), ('trapezius', 3, 5, 0), -- DUMBBELL_WAITER_CARRY: ad md / ut lt eo
    ('forearm', 3, 6, 1), ('gluteal', 3, 6, 1), ('quadriceps', 3, 6, 1), ('adductors', 3, 6, 0), ('hamstring', 3, 6, 0), ('lower-back', 3, 6, 0), ('obliques', 3, 6, 0), ('trapezius', 3, 6, 0), -- FARMERS_CARRY_WALK_LUNGE: wf vas gmax / ut ham add es eo
    ('forearm', 3, 7, 1), ('trapezius', 3, 7, 1), ('lower-back', 3, 7, 0), ('obliques', 3, 7, 0), -- FARMERS_CARRY: wf ut / es ql eo
    ('calves', 3, 8, 1), ('forearm', 3, 8, 1), ('trapezius', 3, 8, 1), ('lower-back', 3, 8, 0), ('obliques', 3, 8, 0), -- FARMERS_CARRY_ON_TOES: wf ut gas sol / es ql eo
    ('forearm', 3, 65535, 1); -- generic: wf

-- CHOP
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 4, 0, 1), ('hamstring', 4, 0, 1), ('lower-back', 4, 0, 0), -- CABLE_PULL_THROUGH: gmax ham / es
    ('obliques', 4, 1, 1), ('abs', 4, 1, 0), ('deltoids', 4, 1, 0), -- CABLE_ROTATIONAL_LIFT: eo / ra ad md
    ('obliques', 4, 2, 1), ('abs', 4, 2, 0), -- CABLE_WOODCHOP: eo / ra
    ('abs', 4, 3, 1), ('obliques', 4, 3, 1), -- CROSS_CHOP_TO_KNEE: eo ra
    ('abs', 4, 4, 1), ('obliques', 4, 4, 1), -- WEIGHTED_CROSS_CHOP_TO_KNEE: eo ra
    ('obliques', 4, 5, 1), ('abs', 4, 5, 0), ('deltoids', 4, 5, 0), ('lower-back', 4, 5, 0), -- DUMBBELL_CHOP: eo / ra ad es
    ('obliques', 4, 6, 1), ('abs', 4, 6, 0), -- HALF_KNEELING_ROTATION: eo / ra
    ('obliques', 4, 7, 1), ('abs', 4, 7, 0), -- WEIGHTED_HALF_KNEELING_ROTATION: eo / ra
    ('obliques', 4, 8, 1), ('abs', 4, 8, 0), -- HALF_KNEELING_ROTATIONAL_CHOP: eo / ra
    ('obliques', 4, 9, 1), ('abs', 4, 9, 0), ('deltoids', 4, 9, 0), -- HALF_KNEELING_ROTATIONAL_REVERSE_CHOP: eo / ra ad md
    ('obliques', 4, 10, 1), ('abs', 4, 10, 0), -- HALF_KNEELING_STABILITY_CHOP: eo / ra
    ('obliques', 4, 11, 1), ('abs', 4, 11, 0), ('deltoids', 4, 11, 0), -- HALF_KNEELING_STABILITY_REVERSE_CHOP: eo / ra ad md
    ('obliques', 4, 12, 1), ('abs', 4, 12, 0), -- KNEELING_ROTATIONAL_CHOP: eo / ra
    ('obliques', 4, 13, 1), ('abs', 4, 13, 0), ('deltoids', 4, 13, 0), -- KNEELING_ROTATIONAL_REVERSE_CHOP: eo / ra ad md
    ('obliques', 4, 14, 1), ('abs', 4, 14, 0), -- KNEELING_STABILITY_CHOP: eo / ra
    ('obliques', 4, 15, 1), ('abs', 4, 15, 0), -- KNEELING_WOODCHOPPER: eo / ra
    ('obliques', 4, 16, 1), ('abs', 4, 16, 0), -- MEDICINE_BALL_WOOD_CHOPS: eo / ra
    ('gluteal', 4, 17, 1), ('obliques', 4, 17, 1), ('quadriceps', 4, 17, 1), ('abs', 4, 17, 0), ('deltoids', 4, 17, 0), -- POWER_SQUAT_CHOPS: vas gmax eo / ra ad
    ('gluteal', 4, 18, 1), ('obliques', 4, 18, 1), ('quadriceps', 4, 18, 1), ('abs', 4, 18, 0), ('deltoids', 4, 18, 0), -- WEIGHTED_POWER_SQUAT_CHOPS: vas gmax eo / ra ad
    ('obliques', 4, 19, 1), ('abs', 4, 19, 0), -- STANDING_ROTATIONAL_CHOP: eo / ra
    ('obliques', 4, 20, 1), ('abs', 4, 20, 0), -- STANDING_SPLIT_ROTATIONAL_CHOP: eo / ra
    ('obliques', 4, 21, 1), ('abs', 4, 21, 0), ('deltoids', 4, 21, 0), -- STANDING_SPLIT_ROTATIONAL_REVERSE_CHOP: eo / ra ad md
    ('obliques', 4, 22, 1), ('abs', 4, 22, 0), ('deltoids', 4, 22, 0), -- STANDING_STABILITY_REVERSE_CHOP: eo / ra ad md
    ('obliques', 4, 65535, 1), ('abs', 4, 65535, 0); -- generic: eo / ra

-- CORE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('abs', 5, 0, 1), ('obliques', 5, 0, 1), ('deltoids', 5, 0, 0), -- ABS_JABS: eo ra / ad
    ('abs', 5, 1, 1), ('obliques', 5, 1, 1), ('deltoids', 5, 1, 0), -- WEIGHTED_ABS_JABS: eo ra / ad
    ('abs', 5, 2, 1), ('deltoids', 5, 2, 0), ('obliques', 5, 2, 0), -- ALTERNATING_PLATE_REACH: ra / eo ad
    ('abs', 5, 3, 1), ('obliques', 5, 3, 0), ('upper-back', 5, 3, 0), -- BARBELL_ROLLOUT: ra / eo ld tm
    ('abs', 5, 4, 1), ('obliques', 5, 4, 0), ('upper-back', 5, 4, 0), -- WEIGHTED_BARBELL_ROLLOUT: ra / eo ld tm
    ('abs', 5, 5, 1), ('obliques', 5, 5, 1), -- BODY_BAR_OBLIQUE_TWIST: eo ra
    ('abs', 5, 6, 1), ('obliques', 5, 6, 1), -- CABLE_CORE_PRESS: eo ra
    ('obliques', 5, 7, 1), ('lower-back', 5, 7, 0), -- CABLE_SIDE_BEND: eo / ql
    ('obliques', 5, 8, 1), ('lower-back', 5, 8, 0), -- SIDE_BEND: eo / ql
    ('obliques', 5, 9, 1), ('lower-back', 5, 9, 0), -- WEIGHTED_SIDE_BEND: eo / ql
    ('abs', 5, 10, 1), ('obliques', 5, 10, 0), -- CRESCENT_CIRCLE: ra / eo
    ('abs', 5, 11, 1), ('obliques', 5, 11, 0), -- WEIGHTED_CRESCENT_CIRCLE: ra / eo
    ('abs', 5, 12, 1), ('obliques', 5, 12, 1), -- CYCLING_RUSSIAN_TWIST: eo ra
    ('abs', 5, 13, 1), ('obliques', 5, 13, 1), -- WEIGHTED_CYCLING_RUSSIAN_TWIST: eo ra
    ('abs', 5, 14, 1), ('obliques', 5, 14, 1), -- ELEVATED_FEET_RUSSIAN_TWIST: eo ra
    ('abs', 5, 15, 1), ('obliques', 5, 15, 1), -- WEIGHTED_ELEVATED_FEET_RUSSIAN_TWIST: eo ra
    ('abs', 5, 16, 1), ('deltoids', 5, 16, 1), ('obliques', 5, 16, 1), ('gluteal', 5, 16, 0), ('triceps', 5, 16, 0), -- HALF_TURKISH_GET_UP: ad md ra eo / tb gmax
    ('obliques', 5, 17, 1), ('deltoids', 5, 17, 0), ('gluteal', 5, 17, 0), ('hamstring', 5, 17, 0), -- KETTLEBELL_WINDMILL: eo / md ham gmax
    ('abs', 5, 18, 1), ('obliques', 5, 18, 0), ('upper-back', 5, 18, 0), -- KNEELING_AB_WHEEL: ra / eo ld tm
    ('abs', 5, 19, 1), ('obliques', 5, 19, 0), ('upper-back', 5, 19, 0), -- WEIGHTED_KNEELING_AB_WHEEL: ra / eo ld tm
    ('abs', 5, 20, 1), ('upper-back', 5, 20, 1), ('deltoids', 5, 20, 0), ('obliques', 5, 20, 0), ('triceps', 5, 20, 0), -- MODIFIED_FRONT_LEVER: ld tm ra / eo pd tb
    ('abs', 5, 21, 1), ('obliques', 5, 21, 0), ('quadriceps', 5, 21, 0), -- OPEN_KNEE_TUCKS: ra / eo rf
    ('abs', 5, 22, 1), ('obliques', 5, 22, 0), ('quadriceps', 5, 22, 0), -- WEIGHTED_OPEN_KNEE_TUCKS: ra / eo rf
    ('gluteal', 5, 23, 1), ('obliques', 5, 23, 1), ('abs', 5, 23, 0), -- SIDE_ABS_LEG_LIFT: eo gmed / ra
    ('gluteal', 5, 24, 1), ('obliques', 5, 24, 1), ('abs', 5, 24, 0), -- WEIGHTED_SIDE_ABS_LEG_LIFT: eo gmed / ra
    ('abs', 5, 25, 1), ('obliques', 5, 25, 0), -- SWISS_BALL_JACKKNIFE: ra / eo
    ('abs', 5, 26, 1), ('obliques', 5, 26, 0), -- WEIGHTED_SWISS_BALL_JACKKNIFE: ra / eo
    ('abs', 5, 27, 1), ('obliques', 5, 27, 1), -- SWISS_BALL_PIKE: ra eo
    ('abs', 5, 28, 1), ('obliques', 5, 28, 1), -- WEIGHTED_SWISS_BALL_PIKE: ra eo
    ('abs', 5, 29, 1), ('obliques', 5, 29, 0), -- SWISS_BALL_ROLLOUT: ra / eo
    ('abs', 5, 30, 1), ('obliques', 5, 30, 0), -- WEIGHTED_SWISS_BALL_ROLLOUT: ra / eo
    ('abs', 5, 31, 1), ('obliques', 5, 31, 0), -- TRIANGLE_HIP_PRESS: ra / eo
    ('abs', 5, 32, 1), ('obliques', 5, 32, 0), -- WEIGHTED_TRIANGLE_HIP_PRESS: ra / eo
    ('abs', 5, 33, 1), ('obliques', 5, 33, 0), -- TRX_SUSPENDED_JACKKNIFE: ra / eo
    ('abs', 5, 34, 1), ('obliques', 5, 34, 0), -- WEIGHTED_TRX_SUSPENDED_JACKKNIFE: ra / eo
    ('abs', 5, 35, 1), ('obliques', 5, 35, 0), ('quadriceps', 5, 35, 0), -- U_BOAT: ra / eo rf
    ('abs', 5, 36, 1), ('obliques', 5, 36, 0), ('quadriceps', 5, 36, 0), -- WEIGHTED_U_BOAT: ra / eo rf
    ('hamstring', 5, 37, 1), ('gluteal', 5, 37, 0), -- WINDMILL_SWITCHES: ham / gmax
    ('hamstring', 5, 38, 1), ('gluteal', 5, 38, 0), -- WEIGHTED_WINDMILL_SWITCHES: ham / gmax
    ('abs', 5, 39, 1), ('obliques', 5, 39, 0), ('upper-back', 5, 39, 0), -- ALTERNATING_SLIDE_OUT: ra / eo ld tm
    ('abs', 5, 40, 1), ('obliques', 5, 40, 0), ('upper-back', 5, 40, 0), -- WEIGHTED_ALTERNATING_SLIDE_OUT: ra / eo ld tm
    ('gluteal', 5, 41, 1), ('hamstring', 5, 41, 1), ('lower-back', 5, 41, 1), -- GHD_BACK_EXTENSIONS: es ham gmax
    ('gluteal', 5, 42, 1), ('hamstring', 5, 42, 1), ('lower-back', 5, 42, 1), -- WEIGHTED_GHD_BACK_EXTENSIONS: es ham gmax
    ('abs', 5, 43, 1), ('deltoids', 5, 43, 1), ('obliques', 5, 43, 0), ('trapezius', 5, 43, 0), ('triceps', 5, 43, 0), -- OVERHEAD_WALK: ad md ra / ut lt eo tb
    ('abs', 5, 44, 1), ('chest', 5, 44, 0), ('deltoids', 5, 44, 0), ('hamstring', 5, 44, 0), -- INCHWORM: ra / ad pms ham
    ('abs', 5, 45, 1), ('upper-back', 5, 45, 1), ('deltoids', 5, 45, 0), ('obliques', 5, 45, 0), ('triceps', 5, 45, 0), -- WEIGHTED_MODIFIED_FRONT_LEVER: ld tm ra / eo pd tb
    ('abs', 5, 46, 1), ('obliques', 5, 46, 1), -- RUSSIAN_TWIST: eo ra
    ('abs', 5, 75, 1), ('quadriceps', 5, 75, 1), ('forearm', 5, 75, 0), ('obliques', 5, 75, 0), -- HANGING_L_SIT: ra rf / eo wf
    ('abs', 5, 79, 1), ('quadriceps', 5, 79, 1), ('obliques', 5, 79, 0), ('triceps', 5, 79, 0), -- RING_L_SIT: ra rf / eo tb
    ('abs', 5, 84, 1), ('forearm', 5, 84, 0), ('obliques', 5, 84, 0), ('quadriceps', 5, 84, 0), -- TOES_TO_ELBOWS: ra / eo rf wf
    ('abs', 5, 88, 1), ('quadriceps', 5, 88, 1), ('obliques', 5, 88, 0), ('triceps', 5, 88, 0), -- L_SIT: ra rf / eo tb
    ('deltoids', 5, 89, 1), ('obliques', 5, 89, 1), ('abs', 5, 89, 0), ('gluteal', 5, 89, 0), ('quadriceps', 5, 89, 0), ('triceps', 5, 89, 0), -- TURKISH_GET_UP: ad md eo / ra tb gmax vas
    ('abs', 5, 90, 1), ('quadriceps', 5, 90, 1), ('obliques', 5, 90, 0), ('triceps', 5, 90, 0), -- WEIGHTED_RING_L_SIT: ra rf / eo tb
    ('abs', 5, 91, 1), ('quadriceps', 5, 91, 1), ('forearm', 5, 91, 0), ('obliques', 5, 91, 0), -- WEIGHTED_HANGING_L_SIT: ra rf / eo wf
    ('abs', 5, 92, 1), ('quadriceps', 5, 92, 1), ('obliques', 5, 92, 0), ('triceps', 5, 92, 0), -- WEIGHTED_L_SIT: ra rf / eo tb
    ('abs', 5, 65535, 1), ('obliques', 5, 65535, 1); -- generic: ra eo

-- CRUNCH
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('abs', 6, 0, 1), ('obliques', 6, 0, 1), -- BICYCLE_CRUNCH: eo ra
    ('abs', 6, 1, 1), -- CABLE_CRUNCH: ra
    ('abs', 6, 2, 1), -- CIRCULAR_ARM_CRUNCH: ra
    ('abs', 6, 3, 1), -- CROSSED_ARMS_CRUNCH: ra
    ('abs', 6, 4, 1), -- WEIGHTED_CROSSED_ARMS_CRUNCH: ra
    ('abs', 6, 5, 1), ('obliques', 6, 5, 0), -- CROSS_LEG_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 6, 1), ('obliques', 6, 6, 0), -- WEIGHTED_CROSS_LEG_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 7, 1), ('obliques', 6, 7, 1), -- CRUNCH_CHOP: eo ra
    ('abs', 6, 8, 1), ('obliques', 6, 8, 1), -- WEIGHTED_CRUNCH_CHOP: eo ra
    ('abs', 6, 9, 1), ('obliques', 6, 9, 0), -- DOUBLE_CRUNCH: ra / eo
    ('abs', 6, 10, 1), ('obliques', 6, 10, 0), -- WEIGHTED_DOUBLE_CRUNCH: ra / eo
    ('abs', 6, 11, 1), ('obliques', 6, 11, 1), -- ELBOW_TO_KNEE_CRUNCH: eo ra
    ('abs', 6, 12, 1), ('obliques', 6, 12, 1), -- WEIGHTED_ELBOW_TO_KNEE_CRUNCH: eo ra
    ('abs', 6, 13, 1), ('obliques', 6, 13, 0), ('quadriceps', 6, 13, 0), -- FLUTTER_KICKS: ra / rf eo
    ('abs', 6, 14, 1), ('obliques', 6, 14, 0), ('quadriceps', 6, 14, 0), -- WEIGHTED_FLUTTER_KICKS: ra / rf eo
    ('abs', 6, 15, 1), ('obliques', 6, 15, 0), -- FOAM_ROLLER_REVERSE_CRUNCH_ON_BENCH: ra / eo
    ('abs', 6, 16, 1), ('obliques', 6, 16, 0), -- WEIGHTED_FOAM_ROLLER_REVERSE_CRUNCH_ON_BENCH: ra / eo
    ('abs', 6, 17, 1), ('obliques', 6, 17, 0), -- FOAM_ROLLER_REVERSE_CRUNCH_WITH_DUMBBELL: ra / eo
    ('abs', 6, 18, 1), ('obliques', 6, 18, 0), -- FOAM_ROLLER_REVERSE_CRUNCH_WITH_MEDICINE_BALL: ra / eo
    ('abs', 6, 19, 1), -- FROG_PRESS: ra
    ('abs', 6, 20, 1), ('obliques', 6, 20, 1), ('forearm', 6, 20, 0), ('quadriceps', 6, 20, 0), -- HANGING_KNEE_RAISE_OBLIQUE_CRUNCH: ra eo / rf wf
    ('abs', 6, 21, 1), ('obliques', 6, 21, 1), ('forearm', 6, 21, 0), ('quadriceps', 6, 21, 0), -- WEIGHTED_HANGING_KNEE_RAISE_OBLIQUE_CRUNCH: ra eo / rf wf
    ('obliques', 6, 22, 1), ('lower-back', 6, 22, 0), -- HIP_CROSSOVER: eo / es
    ('obliques', 6, 23, 1), ('lower-back', 6, 23, 0), -- WEIGHTED_HIP_CROSSOVER: eo / es
    ('abs', 6, 24, 1), ('obliques', 6, 24, 0), ('quadriceps', 6, 24, 0), -- HOLLOW_ROCK: ra / eo rf
    ('abs', 6, 25, 1), ('obliques', 6, 25, 0), ('quadriceps', 6, 25, 0), -- WEIGHTED_HOLLOW_ROCK: ra / eo rf
    ('abs', 6, 26, 1), ('obliques', 6, 26, 0), -- INCLINE_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 27, 1), ('obliques', 6, 27, 0), -- WEIGHTED_INCLINE_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 28, 1), -- KNEELING_CABLE_CRUNCH: ra
    ('abs', 6, 29, 1), ('obliques', 6, 29, 1), -- KNEELING_CROSS_CRUNCH: eo ra
    ('abs', 6, 30, 1), ('obliques', 6, 30, 1), -- WEIGHTED_KNEELING_CROSS_CRUNCH: eo ra
    ('obliques', 6, 31, 1), ('abs', 6, 31, 0), -- KNEELING_OBLIQUE_CABLE_CRUNCH: eo / ra
    ('abs', 6, 32, 1), ('forearm', 6, 32, 0), ('obliques', 6, 32, 0), ('quadriceps', 6, 32, 0), -- KNEES_TO_ELBOW: ra / eo rf wf
    ('quadriceps', 6, 33, 1), -- LEG_EXTENSIONS: vas rf
    ('quadriceps', 6, 34, 1), -- WEIGHTED_LEG_EXTENSIONS: vas rf
    ('abs', 6, 35, 1), ('obliques', 6, 35, 0), ('quadriceps', 6, 35, 0), -- LEG_LEVERS: ra / eo rf
    ('abs', 6, 36, 1), -- MCGILL_CURL_UP: ra
    ('abs', 6, 37, 1), -- WEIGHTED_MCGILL_CURL_UP: ra
    ('abs', 6, 38, 1), -- MODIFIED_PILATES_ROLL_UP_WITH_BALL: ra
    ('abs', 6, 39, 1), -- WEIGHTED_MODIFIED_PILATES_ROLL_UP_WITH_BALL: ra
    ('abs', 6, 40, 1), -- PILATES_CRUNCH: ra
    ('abs', 6, 41, 1), -- WEIGHTED_PILATES_CRUNCH: ra
    ('abs', 6, 42, 1), -- PILATES_ROLL_UP_WITH_BALL: ra
    ('abs', 6, 43, 1), -- WEIGHTED_PILATES_ROLL_UP_WITH_BALL: ra
    ('abs', 6, 44, 1), ('obliques', 6, 44, 0), -- RAISED_LEGS_CRUNCH: ra / eo
    ('abs', 6, 45, 1), ('obliques', 6, 45, 0), -- WEIGHTED_RAISED_LEGS_CRUNCH: ra / eo
    ('abs', 6, 46, 1), ('obliques', 6, 46, 0), -- REVERSE_CRUNCH: ra / eo
    ('abs', 6, 47, 1), ('obliques', 6, 47, 0), -- WEIGHTED_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 48, 1), ('obliques', 6, 48, 0), -- REVERSE_CRUNCH_ON_A_BENCH: ra / eo
    ('abs', 6, 49, 1), ('obliques', 6, 49, 0), -- WEIGHTED_REVERSE_CRUNCH_ON_A_BENCH: ra / eo
    ('abs', 6, 50, 1), ('obliques', 6, 50, 0), -- REVERSE_CURL_AND_LIFT: ra / eo
    ('abs', 6, 51, 1), ('obliques', 6, 51, 0), -- WEIGHTED_REVERSE_CURL_AND_LIFT: ra / eo
    ('abs', 6, 52, 1), ('obliques', 6, 52, 1), -- ROTATIONAL_LIFT: eo ra
    ('abs', 6, 53, 1), ('obliques', 6, 53, 1), -- WEIGHTED_ROTATIONAL_LIFT: eo ra
    ('abs', 6, 54, 1), ('obliques', 6, 54, 0), -- SEATED_ALTERNATING_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 55, 1), ('obliques', 6, 55, 0), -- WEIGHTED_SEATED_ALTERNATING_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 56, 1), ('obliques', 6, 56, 1), ('quadriceps', 6, 56, 0), -- SEATED_LEG_U: ra eo / rf
    ('abs', 6, 57, 1), ('obliques', 6, 57, 1), ('quadriceps', 6, 57, 0), -- WEIGHTED_SEATED_LEG_U: ra eo / rf
    ('abs', 6, 58, 1), ('obliques', 6, 58, 1), -- SIDE_TO_SIDE_CRUNCH_AND_WEAVE: eo ra
    ('abs', 6, 59, 1), ('obliques', 6, 59, 1), -- WEIGHTED_SIDE_TO_SIDE_CRUNCH_AND_WEAVE: eo ra
    ('abs', 6, 60, 1), ('obliques', 6, 60, 0), -- SINGLE_LEG_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 61, 1), ('obliques', 6, 61, 0), -- WEIGHTED_SINGLE_LEG_REVERSE_CRUNCH: ra / eo
    ('gluteal', 6, 62, 1), ('obliques', 6, 62, 1), ('quadriceps', 6, 62, 1), ('calves', 6, 62, 0), ('hamstring', 6, 62, 0), -- SKATER_CRUNCH_CROSS: gmax vas eo / ham gas
    ('gluteal', 6, 63, 1), ('obliques', 6, 63, 1), ('quadriceps', 6, 63, 1), ('calves', 6, 63, 0), ('hamstring', 6, 63, 0), -- WEIGHTED_SKATER_CRUNCH_CROSS: gmax vas eo / ham gas
    ('abs', 6, 64, 1), -- STANDING_CABLE_CRUNCH: ra
    ('obliques', 6, 65, 1), ('abs', 6, 65, 0), -- STANDING_SIDE_CRUNCH: eo / ra
    ('abs', 6, 66, 1), ('obliques', 6, 66, 0), -- STEP_CLIMB: ra / eo
    ('abs', 6, 67, 1), ('obliques', 6, 67, 0), -- WEIGHTED_STEP_CLIMB: ra / eo
    ('abs', 6, 68, 1), -- SWISS_BALL_CRUNCH: ra
    ('abs', 6, 69, 1), ('obliques', 6, 69, 0), -- SWISS_BALL_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 70, 1), ('obliques', 6, 70, 0), -- WEIGHTED_SWISS_BALL_REVERSE_CRUNCH: ra / eo
    ('abs', 6, 71, 1), ('obliques', 6, 71, 1), -- SWISS_BALL_RUSSIAN_TWIST: eo ra
    ('abs', 6, 72, 1), ('obliques', 6, 72, 1), -- WEIGHTED_SWISS_BALL_RUSSIAN_TWIST: eo ra
    ('obliques', 6, 73, 1), ('abs', 6, 73, 0), -- SWISS_BALL_SIDE_CRUNCH: eo / ra
    ('obliques', 6, 74, 1), ('abs', 6, 74, 0), -- WEIGHTED_SWISS_BALL_SIDE_CRUNCH: eo / ra
    ('abs', 6, 75, 1), -- THORACIC_CRUNCHES_ON_FOAM_ROLLER: ra
    ('abs', 6, 76, 1), -- WEIGHTED_THORACIC_CRUNCHES_ON_FOAM_ROLLER: ra
    ('abs', 6, 77, 1), ('obliques', 6, 77, 0), -- TRICEPS_CRUNCH: ra / eo
    ('abs', 6, 78, 1), ('obliques', 6, 78, 1), -- WEIGHTED_BICYCLE_CRUNCH: eo ra
    ('abs', 6, 79, 1), -- WEIGHTED_CRUNCH: ra
    ('abs', 6, 80, 1), -- WEIGHTED_SWISS_BALL_CRUNCH: ra
    ('abs', 6, 81, 1), ('forearm', 6, 81, 0), ('obliques', 6, 81, 0), ('quadriceps', 6, 81, 0), -- TOES_TO_BAR: ra / eo rf wf
    ('abs', 6, 82, 1), ('forearm', 6, 82, 0), ('obliques', 6, 82, 0), ('quadriceps', 6, 82, 0), -- WEIGHTED_TOES_TO_BAR: ra / eo rf wf
    ('abs', 6, 83, 1), -- CRUNCH: ra
    ('abs', 6, 84, 1), ('obliques', 6, 84, 0), ('quadriceps', 6, 84, 0), -- STRAIGHT_LEG_CRUNCH_WITH_BALL: ra / eo rf
    ('abs', 6, 86, 1), ('obliques', 6, 86, 0), -- LEG_CLIMB_CRUNCH: ra / eo
    ('abs', 6, 87, 1), ('obliques', 6, 87, 0), ('quadriceps', 6, 87, 0), -- RUCK_FLUTTER_KICKS: ra / rf eo
    ('abs', 6, 65535, 1); -- generic: ra

-- CURL
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('biceps', 7, 0, 1), ('forearm', 7, 0, 0), -- ALTERNATING_DUMBBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 1, 1), ('forearm', 7, 1, 0), -- ALTERNATING_DUMBBELL_BICEPS_CURL_ON_SWISS_BALL: bb br / brd
    ('biceps', 7, 2, 1), ('forearm', 7, 2, 0), -- ALTERNATING_INCLINE_DUMBBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 3, 1), ('forearm', 7, 3, 0), -- BARBELL_BICEPS_CURL: bb br / brd
    ('forearm', 7, 4, 1), -- BARBELL_REVERSE_WRIST_CURL: we
    ('forearm', 7, 5, 1), -- BARBELL_WRIST_CURL: wf
    ('forearm', 7, 6, 1), -- BEHIND_THE_BACK_BARBELL_REVERSE_WRIST_CURL: we
    ('biceps', 7, 7, 1), ('forearm', 7, 7, 0), -- BEHIND_THE_BACK_ONE_ARM_CABLE_CURL: bb br / brd
    ('biceps', 7, 8, 1), ('forearm', 7, 8, 0), -- CABLE_BICEPS_CURL: bb br / brd
    ('biceps', 7, 9, 1), ('forearm', 7, 9, 0), -- CABLE_HAMMER_CURL: bb br / brd
    ('biceps', 7, 10, 1), ('forearm', 7, 10, 0), -- CHEATING_BARBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 11, 1), ('forearm', 7, 11, 0), -- CLOSE_GRIP_EZ_BAR_BICEPS_CURL: bb br / brd
    ('biceps', 7, 12, 1), ('forearm', 7, 12, 0), -- CROSS_BODY_DUMBBELL_HAMMER_CURL: bb br / brd
    ('biceps', 7, 13, 1), ('forearm', 7, 13, 0), -- DEAD_HANG_BICEPS_CURL: bb br / brd
    ('biceps', 7, 14, 1), ('forearm', 7, 14, 0), -- DECLINE_HAMMER_CURL: bb br / brd
    ('biceps', 7, 15, 1), ('forearm', 7, 15, 0), -- DUMBBELL_BICEPS_CURL_WITH_STATIC_HOLD: bb br / brd
    ('biceps', 7, 16, 1), ('forearm', 7, 16, 0), -- DUMBBELL_HAMMER_CURL: bb br / brd
    ('forearm', 7, 17, 1), -- DUMBBELL_REVERSE_WRIST_CURL: we
    ('forearm', 7, 18, 1), -- DUMBBELL_WRIST_CURL: wf
    ('biceps', 7, 19, 1), ('forearm', 7, 19, 0), -- EZ_BAR_PREACHER_CURL: bb br / brd
    ('biceps', 7, 20, 1), ('forearm', 7, 20, 0), -- FORWARD_BEND_BICEPS_CURL: bb br / brd
    ('biceps', 7, 21, 1), ('deltoids', 7, 21, 1), ('forearm', 7, 21, 0), ('trapezius', 7, 21, 0), ('triceps', 7, 21, 0), -- HAMMER_CURL_TO_PRESS: bb br ad md / brd tb ut
    ('biceps', 7, 22, 1), ('forearm', 7, 22, 0), -- INCLINE_DUMBBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 23, 1), ('forearm', 7, 23, 0), -- INCLINE_OFFSET_THUMB_DUMBBELL_CURL: bb br / brd
    ('biceps', 7, 24, 1), ('forearm', 7, 24, 0), -- KETTLEBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 25, 1), ('forearm', 7, 25, 0), -- LYING_CONCENTRATION_CABLE_CURL: bb br / brd
    ('biceps', 7, 26, 1), ('forearm', 7, 26, 0), -- ONE_ARM_PREACHER_CURL: bb br / brd
    ('biceps', 7, 27, 1), ('forearm', 7, 27, 1), -- PLATE_PINCH_CURL: br bb wf
    ('biceps', 7, 28, 1), ('forearm', 7, 28, 0), -- PREACHER_CURL_WITH_CABLE: bb br / brd
    ('biceps', 7, 29, 1), ('forearm', 7, 29, 1), -- REVERSE_EZ_BAR_CURL: br brd bb
    ('forearm', 7, 30, 1), -- REVERSE_GRIP_WRIST_CURL: we
    ('biceps', 7, 31, 1), ('forearm', 7, 31, 1), -- REVERSE_GRIP_BARBELL_BICEPS_CURL: br brd bb
    ('biceps', 7, 32, 1), ('forearm', 7, 32, 0), -- SEATED_ALTERNATING_DUMBBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 33, 1), ('forearm', 7, 33, 0), -- SEATED_DUMBBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 34, 1), ('forearm', 7, 34, 1), -- SEATED_REVERSE_DUMBBELL_CURL: br brd bb
    ('biceps', 7, 35, 1), ('forearm', 7, 35, 0), -- SPLIT_STANCE_OFFSET_PINKY_DUMBBELL_CURL: bb br / brd
    ('biceps', 7, 36, 1), ('forearm', 7, 36, 0), -- STANDING_ALTERNATING_DUMBBELL_CURLS: bb br / brd
    ('biceps', 7, 37, 1), ('forearm', 7, 37, 0), -- STANDING_DUMBBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 38, 1), ('forearm', 7, 38, 0), -- STANDING_EZ_BAR_BICEPS_CURL: bb br / brd
    ('biceps', 7, 39, 1), ('forearm', 7, 39, 0), -- STATIC_CURL: bb br / brd
    ('triceps', 7, 40, 1), -- SWISS_BALL_DUMBBELL_OVERHEAD_TRICEPS_EXTENSION: tb
    ('biceps', 7, 41, 1), ('forearm', 7, 41, 0), -- SWISS_BALL_EZ_BAR_PREACHER_CURL: bb br / brd
    ('biceps', 7, 42, 1), ('forearm', 7, 42, 0), -- TWISTING_STANDING_DUMBBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 43, 1), ('forearm', 7, 43, 0), -- WIDE_GRIP_EZ_BAR_BICEPS_CURL: bb br / brd
    ('biceps', 7, 44, 1), ('forearm', 7, 44, 0), -- ONE_ARM_CONCENTRATION_CURL: bb br / brd
    ('biceps', 7, 45, 1), ('forearm', 7, 45, 1), -- STANDING_ZOTTMAN_BICEPS_CURL: bb brd / wf
    ('biceps', 7, 46, 1), ('forearm', 7, 46, 0), -- DUMBBELL_BICEPS_CURL: bb br / brd
    ('biceps', 7, 65535, 1), ('forearm', 7, 65535, 0); -- generic: bb br / brd

-- DEADLIFT
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 8, 0, 1), ('hamstring', 8, 0, 1), ('lower-back', 8, 0, 1), ('adductors', 8, 0, 0), ('forearm', 8, 0, 0), ('quadriceps', 8, 0, 0), ('trapezius', 8, 0, 0), -- BARBELL_DEADLIFT: es gmax ham / vas add ut mt rh wf
    ('gluteal', 8, 1, 1), ('hamstring', 8, 1, 1), ('adductors', 8, 1, 0), ('lower-back', 8, 1, 0), -- BARBELL_STRAIGHT_LEG_DEADLIFT: ham gmax / es add
    ('gluteal', 8, 2, 1), ('hamstring', 8, 2, 1), ('lower-back', 8, 2, 1), ('adductors', 8, 2, 0), ('forearm', 8, 2, 0), ('quadriceps', 8, 2, 0), ('trapezius', 8, 2, 0), -- DUMBBELL_DEADLIFT: es gmax ham / vas add ut mt rh wf
    ('gluteal', 8, 3, 1), ('hamstring', 8, 3, 1), ('upper-back', 8, 3, 1), ('biceps', 8, 3, 0), ('deltoids', 8, 3, 0), ('lower-back', 8, 3, 0), ('trapezius', 8, 3, 0), -- DUMBBELL_SINGLE_LEG_DEADLIFT_TO_ROW: ham gmax ld / es mt rh pd bb
    ('gluteal', 8, 4, 1), ('hamstring', 8, 4, 1), ('adductors', 8, 4, 0), ('lower-back', 8, 4, 0), -- DUMBBELL_STRAIGHT_LEG_DEADLIFT: ham gmax / es add
    ('gluteal', 8, 5, 1), ('hamstring', 8, 5, 1), ('quadriceps', 8, 5, 1), ('lower-back', 8, 5, 0), ('obliques', 8, 5, 0), -- KETTLEBELL_FLOOR_TO_SHELF: gmax vas ham / es eo
    ('gluteal', 8, 6, 1), ('hamstring', 8, 6, 1), ('adductors', 8, 6, 0), ('lower-back', 8, 6, 0), -- ONE_ARM_ONE_LEG_DEADLIFT: ham gmax / es add
    ('gluteal', 8, 7, 1), ('lower-back', 8, 7, 1), ('forearm', 8, 7, 0), ('hamstring', 8, 7, 0), ('trapezius', 8, 7, 0), -- RACK_PULL: es gmax / ham ut mt rh wf
    ('gluteal', 8, 8, 1), ('hamstring', 8, 8, 1), ('adductors', 8, 8, 0), ('lower-back', 8, 8, 0), -- ROTATIONAL_DUMBBELL_STRAIGHT_LEG_DEADLIFT: ham gmax / es add
    ('gluteal', 8, 9, 1), ('hamstring', 8, 9, 1), ('lower-back', 8, 9, 1), ('adductors', 8, 9, 0), ('forearm', 8, 9, 0), ('quadriceps', 8, 9, 0), ('trapezius', 8, 9, 0), -- SINGLE_ARM_DEADLIFT: es gmax ham / vas add ut mt rh wf
    ('gluteal', 8, 10, 1), ('hamstring', 8, 10, 1), ('adductors', 8, 10, 0), ('lower-back', 8, 10, 0), -- SINGLE_LEG_BARBELL_DEADLIFT: ham gmax / es add
    ('gluteal', 8, 11, 1), ('hamstring', 8, 11, 1), ('adductors', 8, 11, 0), ('lower-back', 8, 11, 0), -- SINGLE_LEG_BARBELL_STRAIGHT_LEG_DEADLIFT: ham gmax / es add
    ('gluteal', 8, 12, 1), ('hamstring', 8, 12, 1), ('adductors', 8, 12, 0), ('lower-back', 8, 12, 0), -- SINGLE_LEG_DEADLIFT_WITH_BARBELL: ham gmax / es add
    ('gluteal', 8, 13, 1), ('hamstring', 8, 13, 1), ('adductors', 8, 13, 0), ('lower-back', 8, 13, 0), -- SINGLE_LEG_RDL_CIRCUIT: ham gmax / es add
    ('gluteal', 8, 14, 1), ('hamstring', 8, 14, 1), ('adductors', 8, 14, 0), ('lower-back', 8, 14, 0), -- SINGLE_LEG_ROMANIAN_DEADLIFT_WITH_DUMBBELL: ham gmax / es add
    ('adductors', 8, 15, 1), ('gluteal', 8, 15, 1), ('quadriceps', 8, 15, 1), ('forearm', 8, 15, 0), ('hamstring', 8, 15, 0), ('lower-back', 8, 15, 0), ('trapezius', 8, 15, 0), -- SUMO_DEADLIFT: gmax vas add / ham es ut mt wf
    ('adductors', 8, 16, 1), ('gluteal', 8, 16, 1), ('trapezius', 8, 16, 1), ('deltoids', 8, 16, 0), ('hamstring', 8, 16, 0), ('lower-back', 8, 16, 0), ('quadriceps', 8, 16, 0), -- SUMO_DEADLIFT_HIGH_PULL: gmax add ut / vas ham es md
    ('gluteal', 8, 17, 1), ('quadriceps', 8, 17, 1), ('adductors', 8, 17, 0), ('forearm', 8, 17, 0), ('hamstring', 8, 17, 0), ('lower-back', 8, 17, 0), ('trapezius', 8, 17, 0), -- TRAP_BAR_DEADLIFT: vas gmax / ham es add ut mt wf
    ('gluteal', 8, 18, 1), ('hamstring', 8, 18, 1), ('lower-back', 8, 18, 1), ('adductors', 8, 18, 0), ('forearm', 8, 18, 0), ('quadriceps', 8, 18, 0), ('trapezius', 8, 18, 0), -- WIDE_GRIP_BARBELL_DEADLIFT: es gmax ham / vas add ut mt rh wf
    ('gluteal', 8, 20, 1), ('hamstring', 8, 20, 1), ('lower-back', 8, 20, 1), ('adductors', 8, 20, 0), ('forearm', 8, 20, 0), ('quadriceps', 8, 20, 0), ('trapezius', 8, 20, 0), -- KETTLEBELL_DEADLIFT: es gmax ham / vas add ut mt rh wf
    ('adductors', 8, 21, 1), ('gluteal', 8, 21, 1), ('quadriceps', 8, 21, 1), ('forearm', 8, 21, 0), ('hamstring', 8, 21, 0), ('lower-back', 8, 21, 0), ('trapezius', 8, 21, 0), -- KETTLEBELL_SUMO_DEADLIFT: gmax vas add / ham es ut mt wf
    ('gluteal', 8, 23, 1), ('hamstring', 8, 23, 1), ('adductors', 8, 23, 0), ('lower-back', 8, 23, 0), -- ROMANIAN_DEADLIFT: ham gmax / es add
    ('gluteal', 8, 24, 1), ('hamstring', 8, 24, 1), ('adductors', 8, 24, 0), ('lower-back', 8, 24, 0), -- SINGLE_LEG_ROMANIAN_DEADLIFT_CIRCUIT: ham gmax / es add
    ('gluteal', 8, 25, 1), ('hamstring', 8, 25, 1), ('adductors', 8, 25, 0), ('lower-back', 8, 25, 0), -- STRAIGHT_LEG_DEADLIFT: ham gmax / es add
    ('gluteal', 8, 26, 1), ('hamstring', 8, 26, 1), ('lower-back', 8, 26, 1), ('adductors', 8, 26, 0), ('forearm', 8, 26, 0), ('quadriceps', 8, 26, 0), ('trapezius', 8, 26, 0), -- RUCK_DEADLIFT: es gmax ham / vas add ut mt rh wf
    ('gluteal', 8, 27, 1), ('hamstring', 8, 27, 1), ('lower-back', 8, 27, 1), ('adductors', 8, 27, 0), ('forearm', 8, 27, 0), ('quadriceps', 8, 27, 0), ('trapezius', 8, 27, 0), -- BARBELL_DEFICIT_DEADLIFT: es gmax ham / vas add ut mt rh wf
    ('gluteal', 8, 65535, 1), ('hamstring', 8, 65535, 1), ('lower-back', 8, 65535, 1), ('adductors', 8, 65535, 0), ('forearm', 8, 65535, 0), ('quadriceps', 8, 65535, 0), ('trapezius', 8, 65535, 0); -- generic: es gmax ham / vas add ut mt rh wf

-- FLYE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('chest', 9, 0, 1), ('deltoids', 9, 0, 0), -- CABLE_CROSSOVER: pms pmc / ad
    ('chest', 9, 1, 1), ('deltoids', 9, 1, 0), -- DECLINE_DUMBBELL_FLYE: pms pmc / ad
    ('chest', 9, 2, 1), ('deltoids', 9, 2, 0), -- DUMBBELL_FLYE: pms pmc / ad
    ('chest', 9, 3, 1), ('deltoids', 9, 3, 0), -- INCLINE_DUMBBELL_FLYE: pms pmc / ad
    ('chest', 9, 4, 1), ('deltoids', 9, 4, 0), -- KETTLEBELL_FLYE: pms pmc / ad
    ('deltoids', 9, 5, 1), ('trapezius', 9, 5, 1), ('upper-back', 9, 5, 0), -- KNEELING_REAR_FLYE: pd mt rh / inf tmi
    ('deltoids', 9, 6, 1), ('trapezius', 9, 6, 1), ('upper-back', 9, 6, 0), -- SINGLE_ARM_STANDING_CABLE_REVERSE_FLYE: pd mt rh / inf tmi
    ('chest', 9, 7, 1), ('deltoids', 9, 7, 0), -- SWISS_BALL_DUMBBELL_FLYE: pms pmc / ad
    ('deltoids', 9, 11, 1), ('trapezius', 9, 11, 1), ('upper-back', 9, 11, 0), -- INCLINE_REVERSE_FLYE: pd mt rh / inf tmi
    ('chest', 9, 65535, 1), ('deltoids', 9, 65535, 0); -- generic: pms pmc / ad

-- HIP_RAISE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 10, 0, 1), ('hamstring', 10, 0, 0), -- BARBELL_HIP_THRUST_ON_FLOOR: gmax / ham
    ('gluteal', 10, 1, 1), ('hamstring', 10, 1, 0), -- BARBELL_HIP_THRUST_WITH_BENCH: gmax / ham
    ('gluteal', 10, 2, 1), ('lower-back', 10, 2, 1), ('hamstring', 10, 2, 0), -- BENT_KNEE_SWISS_BALL_REVERSE_HIP_RAISE: gmax es / ham
    ('gluteal', 10, 3, 1), ('lower-back', 10, 3, 1), ('hamstring', 10, 3, 0), -- WEIGHTED_BENT_KNEE_SWISS_BALL_REVERSE_HIP_RAISE: gmax es / ham
    ('gluteal', 10, 4, 1), ('hamstring', 10, 4, 0), -- BRIDGE_WITH_LEG_EXTENSION: gmax / ham
    ('gluteal', 10, 5, 1), ('hamstring', 10, 5, 0), -- WEIGHTED_BRIDGE_WITH_LEG_EXTENSION: gmax / ham
    ('gluteal', 10, 6, 1), ('hamstring', 10, 6, 0), -- CLAM_BRIDGE: gmax gmed / ham
    ('gluteal', 10, 7, 1), ('hamstring', 10, 7, 1), ('abs', 10, 7, 0), -- FRONT_KICK_TABLETOP: gmax ham / ra
    ('gluteal', 10, 8, 1), ('hamstring', 10, 8, 1), ('abs', 10, 8, 0), -- WEIGHTED_FRONT_KICK_TABLETOP: gmax ham / ra
    ('gluteal', 10, 9, 1), ('hamstring', 10, 9, 0), ('obliques', 10, 9, 0), -- HIP_EXTENSION_AND_CROSS: gmax / ham eo
    ('gluteal', 10, 10, 1), ('hamstring', 10, 10, 0), ('obliques', 10, 10, 0), -- WEIGHTED_HIP_EXTENSION_AND_CROSS: gmax / ham eo
    ('gluteal', 10, 11, 1), ('hamstring', 10, 11, 0), -- HIP_RAISE: gmax / ham
    ('gluteal', 10, 12, 1), ('hamstring', 10, 12, 0), -- WEIGHTED_HIP_RAISE: gmax / ham
    ('gluteal', 10, 13, 1), ('hamstring', 10, 13, 1), -- HIP_RAISE_WITH_FEET_ON_SWISS_BALL: ham gmax
    ('gluteal', 10, 14, 1), ('hamstring', 10, 14, 1), -- WEIGHTED_HIP_RAISE_WITH_FEET_ON_SWISS_BALL: ham gmax
    ('gluteal', 10, 15, 1), ('hamstring', 10, 15, 0), -- HIP_RAISE_WITH_HEAD_ON_BOSU_BALL: gmax / ham
    ('gluteal', 10, 16, 1), ('hamstring', 10, 16, 0), -- WEIGHTED_HIP_RAISE_WITH_HEAD_ON_BOSU_BALL: gmax / ham
    ('gluteal', 10, 17, 1), ('hamstring', 10, 17, 0), -- HIP_RAISE_WITH_HEAD_ON_SWISS_BALL: gmax / ham
    ('gluteal', 10, 18, 1), ('hamstring', 10, 18, 0), -- WEIGHTED_HIP_RAISE_WITH_HEAD_ON_SWISS_BALL: gmax / ham
    ('adductors', 10, 19, 1), ('gluteal', 10, 19, 1), ('hamstring', 10, 19, 0), -- HIP_RAISE_WITH_KNEE_SQUEEZE: gmax add / ham
    ('adductors', 10, 20, 1), ('gluteal', 10, 20, 1), ('hamstring', 10, 20, 0), -- WEIGHTED_HIP_RAISE_WITH_KNEE_SQUEEZE: gmax add / ham
    ('gluteal', 10, 21, 1), ('hamstring', 10, 21, 0), -- INCLINE_REAR_LEG_EXTENSION: gmax / ham
    ('gluteal', 10, 22, 1), ('hamstring', 10, 22, 0), -- WEIGHTED_INCLINE_REAR_LEG_EXTENSION: gmax / ham
    ('gluteal', 10, 23, 1), ('hamstring', 10, 23, 1), ('lower-back', 10, 23, 0), ('quadriceps', 10, 23, 0), -- KETTLEBELL_SWING: gmax ham / es vas
    ('gluteal', 10, 24, 1), ('hamstring', 10, 24, 0), -- MARCHING_HIP_RAISE: gmax / ham
    ('gluteal', 10, 25, 1), ('hamstring', 10, 25, 0), -- WEIGHTED_MARCHING_HIP_RAISE: gmax / ham
    ('gluteal', 10, 26, 1), ('hamstring', 10, 26, 1), -- MARCHING_HIP_RAISE_WITH_FEET_ON_A_SWISS_BALL: ham gmax
    ('gluteal', 10, 27, 1), ('hamstring', 10, 27, 1), -- WEIGHTED_MARCHING_HIP_RAISE_WITH_FEET_ON_A_SWISS_BALL: ham gmax
    ('gluteal', 10, 28, 1), ('lower-back', 10, 28, 1), ('hamstring', 10, 28, 0), -- REVERSE_HIP_RAISE: gmax es / ham
    ('gluteal', 10, 29, 1), ('lower-back', 10, 29, 1), ('hamstring', 10, 29, 0), -- WEIGHTED_REVERSE_HIP_RAISE: gmax es / ham
    ('gluteal', 10, 30, 1), ('hamstring', 10, 30, 0), -- SINGLE_LEG_HIP_RAISE: gmax / ham
    ('gluteal', 10, 31, 1), ('hamstring', 10, 31, 0), -- WEIGHTED_SINGLE_LEG_HIP_RAISE: gmax / ham
    ('gluteal', 10, 32, 1), ('hamstring', 10, 32, 1), -- SINGLE_LEG_HIP_RAISE_WITH_FOOT_ON_BENCH: ham gmax
    ('gluteal', 10, 33, 1), ('hamstring', 10, 33, 1), -- WEIGHTED_SINGLE_LEG_HIP_RAISE_WITH_FOOT_ON_BENCH: ham gmax
    ('gluteal', 10, 34, 1), ('hamstring', 10, 34, 1), -- SINGLE_LEG_HIP_RAISE_WITH_FOOT_ON_BOSU_BALL: ham gmax
    ('gluteal', 10, 35, 1), ('hamstring', 10, 35, 1), -- WEIGHTED_SINGLE_LEG_HIP_RAISE_WITH_FOOT_ON_BOSU_BALL: ham gmax
    ('gluteal', 10, 36, 1), ('hamstring', 10, 36, 1), -- SINGLE_LEG_HIP_RAISE_WITH_FOOT_ON_FOAM_ROLLER: ham gmax
    ('gluteal', 10, 37, 1), ('hamstring', 10, 37, 1), -- WEIGHTED_SINGLE_LEG_HIP_RAISE_WITH_FOOT_ON_FOAM_ROLLER: ham gmax
    ('gluteal', 10, 38, 1), ('hamstring', 10, 38, 1), -- SINGLE_LEG_HIP_RAISE_WITH_FOOT_ON_MEDICINE_BALL: ham gmax
    ('gluteal', 10, 39, 1), ('hamstring', 10, 39, 1), -- WEIGHTED_SINGLE_LEG_HIP_RAISE_WITH_FOOT_ON_MEDICINE_BALL: ham gmax
    ('gluteal', 10, 40, 1), ('hamstring', 10, 40, 0), -- SINGLE_LEG_HIP_RAISE_WITH_HEAD_ON_BOSU_BALL: gmax / ham
    ('gluteal', 10, 41, 1), ('hamstring', 10, 41, 0), -- WEIGHTED_SINGLE_LEG_HIP_RAISE_WITH_HEAD_ON_BOSU_BALL: gmax / ham
    ('gluteal', 10, 42, 1), ('hamstring', 10, 42, 0), -- WEIGHTED_CLAM_BRIDGE: gmax gmed / ham
    ('gluteal', 10, 43, 1), ('hamstring', 10, 43, 1), -- SINGLE_LEG_SWISS_BALL_HIP_RAISE_AND_LEG_CURL: ham gmax
    ('gluteal', 10, 65535, 1), ('hamstring', 10, 65535, 0); -- generic: gmax / ham

-- HIP_STABILITY
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 11, 0, 1), -- BAND_SIDE_LYING_LEG_RAISE: gmed
    ('abs', 11, 1, 1), ('obliques', 11, 1, 0), -- DEAD_BUG: ra / eo
    ('abs', 11, 2, 1), ('obliques', 11, 2, 0), -- WEIGHTED_DEAD_BUG: ra / eo
    ('gluteal', 11, 3, 1), -- EXTERNAL_HIP_RAISE: gmed
    ('gluteal', 11, 4, 1), -- WEIGHTED_EXTERNAL_HIP_RAISE: gmed
    ('gluteal', 11, 5, 1), ('hamstring', 11, 5, 0), -- FIRE_HYDRANT_KICKS: gmax gmed / ham
    ('gluteal', 11, 6, 1), ('hamstring', 11, 6, 0), -- WEIGHTED_FIRE_HYDRANT_KICKS: gmax gmed / ham
    ('gluteal', 11, 7, 1), ('adductors', 11, 7, 0), ('quadriceps', 11, 7, 0), -- HIP_CIRCLES: gmed / rf add
    ('gluteal', 11, 8, 1), ('adductors', 11, 8, 0), ('quadriceps', 11, 8, 0), -- WEIGHTED_HIP_CIRCLES: gmed / rf add
    ('adductors', 11, 9, 1), -- INNER_THIGH_LIFT: add
    ('adductors', 11, 10, 1), -- WEIGHTED_INNER_THIGH_LIFT: add
    ('gluteal', 11, 11, 1), -- LATERAL_WALKS_WITH_BAND_AT_ANKLES: gmed
    ('gluteal', 11, 12, 1), ('adductors', 11, 12, 0), -- PRETZEL_SIDE_KICK: gmed gmax / add
    ('gluteal', 11, 13, 1), ('adductors', 11, 13, 0), -- WEIGHTED_PRETZEL_SIDE_KICK: gmed gmax / add
    ('gluteal', 11, 14, 1), ('adductors', 11, 14, 0), -- PRONE_HIP_INTERNAL_ROTATION: gmed / add
    ('gluteal', 11, 15, 1), ('adductors', 11, 15, 0), -- WEIGHTED_PRONE_HIP_INTERNAL_ROTATION: gmed / add
    ('gluteal', 11, 16, 1), ('lower-back', 11, 16, 1), ('obliques', 11, 16, 0), -- QUADRUPED: es gmax / eo
    ('gluteal', 11, 17, 1), ('hamstring', 11, 17, 0), -- QUADRUPED_HIP_EXTENSION: gmax / ham
    ('gluteal', 11, 18, 1), ('hamstring', 11, 18, 0), -- WEIGHTED_QUADRUPED_HIP_EXTENSION: gmax / ham
    ('gluteal', 11, 19, 1), ('hamstring', 11, 19, 0), -- QUADRUPED_WITH_LEG_LIFT: gmax / ham
    ('gluteal', 11, 20, 1), ('hamstring', 11, 20, 0), -- WEIGHTED_QUADRUPED_WITH_LEG_LIFT: gmax / ham
    ('gluteal', 11, 21, 1), -- SIDE_LYING_LEG_RAISE: gmed
    ('gluteal', 11, 22, 1), -- WEIGHTED_SIDE_LYING_LEG_RAISE: gmed
    ('adductors', 11, 23, 1), -- SLIDING_HIP_ADDUCTION: add
    ('adductors', 11, 24, 1), -- WEIGHTED_SLIDING_HIP_ADDUCTION: add
    ('adductors', 11, 25, 1), -- STANDING_ADDUCTION: add
    ('adductors', 11, 26, 1), -- WEIGHTED_STANDING_ADDUCTION: add
    ('gluteal', 11, 27, 1), -- STANDING_CABLE_HIP_ABDUCTION: gmed
    ('gluteal', 11, 28, 1), -- STANDING_HIP_ABDUCTION: gmed
    ('gluteal', 11, 29, 1), -- WEIGHTED_STANDING_HIP_ABDUCTION: gmed
    ('gluteal', 11, 30, 1), ('hamstring', 11, 30, 0), -- STANDING_REAR_LEG_RAISE: gmax / ham
    ('gluteal', 11, 31, 1), ('hamstring', 11, 31, 0), -- WEIGHTED_STANDING_REAR_LEG_RAISE: gmax / ham
    ('gluteal', 11, 32, 1), ('adductors', 11, 32, 0), -- SUPINE_HIP_INTERNAL_ROTATION: gmed / add
    ('gluteal', 11, 33, 1), ('adductors', 11, 33, 0), -- WEIGHTED_SUPINE_HIP_INTERNAL_ROTATION: gmed / add
    ('gluteal', 11, 34, 1), -- LYING_ABDUCTION_STRETCH: gmed
    ('gluteal', 11, 65535, 1), ('adductors', 11, 65535, 0); -- generic: gmed / add

-- HIP_SWING
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 12, 0, 1), ('hamstring', 12, 0, 1), ('lower-back', 12, 0, 0), ('obliques', 12, 0, 0), ('quadriceps', 12, 0, 0), -- SINGLE_ARM_KETTLEBELL_SWING: gmax ham / es vas eo
    ('gluteal', 12, 1, 1), ('hamstring', 12, 1, 1), ('lower-back', 12, 1, 0), ('obliques', 12, 1, 0), ('quadriceps', 12, 1, 0), -- SINGLE_ARM_DUMBBELL_SWING: gmax ham / es vas eo
    ('gluteal', 12, 2, 1), ('hamstring', 12, 2, 1), ('lower-back', 12, 2, 0), ('quadriceps', 12, 2, 0), -- STEP_OUT_SWING: gmax ham / es vas
    ('gluteal', 12, 3, 1), ('hamstring', 12, 3, 1), ('lower-back', 12, 3, 0), ('obliques', 12, 3, 0), ('quadriceps', 12, 3, 0), -- ONE_ARM_SWING: gmax ham / es vas eo
    ('gluteal', 12, 65535, 1), ('hamstring', 12, 65535, 1), ('lower-back', 12, 65535, 0), ('quadriceps', 12, 65535, 0); -- generic: gmax ham / es vas

-- HYPEREXTENSION
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('lower-back', 13, 0, 1), ('gluteal', 13, 0, 0), ('hamstring', 13, 0, 0), -- BACK_EXTENSION_WITH_OPPOSITE_ARM_AND_LEG_REACH: es / gmax ham
    ('lower-back', 13, 1, 1), ('gluteal', 13, 1, 0), ('hamstring', 13, 1, 0), -- WEIGHTED_BACK_EXTENSION_WITH_OPPOSITE_ARM_AND_LEG_REACH: es / gmax ham
    ('obliques', 13, 2, 1), ('gluteal', 13, 2, 0), ('quadriceps', 13, 2, 0), -- BASE_ROTATIONS: eo / gmax vas
    ('obliques', 13, 3, 1), ('gluteal', 13, 3, 0), ('quadriceps', 13, 3, 0), -- WEIGHTED_BASE_ROTATIONS: eo / gmax vas
    ('gluteal', 13, 4, 1), ('lower-back', 13, 4, 1), ('hamstring', 13, 4, 0), -- BENT_KNEE_REVERSE_HYPEREXTENSION: gmax es / ham
    ('gluteal', 13, 5, 1), ('lower-back', 13, 5, 1), ('hamstring', 13, 5, 0), -- WEIGHTED_BENT_KNEE_REVERSE_HYPEREXTENSION: gmax es / ham
    ('abs', 13, 6, 1), ('obliques', 13, 6, 0), ('quadriceps', 13, 6, 0), -- HOLLOW_HOLD_AND_ROLL: ra / eo rf
    ('abs', 13, 7, 1), ('obliques', 13, 7, 0), ('quadriceps', 13, 7, 0), -- WEIGHTED_HOLLOW_HOLD_AND_ROLL: ra / eo rf
    ('quadriceps', 13, 8, 1), ('gluteal', 13, 8, 0), -- KICKS: rf vas / gmed
    ('quadriceps', 13, 9, 1), ('gluteal', 13, 9, 0), -- WEIGHTED_KICKS: rf vas / gmed
    ('quadriceps', 13, 10, 1), ('abs', 13, 10, 0), -- KNEE_RAISES: rf / ra
    ('quadriceps', 13, 11, 1), ('abs', 13, 11, 0), -- WEIGHTED_KNEE_RAISES: rf / ra
    ('gluteal', 13, 12, 1), ('lower-back', 13, 12, 1), ('hamstring', 13, 12, 0), -- KNEELING_SUPERMAN: es gmax / ham
    ('gluteal', 13, 13, 1), ('lower-back', 13, 13, 1), ('hamstring', 13, 13, 0), -- WEIGHTED_KNEELING_SUPERMAN: es gmax / ham
    ('trapezius', 13, 14, 1), ('upper-back', 13, 14, 1), ('biceps', 13, 14, 0), ('deltoids', 13, 14, 0), -- LAT_PULL_DOWN_WITH_ROW: ld tm mt rh / pd bb br
    ('gluteal', 13, 15, 1), ('hamstring', 13, 15, 1), ('lower-back', 13, 15, 1), ('deltoids', 13, 15, 0), ('quadriceps', 13, 15, 0), ('trapezius', 13, 15, 0), -- MEDICINE_BALL_DEADLIFT_TO_REACH: es ham gmax / vas ad md ut
    ('trapezius', 13, 16, 1), ('upper-back', 13, 16, 1), ('biceps', 13, 16, 0), ('deltoids', 13, 16, 0), ('gluteal', 13, 16, 0), ('hamstring', 13, 16, 0), -- ONE_ARM_ONE_LEG_ROW: ld tm mt rh / pd bb br gmax ham
    ('trapezius', 13, 17, 1), ('upper-back', 13, 17, 1), ('biceps', 13, 17, 0), ('deltoids', 13, 17, 0), -- ONE_ARM_ROW_WITH_BAND: ld tm mt rh / pd bb br
    ('gluteal', 13, 18, 1), ('quadriceps', 13, 18, 1), ('adductors', 13, 18, 0), ('deltoids', 13, 18, 0), ('hamstring', 13, 18, 0), -- OVERHEAD_LUNGE_WITH_MEDICINE_BALL: vas gmax / add ham ad md
    ('abs', 13, 19, 1), ('obliques', 13, 19, 0), -- PLANK_KNEE_TUCKS: ra / eo
    ('abs', 13, 20, 1), ('obliques', 13, 20, 0), -- WEIGHTED_PLANK_KNEE_TUCKS: ra / eo
    ('gluteal', 13, 21, 1), ('adductors', 13, 21, 0), ('quadriceps', 13, 21, 0), -- SIDE_STEP: gmed / vas add
    ('gluteal', 13, 22, 1), ('adductors', 13, 22, 0), ('quadriceps', 13, 22, 0), -- WEIGHTED_SIDE_STEP: gmed / vas add
    ('gluteal', 13, 23, 1), ('hamstring', 13, 23, 1), ('lower-back', 13, 23, 1), -- SINGLE_LEG_BACK_EXTENSION: es gmax ham
    ('gluteal', 13, 24, 1), ('hamstring', 13, 24, 1), ('lower-back', 13, 24, 1), -- WEIGHTED_SINGLE_LEG_BACK_EXTENSION: es gmax ham
    ('lower-back', 13, 25, 1), ('gluteal', 13, 25, 0), ('hamstring', 13, 25, 0), -- SPINE_EXTENSION: es / gmax ham
    ('lower-back', 13, 26, 1), ('gluteal', 13, 26, 0), ('hamstring', 13, 26, 0), -- WEIGHTED_SPINE_EXTENSION: es / gmax ham
    ('lower-back', 13, 27, 1), ('gluteal', 13, 27, 0), ('hamstring', 13, 27, 0), -- STATIC_BACK_EXTENSION: es / gmax ham
    ('lower-back', 13, 28, 1), ('gluteal', 13, 28, 0), ('hamstring', 13, 28, 0), -- WEIGHTED_STATIC_BACK_EXTENSION: es / gmax ham
    ('lower-back', 13, 29, 1), ('gluteal', 13, 29, 0), ('hamstring', 13, 29, 0), -- SUPERMAN_FROM_FLOOR: es / gmax ham
    ('lower-back', 13, 30, 1), ('gluteal', 13, 30, 0), ('hamstring', 13, 30, 0), -- WEIGHTED_SUPERMAN_FROM_FLOOR: es / gmax ham
    ('lower-back', 13, 31, 1), ('gluteal', 13, 31, 0), ('hamstring', 13, 31, 0), -- SWISS_BALL_BACK_EXTENSION: es / gmax ham
    ('lower-back', 13, 32, 1), ('gluteal', 13, 32, 0), ('hamstring', 13, 32, 0), -- WEIGHTED_SWISS_BALL_BACK_EXTENSION: es / gmax ham
    ('lower-back', 13, 33, 1), ('gluteal', 13, 33, 0), ('hamstring', 13, 33, 0), -- SWISS_BALL_HYPEREXTENSION: es / gmax ham
    ('lower-back', 13, 34, 1), ('gluteal', 13, 34, 0), ('hamstring', 13, 34, 0), -- WEIGHTED_SWISS_BALL_HYPEREXTENSION: es / gmax ham
    ('lower-back', 13, 35, 1), ('gluteal', 13, 35, 0), ('hamstring', 13, 35, 0), -- SWISS_BALL_OPPOSITE_ARM_AND_LEG_LIFT: es / gmax ham
    ('lower-back', 13, 36, 1), ('gluteal', 13, 36, 0), ('hamstring', 13, 36, 0), -- WEIGHTED_SWISS_BALL_OPPOSITE_ARM_AND_LEG_LIFT: es / gmax ham
    ('lower-back', 13, 37, 1), ('gluteal', 13, 37, 0), ('hamstring', 13, 37, 0), -- SUPERMAN_ON_SWISS_BALL: es / gmax ham
    ('gluteal', 13, 65535, 1), ('hamstring', 13, 65535, 1), ('lower-back', 13, 65535, 1); -- generic: es gmax ham

-- LATERAL_RAISE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('upper-back', 14, 0, 1), ('deltoids', 14, 0, 0), -- _45_DEGREE_CABLE_EXTERNAL_ROTATION: inf tmi / pd
    ('deltoids', 14, 1, 1), ('trapezius', 14, 1, 0), -- ALTERNATING_LATERAL_RAISE_WITH_STATIC_HOLD: md ad / ut
    ('chest', 14, 2, 1), ('triceps', 14, 2, 1), ('upper-back', 14, 2, 1), ('biceps', 14, 2, 0), ('deltoids', 14, 2, 0), ('trapezius', 14, 2, 0), -- BAR_MUSCLE_UP: ld tm pms tb / bb br pd mt lt
    ('deltoids', 14, 3, 1), ('trapezius', 14, 3, 1), ('upper-back', 14, 3, 0), -- BENT_OVER_LATERAL_RAISE: pd mt rh / inf tmi
    ('deltoids', 14, 4, 1), ('trapezius', 14, 4, 0), -- CABLE_DIAGONAL_RAISE: md ad / ut
    ('deltoids', 14, 5, 1), ('chest', 14, 5, 0), -- CABLE_FRONT_RAISE: ad / pmc
    ('quadriceps', 14, 6, 1), ('upper-back', 14, 6, 1), ('biceps', 14, 6, 0), ('gluteal', 14, 6, 0), ('hamstring', 14, 6, 0), ('lower-back', 14, 6, 0), ('trapezius', 14, 6, 0), -- CALORIE_ROW: vas ld tm / gmax ham es mt rh bb
    ('deltoids', 14, 7, 1), ('trapezius', 14, 7, 0), -- COMBO_SHOULDER_RAISE: md ad / ut
    ('deltoids', 14, 8, 1), ('trapezius', 14, 8, 0), -- DUMBBELL_DIAGONAL_RAISE: md ad / ut
    ('deltoids', 14, 9, 1), ('trapezius', 14, 9, 0), -- DUMBBELL_V_RAISE: md ad / ut
    ('deltoids', 14, 10, 1), ('chest', 14, 10, 0), -- FRONT_RAISE: ad / pmc
    ('deltoids', 14, 11, 1), ('trapezius', 14, 11, 0), -- LEANING_DUMBBELL_LATERAL_RAISE: md ad / ut
    ('deltoids', 14, 12, 1), ('trapezius', 14, 12, 1), ('upper-back', 14, 12, 0), -- LYING_DUMBBELL_RAISE: pd mt rh / inf tmi
    ('chest', 14, 13, 1), ('triceps', 14, 13, 1), ('upper-back', 14, 13, 1), ('biceps', 14, 13, 0), ('deltoids', 14, 13, 0), ('trapezius', 14, 13, 0), -- MUSCLE_UP: ld tm pms tb / bb br pd mt lt
    ('deltoids', 14, 14, 1), ('trapezius', 14, 14, 0), -- ONE_ARM_CABLE_LATERAL_RAISE: md ad / ut
    ('deltoids', 14, 15, 1), ('trapezius', 14, 15, 1), ('upper-back', 14, 15, 0), -- OVERHAND_GRIP_REAR_LATERAL_RAISE: pd mt rh / inf tmi
    ('deltoids', 14, 16, 1), ('chest', 14, 16, 0), -- PLATE_RAISES: ad / pmc
    ('chest', 14, 17, 1), ('triceps', 14, 17, 1), ('deltoids', 14, 17, 0), -- RING_DIP: pms tb / ad
    ('chest', 14, 18, 1), ('triceps', 14, 18, 1), ('deltoids', 14, 18, 0), -- WEIGHTED_RING_DIP: pms tb / ad
    ('chest', 14, 19, 1), ('triceps', 14, 19, 1), ('upper-back', 14, 19, 1), ('biceps', 14, 19, 0), ('deltoids', 14, 19, 0), ('trapezius', 14, 19, 0), -- RING_MUSCLE_UP: ld tm pms tb / bb br pd mt lt
    ('chest', 14, 20, 1), ('triceps', 14, 20, 1), ('upper-back', 14, 20, 1), ('biceps', 14, 20, 0), ('deltoids', 14, 20, 0), ('trapezius', 14, 20, 0), -- WEIGHTED_RING_MUSCLE_UP: ld tm pms tb / bb br pd mt lt
    ('biceps', 14, 21, 1), ('forearm', 14, 21, 1), ('upper-back', 14, 21, 1), ('deltoids', 14, 21, 0), ('trapezius', 14, 21, 0), -- ROPE_CLIMB: ld tm bb br wf / mt lt pd
    ('biceps', 14, 22, 1), ('forearm', 14, 22, 1), ('upper-back', 14, 22, 1), ('deltoids', 14, 22, 0), ('trapezius', 14, 22, 0), -- WEIGHTED_ROPE_CLIMB: ld tm bb br wf / mt lt pd
    ('deltoids', 14, 23, 1), ('trapezius', 14, 23, 0), -- SCAPTION: md ad / ut
    ('deltoids', 14, 24, 1), ('trapezius', 14, 24, 0), -- SEATED_LATERAL_RAISE: md ad / ut
    ('deltoids', 14, 25, 1), ('trapezius', 14, 25, 1), ('upper-back', 14, 25, 0), -- SEATED_REAR_LATERAL_RAISE: pd mt rh / inf tmi
    ('deltoids', 14, 26, 1), ('trapezius', 14, 26, 0), -- SIDE_LYING_LATERAL_RAISE: md ad / ut
    ('obliques', 14, 27, 1), ('abs', 14, 27, 0), ('deltoids', 14, 27, 0), -- STANDING_LIFT: eo / ra ad md
    ('trapezius', 14, 28, 1), ('upper-back', 14, 28, 1), ('biceps', 14, 28, 0), ('deltoids', 14, 28, 0), -- SUSPENDED_ROW: ld tm mt rh / pd bb br
    ('deltoids', 14, 29, 1), ('trapezius', 14, 29, 1), ('upper-back', 14, 29, 0), -- UNDERHAND_GRIP_REAR_LATERAL_RAISE: pd mt rh / inf tmi
    ('trapezius', 14, 30, 1), ('deltoids', 14, 30, 0), ('obliques', 14, 30, 0), -- WALL_SLIDE: lt ut / md sa
    ('trapezius', 14, 31, 1), ('deltoids', 14, 31, 0), ('obliques', 14, 31, 0), -- WEIGHTED_WALL_SLIDE: lt ut / md sa
    ('deltoids', 14, 34, 1), ('trapezius', 14, 34, 0), -- DUMBBELL_LATERAL_RAISE: md ad / ut
    ('chest', 14, 36, 1), ('triceps', 14, 36, 1), ('deltoids', 14, 36, 0), -- RING_DIP_KIPPING: pms tb / ad
    ('abs', 14, 37, 1), ('deltoids', 14, 37, 1), ('chest', 14, 37, 0), ('trapezius', 14, 37, 0), ('triceps', 14, 37, 0), -- WALL_WALK: ad md ra / tb ut pms
    ('deltoids', 14, 65535, 1), ('trapezius', 14, 65535, 0); -- generic: md ad / ut

-- LEG_CURL
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('hamstring', 15, 0, 1), -- LEG_CURL: ham
    ('hamstring', 15, 1, 1), -- WEIGHTED_LEG_CURL: ham
    ('hamstring', 15, 2, 1), ('lower-back', 15, 2, 1), ('gluteal', 15, 2, 0), -- GOOD_MORNING: ham es / gmax
    ('hamstring', 15, 3, 1), ('lower-back', 15, 3, 1), ('gluteal', 15, 3, 0), -- SEATED_BARBELL_GOOD_MORNING: ham es / gmax
    ('hamstring', 15, 4, 1), ('lower-back', 15, 4, 1), ('gluteal', 15, 4, 0), -- SINGLE_LEG_BARBELL_GOOD_MORNING: ham es / gmax
    ('hamstring', 15, 5, 1), ('gluteal', 15, 5, 0), -- SINGLE_LEG_SLIDING_LEG_CURL: ham / gmax
    ('hamstring', 15, 6, 1), ('gluteal', 15, 6, 0), -- SLIDING_LEG_CURL: ham / gmax
    ('hamstring', 15, 7, 1), ('lower-back', 15, 7, 1), ('gluteal', 15, 7, 0), -- SPLIT_BARBELL_GOOD_MORNING: ham es / gmax
    ('hamstring', 15, 8, 1), ('gluteal', 15, 8, 0), ('lower-back', 15, 8, 0), -- SPLIT_STANCE_EXTENSION: ham / gmax es
    ('hamstring', 15, 9, 1), ('lower-back', 15, 9, 1), ('gluteal', 15, 9, 0), -- STAGGERED_STANCE_GOOD_MORNING: ham es / gmax
    ('gluteal', 15, 10, 1), ('hamstring', 15, 10, 1), -- SWISS_BALL_HIP_RAISE_AND_LEG_CURL: ham gmax
    ('hamstring', 15, 11, 1), ('lower-back', 15, 11, 1), ('gluteal', 15, 11, 0), -- ZERCHER_GOOD_MORNING: ham es / gmax
    ('hamstring', 15, 12, 1), ('lower-back', 15, 12, 1), ('gluteal', 15, 12, 0), -- BAND_GOOD_MORNING: ham es / gmax
    ('hamstring', 15, 13, 1), ('lower-back', 15, 13, 1), ('gluteal', 15, 13, 0), -- BAR_GOOD_MORNING: ham es / gmax
    ('hamstring', 15, 65535, 1); -- generic: ham

-- LEG_RAISE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('abs', 16, 0, 1), ('forearm', 16, 0, 0), ('obliques', 16, 0, 0), ('quadriceps', 16, 0, 0), -- HANGING_KNEE_RAISE: ra / eo rf wf
    ('abs', 16, 1, 1), ('forearm', 16, 1, 0), ('obliques', 16, 1, 0), ('quadriceps', 16, 1, 0), -- HANGING_LEG_RAISE: ra / eo rf wf
    ('abs', 16, 2, 1), ('forearm', 16, 2, 0), ('obliques', 16, 2, 0), ('quadriceps', 16, 2, 0), -- WEIGHTED_HANGING_LEG_RAISE: ra / eo rf wf
    ('abs', 16, 3, 1), ('forearm', 16, 3, 0), ('obliques', 16, 3, 0), ('quadriceps', 16, 3, 0), -- HANGING_SINGLE_LEG_RAISE: ra / eo rf wf
    ('abs', 16, 4, 1), ('forearm', 16, 4, 0), ('obliques', 16, 4, 0), ('quadriceps', 16, 4, 0), -- WEIGHTED_HANGING_SINGLE_LEG_RAISE: ra / eo rf wf
    ('abs', 16, 5, 1), ('obliques', 16, 5, 0), ('quadriceps', 16, 5, 0), -- KETTLEBELL_LEG_RAISES: ra / eo rf
    ('abs', 16, 6, 1), ('obliques', 16, 6, 0), ('quadriceps', 16, 6, 0), -- LEG_LOWERING_DRILL: ra / eo rf
    ('abs', 16, 7, 1), ('obliques', 16, 7, 0), ('quadriceps', 16, 7, 0), -- WEIGHTED_LEG_LOWERING_DRILL: ra / eo rf
    ('abs', 16, 8, 1), ('obliques', 16, 8, 0), ('quadriceps', 16, 8, 0), -- LYING_STRAIGHT_LEG_RAISE: ra / eo rf
    ('abs', 16, 9, 1), ('obliques', 16, 9, 0), ('quadriceps', 16, 9, 0), -- WEIGHTED_LYING_STRAIGHT_LEG_RAISE: ra / eo rf
    ('abs', 16, 10, 1), ('obliques', 16, 10, 1), ('quadriceps', 16, 10, 0), -- MEDICINE_BALL_LEG_DROPS: ra eo / rf
    ('gluteal', 16, 11, 1), ('hamstring', 16, 11, 0), -- QUADRUPED_LEG_RAISE: gmax / ham
    ('gluteal', 16, 12, 1), ('hamstring', 16, 12, 0), -- WEIGHTED_QUADRUPED_LEG_RAISE: gmax / ham
    ('gluteal', 16, 13, 1), ('hamstring', 16, 13, 0), -- REVERSE_LEG_RAISE: gmax / ham
    ('gluteal', 16, 14, 1), ('hamstring', 16, 14, 0), -- WEIGHTED_REVERSE_LEG_RAISE: gmax / ham
    ('gluteal', 16, 15, 1), ('hamstring', 16, 15, 0), -- REVERSE_LEG_RAISE_ON_SWISS_BALL: gmax / ham
    ('gluteal', 16, 16, 1), ('hamstring', 16, 16, 0), -- WEIGHTED_REVERSE_LEG_RAISE_ON_SWISS_BALL: gmax / ham
    ('abs', 16, 17, 1), ('quadriceps', 16, 17, 1), ('obliques', 16, 17, 0), -- SINGLE_LEG_LOWERING_DRILL: ra rf / eo
    ('abs', 16, 18, 1), ('quadriceps', 16, 18, 1), ('obliques', 16, 18, 0), -- WEIGHTED_SINGLE_LEG_LOWERING_DRILL: ra rf / eo
    ('abs', 16, 19, 1), ('forearm', 16, 19, 0), ('obliques', 16, 19, 0), ('quadriceps', 16, 19, 0), -- WEIGHTED_HANGING_KNEE_RAISE: ra / eo rf wf
    ('gluteal', 16, 20, 1), ('quadriceps', 16, 20, 1), ('adductors', 16, 20, 0), ('calves', 16, 20, 0), -- LATERAL_STEPOVER: vas gmed / gmax add gas
    ('gluteal', 16, 21, 1), ('quadriceps', 16, 21, 1), ('adductors', 16, 21, 0), ('calves', 16, 21, 0), -- WEIGHTED_LATERAL_STEPOVER: vas gmed / gmax add gas
    ('abs', 16, 65535, 1), ('obliques', 16, 65535, 0), ('quadriceps', 16, 65535, 0); -- generic: ra / eo rf

-- LUNGE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 17, 0, 1), ('quadriceps', 17, 0, 1), ('adductors', 17, 0, 0), ('deltoids', 17, 0, 0), ('hamstring', 17, 0, 0), ('trapezius', 17, 0, 0), -- OVERHEAD_LUNGE: vas gmax / add ham ad md ut
    ('gluteal', 17, 1, 1), ('quadriceps', 17, 1, 1), ('adductors', 17, 1, 0), ('hamstring', 17, 1, 0), -- LUNGE_MATRIX: vas gmax / add ham
    ('gluteal', 17, 2, 1), ('quadriceps', 17, 2, 1), ('adductors', 17, 2, 0), ('hamstring', 17, 2, 0), -- WEIGHTED_LUNGE_MATRIX: vas gmax / add ham
    ('gluteal', 17, 3, 1), ('quadriceps', 17, 3, 1), ('adductors', 17, 3, 0), ('hamstring', 17, 3, 0), -- ALTERNATING_BARBELL_FORWARD_LUNGE: vas gmax / add ham
    ('gluteal', 17, 4, 1), ('quadriceps', 17, 4, 1), ('adductors', 17, 4, 0), ('hamstring', 17, 4, 0), -- ALTERNATING_DUMBBELL_LUNGE_WITH_REACH: vas gmax / add ham
    ('gluteal', 17, 5, 1), ('quadriceps', 17, 5, 1), ('adductors', 17, 5, 0), ('hamstring', 17, 5, 0), -- BACK_FOOT_ELEVATED_DUMBBELL_SPLIT_SQUAT: vas gmax / add ham
    ('gluteal', 17, 6, 1), ('quadriceps', 17, 6, 1), ('adductors', 17, 6, 0), ('hamstring', 17, 6, 0), -- BARBELL_BOX_LUNGE: vas gmax / add ham
    ('gluteal', 17, 7, 1), ('quadriceps', 17, 7, 1), ('adductors', 17, 7, 0), ('hamstring', 17, 7, 0), -- BARBELL_BULGARIAN_SPLIT_SQUAT: vas gmax / add ham
    ('gluteal', 17, 8, 1), ('quadriceps', 17, 8, 1), ('adductors', 17, 8, 0), ('hamstring', 17, 8, 0), -- BARBELL_CROSSOVER_LUNGE: vas gmax / add ham
    ('gluteal', 17, 9, 1), ('quadriceps', 17, 9, 1), ('adductors', 17, 9, 0), ('hamstring', 17, 9, 0), -- BARBELL_FRONT_SPLIT_SQUAT: vas gmax / add ham
    ('gluteal', 17, 10, 1), ('quadriceps', 17, 10, 1), ('adductors', 17, 10, 0), ('hamstring', 17, 10, 0), -- BARBELL_LUNGE: vas gmax / add ham
    ('gluteal', 17, 11, 1), ('quadriceps', 17, 11, 1), ('adductors', 17, 11, 0), ('hamstring', 17, 11, 0), -- BARBELL_REVERSE_LUNGE: vas gmax / add ham
    ('adductors', 17, 12, 1), ('gluteal', 17, 12, 1), ('quadriceps', 17, 12, 1), ('hamstring', 17, 12, 0), -- BARBELL_SIDE_LUNGE: vas gmax add / ham
    ('gluteal', 17, 13, 1), ('quadriceps', 17, 13, 1), ('adductors', 17, 13, 0), ('hamstring', 17, 13, 0), -- BARBELL_SPLIT_SQUAT: vas gmax / add ham
    ('gluteal', 17, 14, 1), ('quadriceps', 17, 14, 1), ('adductors', 17, 14, 0), ('hamstring', 17, 14, 0), -- CORE_CONTROL_REAR_LUNGE: vas gmax / add ham
    ('gluteal', 17, 15, 1), ('quadriceps', 17, 15, 1), ('adductors', 17, 15, 0), ('hamstring', 17, 15, 0), -- DIAGONAL_LUNGE: vas gmax / add ham
    ('gluteal', 17, 16, 1), ('quadriceps', 17, 16, 1), ('adductors', 17, 16, 0), ('hamstring', 17, 16, 0), -- DROP_LUNGE: vas gmax / add ham
    ('gluteal', 17, 17, 1), ('quadriceps', 17, 17, 1), ('adductors', 17, 17, 0), ('hamstring', 17, 17, 0), -- DUMBBELL_BOX_LUNGE: vas gmax / add ham
    ('gluteal', 17, 18, 1), ('quadriceps', 17, 18, 1), ('adductors', 17, 18, 0), ('hamstring', 17, 18, 0), -- DUMBBELL_BULGARIAN_SPLIT_SQUAT: vas gmax / add ham
    ('gluteal', 17, 19, 1), ('quadriceps', 17, 19, 1), ('adductors', 17, 19, 0), ('hamstring', 17, 19, 0), -- DUMBBELL_CROSSOVER_LUNGE: vas gmax / add ham
    ('gluteal', 17, 20, 1), ('quadriceps', 17, 20, 1), ('adductors', 17, 20, 0), ('hamstring', 17, 20, 0), -- DUMBBELL_DIAGONAL_LUNGE: vas gmax / add ham
    ('gluteal', 17, 21, 1), ('quadriceps', 17, 21, 1), ('adductors', 17, 21, 0), ('hamstring', 17, 21, 0), -- DUMBBELL_LUNGE: vas gmax / add ham
    ('gluteal', 17, 22, 1), ('quadriceps', 17, 22, 1), ('adductors', 17, 22, 0), ('hamstring', 17, 22, 0), ('obliques', 17, 22, 0), -- DUMBBELL_LUNGE_AND_ROTATION: vas gmax / add ham eo
    ('gluteal', 17, 23, 1), ('quadriceps', 17, 23, 1), ('adductors', 17, 23, 0), ('deltoids', 17, 23, 0), ('hamstring', 17, 23, 0), ('trapezius', 17, 23, 0), -- DUMBBELL_OVERHEAD_BULGARIAN_SPLIT_SQUAT: vas gmax / add ham ad md ut
    ('deltoids', 17, 24, 1), ('gluteal', 17, 24, 1), ('quadriceps', 17, 24, 1), ('adductors', 17, 24, 0), ('hamstring', 17, 24, 0), ('trapezius', 17, 24, 0), ('triceps', 17, 24, 0), -- DUMBBELL_REVERSE_LUNGE_TO_HIGH_KNEE_AND_PRESS: vas gmax ad md / add ham tb ut
    ('adductors', 17, 25, 1), ('gluteal', 17, 25, 1), ('quadriceps', 17, 25, 1), ('hamstring', 17, 25, 0), -- DUMBBELL_SIDE_LUNGE: vas gmax add / ham
    ('gluteal', 17, 26, 1), ('quadriceps', 17, 26, 1), ('adductors', 17, 26, 0), ('hamstring', 17, 26, 0), -- ELEVATED_FRONT_FOOT_BARBELL_SPLIT_SQUAT: vas gmax / add ham
    ('gluteal', 17, 27, 1), ('quadriceps', 17, 27, 1), ('adductors', 17, 27, 0), ('hamstring', 17, 27, 0), -- FRONT_FOOT_ELEVATED_DUMBBELL_SPLIT_SQUAT: vas gmax / add ham
    ('gluteal', 17, 28, 1), ('quadriceps', 17, 28, 1), ('adductors', 17, 28, 0), ('biceps', 17, 28, 0), ('hamstring', 17, 28, 0), -- GUNSLINGER_LUNGE: vas gmax / add ham bb br
    ('gluteal', 17, 29, 1), ('quadriceps', 17, 29, 1), ('upper-back', 17, 29, 1), ('adductors', 17, 29, 0), ('biceps', 17, 29, 0), ('deltoids', 17, 29, 0), ('hamstring', 17, 29, 0), ('trapezius', 17, 29, 0), -- LAWNMOWER_LUNGE: vas gmax ld / add ham mt rh pd bb
    ('adductors', 17, 30, 1), ('gluteal', 17, 30, 1), ('quadriceps', 17, 30, 1), ('hamstring', 17, 30, 0), -- LOW_LUNGE_WITH_ISOMETRIC_ADDUCTION: vas gmax add / ham
    ('adductors', 17, 31, 1), ('gluteal', 17, 31, 1), ('quadriceps', 17, 31, 1), ('hamstring', 17, 31, 0), -- LOW_SIDE_TO_SIDE_LUNGE: vas gmax add / ham
    ('gluteal', 17, 32, 1), ('quadriceps', 17, 32, 1), ('adductors', 17, 32, 0), ('hamstring', 17, 32, 0), -- LUNGE: vas gmax / add ham
    ('gluteal', 17, 33, 1), ('quadriceps', 17, 33, 1), ('adductors', 17, 33, 0), ('hamstring', 17, 33, 0), -- WEIGHTED_LUNGE: vas gmax / add ham
    ('gluteal', 17, 34, 1), ('quadriceps', 17, 34, 1), ('adductors', 17, 34, 0), ('hamstring', 17, 34, 0), -- LUNGE_WITH_ARM_REACH: vas gmax / add ham
    ('gluteal', 17, 35, 1), ('quadriceps', 17, 35, 1), ('adductors', 17, 35, 0), ('hamstring', 17, 35, 0), -- LUNGE_WITH_DIAGONAL_REACH: vas gmax / add ham
    ('gluteal', 17, 36, 1), ('quadriceps', 17, 36, 1), ('adductors', 17, 36, 0), ('hamstring', 17, 36, 0), ('obliques', 17, 36, 0), -- LUNGE_WITH_SIDE_BEND: vas gmax / add ham eo
    ('gluteal', 17, 37, 1), ('quadriceps', 17, 37, 1), ('adductors', 17, 37, 0), ('hamstring', 17, 37, 0), -- OFFSET_DUMBBELL_LUNGE: vas gmax / add ham
    ('gluteal', 17, 38, 1), ('quadriceps', 17, 38, 1), ('adductors', 17, 38, 0), ('hamstring', 17, 38, 0), -- OFFSET_DUMBBELL_REVERSE_LUNGE: vas gmax / add ham
    ('gluteal', 17, 39, 1), ('quadriceps', 17, 39, 1), ('adductors', 17, 39, 0), ('deltoids', 17, 39, 0), ('hamstring', 17, 39, 0), ('trapezius', 17, 39, 0), -- OVERHEAD_BULGARIAN_SPLIT_SQUAT: vas gmax / add ham ad md ut
    ('gluteal', 17, 40, 1), ('quadriceps', 17, 40, 1), ('adductors', 17, 40, 0), ('deltoids', 17, 40, 0), ('hamstring', 17, 40, 0), ('trapezius', 17, 40, 0), -- OVERHEAD_DUMBBELL_REVERSE_LUNGE: vas gmax / add ham ad md ut
    ('gluteal', 17, 41, 1), ('quadriceps', 17, 41, 1), ('adductors', 17, 41, 0), ('deltoids', 17, 41, 0), ('hamstring', 17, 41, 0), ('trapezius', 17, 41, 0), -- OVERHEAD_DUMBBELL_SPLIT_SQUAT: vas gmax / add ham ad md ut
    ('gluteal', 17, 42, 1), ('quadriceps', 17, 42, 1), ('adductors', 17, 42, 0), ('hamstring', 17, 42, 0), ('obliques', 17, 42, 0), -- OVERHEAD_LUNGE_WITH_ROTATION: vas gmax / add ham eo
    ('gluteal', 17, 43, 1), ('quadriceps', 17, 43, 1), ('adductors', 17, 43, 0), ('hamstring', 17, 43, 0), -- REVERSE_BARBELL_BOX_LUNGE: vas gmax / add ham
    ('gluteal', 17, 44, 1), ('quadriceps', 17, 44, 1), ('adductors', 17, 44, 0), ('hamstring', 17, 44, 0), -- REVERSE_BOX_LUNGE: vas gmax / add ham
    ('gluteal', 17, 45, 1), ('quadriceps', 17, 45, 1), ('adductors', 17, 45, 0), ('hamstring', 17, 45, 0), -- REVERSE_DUMBBELL_BOX_LUNGE: vas gmax / add ham
    ('gluteal', 17, 46, 1), ('quadriceps', 17, 46, 1), ('adductors', 17, 46, 0), ('hamstring', 17, 46, 0), -- REVERSE_DUMBBELL_CROSSOVER_LUNGE: vas gmax / add ham
    ('gluteal', 17, 47, 1), ('quadriceps', 17, 47, 1), ('adductors', 17, 47, 0), ('hamstring', 17, 47, 0), -- REVERSE_DUMBBELL_DIAGONAL_LUNGE: vas gmax / add ham
    ('gluteal', 17, 48, 1), ('quadriceps', 17, 48, 1), ('adductors', 17, 48, 0), ('hamstring', 17, 48, 0), -- REVERSE_LUNGE_WITH_REACH_BACK: vas gmax / add ham
    ('gluteal', 17, 49, 1), ('quadriceps', 17, 49, 1), ('adductors', 17, 49, 0), ('hamstring', 17, 49, 0), -- WEIGHTED_REVERSE_LUNGE_WITH_REACH_BACK: vas gmax / add ham
    ('gluteal', 17, 50, 1), ('quadriceps', 17, 50, 1), ('adductors', 17, 50, 0), ('hamstring', 17, 50, 0), ('obliques', 17, 50, 0), -- REVERSE_LUNGE_WITH_TWIST_AND_OVERHEAD_REACH: vas gmax / add ham eo
    ('gluteal', 17, 51, 1), ('quadriceps', 17, 51, 1), ('adductors', 17, 51, 0), ('hamstring', 17, 51, 0), ('obliques', 17, 51, 0), -- WEIGHTED_REVERSE_LUNGE_WITH_TWIST_AND_OVERHEAD_REACH: vas gmax / add ham eo
    ('gluteal', 17, 52, 1), ('quadriceps', 17, 52, 1), ('adductors', 17, 52, 0), ('hamstring', 17, 52, 0), -- REVERSE_SLIDING_BOX_LUNGE: vas gmax / add ham
    ('gluteal', 17, 53, 1), ('quadriceps', 17, 53, 1), ('adductors', 17, 53, 0), ('hamstring', 17, 53, 0), -- WEIGHTED_REVERSE_SLIDING_BOX_LUNGE: vas gmax / add ham
    ('gluteal', 17, 54, 1), ('quadriceps', 17, 54, 1), ('adductors', 17, 54, 0), ('hamstring', 17, 54, 0), -- REVERSE_SLIDING_LUNGE: vas gmax / add ham
    ('gluteal', 17, 55, 1), ('quadriceps', 17, 55, 1), ('adductors', 17, 55, 0), ('hamstring', 17, 55, 0), -- WEIGHTED_REVERSE_SLIDING_LUNGE: vas gmax / add ham
    ('gluteal', 17, 56, 1), ('quadriceps', 17, 56, 1), ('adductors', 17, 56, 0), ('hamstring', 17, 56, 0), -- RUNNERS_LUNGE_TO_BALANCE: vas gmax / add ham
    ('gluteal', 17, 57, 1), ('quadriceps', 17, 57, 1), ('adductors', 17, 57, 0), ('hamstring', 17, 57, 0), -- WEIGHTED_RUNNERS_LUNGE_TO_BALANCE: vas gmax / add ham
    ('adductors', 17, 58, 1), ('gluteal', 17, 58, 1), ('quadriceps', 17, 58, 1), ('hamstring', 17, 58, 0), -- SHIFTING_SIDE_LUNGE: vas gmax add / ham
    ('gluteal', 17, 59, 1), ('quadriceps', 17, 59, 1), ('adductors', 17, 59, 0), ('hamstring', 17, 59, 0), -- SIDE_AND_CROSSOVER_LUNGE: vas gmax / add ham
    ('gluteal', 17, 60, 1), ('quadriceps', 17, 60, 1), ('adductors', 17, 60, 0), ('hamstring', 17, 60, 0), -- WEIGHTED_SIDE_AND_CROSSOVER_LUNGE: vas gmax / add ham
    ('adductors', 17, 61, 1), ('gluteal', 17, 61, 1), ('quadriceps', 17, 61, 1), ('hamstring', 17, 61, 0), -- SIDE_LUNGE: vas gmax add / ham
    ('adductors', 17, 62, 1), ('gluteal', 17, 62, 1), ('quadriceps', 17, 62, 1), ('hamstring', 17, 62, 0), -- WEIGHTED_SIDE_LUNGE: vas gmax add / ham
    ('adductors', 17, 63, 1), ('gluteal', 17, 63, 1), ('quadriceps', 17, 63, 1), ('deltoids', 17, 63, 0), ('hamstring', 17, 63, 0), ('trapezius', 17, 63, 0), ('triceps', 17, 63, 0), -- SIDE_LUNGE_AND_PRESS: vas gmax add / ham ad md tb ut
    ('adductors', 17, 64, 1), ('calves', 17, 64, 1), ('gluteal', 17, 64, 1), ('quadriceps', 17, 64, 1), ('hamstring', 17, 64, 0), -- SIDE_LUNGE_JUMP_OFF: vas gmax gas add / ham
    ('adductors', 17, 65, 1), ('gluteal', 17, 65, 1), ('quadriceps', 17, 65, 1), ('hamstring', 17, 65, 0), -- SIDE_LUNGE_SWEEP: vas gmax add / ham
    ('adductors', 17, 66, 1), ('gluteal', 17, 66, 1), ('quadriceps', 17, 66, 1), ('hamstring', 17, 66, 0), -- WEIGHTED_SIDE_LUNGE_SWEEP: vas gmax add / ham
    ('gluteal', 17, 67, 1), ('quadriceps', 17, 67, 1), ('adductors', 17, 67, 0), ('hamstring', 17, 67, 0), -- SIDE_LUNGE_TO_CROSSOVER_TAP: vas gmax / add ham
    ('gluteal', 17, 68, 1), ('quadriceps', 17, 68, 1), ('adductors', 17, 68, 0), ('hamstring', 17, 68, 0), -- WEIGHTED_SIDE_LUNGE_TO_CROSSOVER_TAP: vas gmax / add ham
    ('adductors', 17, 69, 1), ('gluteal', 17, 69, 1), ('quadriceps', 17, 69, 1), ('hamstring', 17, 69, 0), ('obliques', 17, 69, 0), -- SIDE_TO_SIDE_LUNGE_CHOPS: vas gmax add / ham eo
    ('adductors', 17, 70, 1), ('gluteal', 17, 70, 1), ('quadriceps', 17, 70, 1), ('hamstring', 17, 70, 0), ('obliques', 17, 70, 0), -- WEIGHTED_SIDE_TO_SIDE_LUNGE_CHOPS: vas gmax add / ham eo
    ('calves', 17, 71, 1), ('gluteal', 17, 71, 1), ('quadriceps', 17, 71, 1), ('hamstring', 17, 71, 0), -- SIFF_JUMP_LUNGE: vas gmax gas / ham
    ('calves', 17, 72, 1), ('gluteal', 17, 72, 1), ('quadriceps', 17, 72, 1), ('hamstring', 17, 72, 0), -- WEIGHTED_SIFF_JUMP_LUNGE: vas gmax gas / ham
    ('deltoids', 17, 73, 1), ('gluteal', 17, 73, 1), ('quadriceps', 17, 73, 1), ('adductors', 17, 73, 0), ('hamstring', 17, 73, 0), ('trapezius', 17, 73, 0), ('triceps', 17, 73, 0), -- SINGLE_ARM_REVERSE_LUNGE_AND_PRESS: vas gmax ad md / add ham tb ut
    ('adductors', 17, 74, 1), ('gluteal', 17, 74, 1), ('quadriceps', 17, 74, 1), ('hamstring', 17, 74, 0), -- SLIDING_LATERAL_LUNGE: vas gmax add / ham
    ('adductors', 17, 75, 1), ('gluteal', 17, 75, 1), ('quadriceps', 17, 75, 1), ('hamstring', 17, 75, 0), -- WEIGHTED_SLIDING_LATERAL_LUNGE: vas gmax add / ham
    ('gluteal', 17, 76, 1), ('quadriceps', 17, 76, 1), ('adductors', 17, 76, 0), ('hamstring', 17, 76, 0), -- WALKING_BARBELL_LUNGE: vas gmax / add ham
    ('gluteal', 17, 77, 1), ('quadriceps', 17, 77, 1), ('adductors', 17, 77, 0), ('hamstring', 17, 77, 0), -- WALKING_DUMBBELL_LUNGE: vas gmax / add ham
    ('gluteal', 17, 78, 1), ('quadriceps', 17, 78, 1), ('adductors', 17, 78, 0), ('hamstring', 17, 78, 0), -- WALKING_LUNGE: vas gmax / add ham
    ('gluteal', 17, 79, 1), ('quadriceps', 17, 79, 1), ('adductors', 17, 79, 0), ('hamstring', 17, 79, 0), -- WEIGHTED_WALKING_LUNGE: vas gmax / add ham
    ('gluteal', 17, 80, 1), ('quadriceps', 17, 80, 1), ('adductors', 17, 80, 0), ('deltoids', 17, 80, 0), ('hamstring', 17, 80, 0), ('trapezius', 17, 80, 0), -- WIDE_GRIP_OVERHEAD_BARBELL_SPLIT_SQUAT: vas gmax / add ham ad md ut
    ('gluteal', 17, 81, 1), ('quadriceps', 17, 81, 1), ('adductors', 17, 81, 0), ('hamstring', 17, 81, 0), -- ALTERNATING_DUMBBELL_LUNGE: vas gmax / add ham
    ('gluteal', 17, 82, 1), ('quadriceps', 17, 82, 1), ('adductors', 17, 82, 0), ('hamstring', 17, 82, 0), -- DUMBBELL_REVERSE_LUNGE: vas gmax / add ham
    ('gluteal', 17, 83, 1), ('quadriceps', 17, 83, 1), ('adductors', 17, 83, 0), ('deltoids', 17, 83, 0), ('hamstring', 17, 83, 0), ('trapezius', 17, 83, 0), -- OVERHEAD_DUMBBELL_LUNGE: vas gmax / add ham ad md ut
    ('calves', 17, 84, 1), ('gluteal', 17, 84, 1), ('quadriceps', 17, 84, 1), ('hamstring', 17, 84, 0), -- SCISSOR_POWER_SWITCH: vas gmax gas / ham
    ('gluteal', 17, 85, 1), ('quadriceps', 17, 85, 1), ('adductors', 17, 85, 0), ('deltoids', 17, 85, 0), ('hamstring', 17, 85, 0), ('trapezius', 17, 85, 0), -- DUMBBELL_OVERHEAD_WALKING_LUNGE: vas gmax / add ham ad md ut
    ('gluteal', 17, 86, 1), ('quadriceps', 17, 86, 1), ('adductors', 17, 86, 0), ('hamstring', 17, 86, 0), -- CURTSY_LUNGE: vas gmax / add ham
    ('gluteal', 17, 87, 1), ('quadriceps', 17, 87, 1), ('adductors', 17, 87, 0), ('hamstring', 17, 87, 0), -- WEIGHTED_CURTSY_LUNGE: vas gmax / add ham
    ('adductors', 17, 88, 1), ('gluteal', 17, 88, 1), ('quadriceps', 17, 88, 1), ('hamstring', 17, 88, 0), -- WEIGHTED_SHIFTING_SIDE_LUNGE: vas gmax add / ham
    ('adductors', 17, 89, 1), ('gluteal', 17, 89, 1), ('quadriceps', 17, 89, 1), ('deltoids', 17, 89, 0), ('hamstring', 17, 89, 0), ('trapezius', 17, 89, 0), ('triceps', 17, 89, 0), -- WEIGHTED_SIDE_LUNGE_AND_PRESS: vas gmax add / ham ad md tb ut
    ('adductors', 17, 90, 1), ('calves', 17, 90, 1), ('gluteal', 17, 90, 1), ('quadriceps', 17, 90, 1), ('hamstring', 17, 90, 0), -- WEIGHTED_SIDE_LUNGE_JUMP_OFF: vas gmax gas add / ham
    ('gluteal', 17, 91, 1), ('quadriceps', 17, 91, 1), ('adductors', 17, 91, 0), ('deltoids', 17, 91, 0), ('hamstring', 17, 91, 0), ('trapezius', 17, 91, 0), -- RUCK_OVERHEAD_LUNGE: vas gmax / add ham ad md ut
    ('gluteal', 17, 92, 1), ('quadriceps', 17, 92, 1), ('adductors', 17, 92, 0), ('hamstring', 17, 92, 0), -- RUCK_BACK_LUNGE: vas gmax / add ham
    ('gluteal', 17, 65535, 1), ('quadriceps', 17, 65535, 1), ('adductors', 17, 65535, 0), ('hamstring', 17, 65535, 0); -- generic: vas gmax / add ham

-- OLYMPIC_LIFT
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 18, 0, 1), ('quadriceps', 18, 0, 1), ('trapezius', 18, 0, 1), ('calves', 18, 0, 0), ('hamstring', 18, 0, 0), ('lower-back', 18, 0, 0), -- BARBELL_HANG_POWER_CLEAN: vas gmax ut / ham es gas
    ('gluteal', 18, 1, 1), ('quadriceps', 18, 1, 1), ('trapezius', 18, 1, 1), ('calves', 18, 1, 0), ('hamstring', 18, 1, 0), ('lower-back', 18, 1, 0), -- BARBELL_HANG_SQUAT_CLEAN: vas gmax ut / ham es gas
    ('gluteal', 18, 2, 1), ('quadriceps', 18, 2, 1), ('trapezius', 18, 2, 1), ('calves', 18, 2, 0), ('hamstring', 18, 2, 0), ('lower-back', 18, 2, 0), -- BARBELL_POWER_CLEAN: vas gmax ut / ham es gas
    ('gluteal', 18, 3, 1), ('quadriceps', 18, 3, 1), ('trapezius', 18, 3, 1), ('calves', 18, 3, 0), ('deltoids', 18, 3, 0), ('hamstring', 18, 3, 0), ('lower-back', 18, 3, 0), -- BARBELL_POWER_SNATCH: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 4, 1), ('quadriceps', 18, 4, 1), ('trapezius', 18, 4, 1), ('calves', 18, 4, 0), ('hamstring', 18, 4, 0), ('lower-back', 18, 4, 0), -- BARBELL_SQUAT_CLEAN: vas gmax ut / ham es gas
    ('deltoids', 18, 5, 1), ('gluteal', 18, 5, 1), ('quadriceps', 18, 5, 1), ('trapezius', 18, 5, 1), ('calves', 18, 5, 0), ('hamstring', 18, 5, 0), ('lower-back', 18, 5, 0), ('triceps', 18, 5, 0), -- CLEAN_AND_JERK: vas gmax ut ad md / ham es gas tb
    ('gluteal', 18, 6, 1), ('quadriceps', 18, 6, 1), ('trapezius', 18, 6, 1), ('calves', 18, 6, 0), ('deltoids', 18, 6, 0), ('hamstring', 18, 6, 0), ('lower-back', 18, 6, 0), -- BARBELL_HANG_POWER_SNATCH: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 7, 1), ('quadriceps', 18, 7, 1), ('trapezius', 18, 7, 1), ('calves', 18, 7, 0), ('deltoids', 18, 7, 0), ('hamstring', 18, 7, 0), ('lower-back', 18, 7, 0), -- BARBELL_HANG_PULL: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 8, 1), ('quadriceps', 18, 8, 1), ('trapezius', 18, 8, 1), ('calves', 18, 8, 0), ('deltoids', 18, 8, 0), ('hamstring', 18, 8, 0), ('lower-back', 18, 8, 0), -- BARBELL_HIGH_PULL: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 9, 1), ('quadriceps', 18, 9, 1), ('trapezius', 18, 9, 1), ('calves', 18, 9, 0), ('deltoids', 18, 9, 0), ('hamstring', 18, 9, 0), ('lower-back', 18, 9, 0), -- BARBELL_SNATCH: vas gmax ut / ham es gas md ad
    ('deltoids', 18, 10, 1), ('quadriceps', 18, 10, 1), ('calves', 18, 10, 0), ('gluteal', 18, 10, 0), ('trapezius', 18, 10, 0), ('triceps', 18, 10, 0), -- BARBELL_SPLIT_JERK: vas ad md / gmax gas tb ut
    ('gluteal', 18, 11, 1), ('quadriceps', 18, 11, 1), ('trapezius', 18, 11, 1), ('calves', 18, 11, 0), ('hamstring', 18, 11, 0), ('lower-back', 18, 11, 0), -- CLEAN: vas gmax ut / ham es gas
    ('gluteal', 18, 12, 1), ('quadriceps', 18, 12, 1), ('trapezius', 18, 12, 1), ('calves', 18, 12, 0), ('hamstring', 18, 12, 0), ('lower-back', 18, 12, 0), -- DUMBBELL_CLEAN: vas gmax ut / ham es gas
    ('gluteal', 18, 13, 1), ('quadriceps', 18, 13, 1), ('trapezius', 18, 13, 1), ('calves', 18, 13, 0), ('deltoids', 18, 13, 0), ('hamstring', 18, 13, 0), ('lower-back', 18, 13, 0), -- DUMBBELL_HANG_PULL: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 14, 1), ('quadriceps', 18, 14, 1), ('trapezius', 18, 14, 1), ('calves', 18, 14, 0), ('deltoids', 18, 14, 0), ('hamstring', 18, 14, 0), ('lower-back', 18, 14, 0), ('obliques', 18, 14, 0), -- ONE_HAND_DUMBBELL_SPLIT_SNATCH: vas gmax ut / ham es gas md ad eo
    ('deltoids', 18, 15, 1), ('quadriceps', 18, 15, 1), ('calves', 18, 15, 0), ('gluteal', 18, 15, 0), ('trapezius', 18, 15, 0), ('triceps', 18, 15, 0), -- PUSH_JERK: vas ad md / gmax gas tb ut
    ('gluteal', 18, 16, 1), ('quadriceps', 18, 16, 1), ('trapezius', 18, 16, 1), ('calves', 18, 16, 0), ('deltoids', 18, 16, 0), ('hamstring', 18, 16, 0), ('lower-back', 18, 16, 0), ('obliques', 18, 16, 0), -- SINGLE_ARM_DUMBBELL_SNATCH: vas gmax ut / ham es gas md ad eo
    ('gluteal', 18, 17, 1), ('quadriceps', 18, 17, 1), ('trapezius', 18, 17, 1), ('calves', 18, 17, 0), ('deltoids', 18, 17, 0), ('hamstring', 18, 17, 0), ('lower-back', 18, 17, 0), ('obliques', 18, 17, 0), -- SINGLE_ARM_HANG_SNATCH: vas gmax ut / ham es gas md ad eo
    ('gluteal', 18, 18, 1), ('quadriceps', 18, 18, 1), ('trapezius', 18, 18, 1), ('calves', 18, 18, 0), ('deltoids', 18, 18, 0), ('hamstring', 18, 18, 0), ('lower-back', 18, 18, 0), ('obliques', 18, 18, 0), -- SINGLE_ARM_KETTLEBELL_SNATCH: vas gmax ut / ham es gas md ad eo
    ('deltoids', 18, 19, 1), ('quadriceps', 18, 19, 1), ('calves', 18, 19, 0), ('gluteal', 18, 19, 0), ('trapezius', 18, 19, 0), ('triceps', 18, 19, 0), -- SPLIT_JERK: vas ad md / gmax gas tb ut
    ('deltoids', 18, 20, 1), ('gluteal', 18, 20, 1), ('quadriceps', 18, 20, 1), ('trapezius', 18, 20, 1), ('calves', 18, 20, 0), ('hamstring', 18, 20, 0), ('lower-back', 18, 20, 0), ('triceps', 18, 20, 0), -- SQUAT_CLEAN_AND_JERK: vas gmax ut ad md / ham es gas tb
    ('gluteal', 18, 21, 1), ('quadriceps', 18, 21, 1), ('trapezius', 18, 21, 1), ('calves', 18, 21, 0), ('deltoids', 18, 21, 0), ('hamstring', 18, 21, 0), ('lower-back', 18, 21, 0), -- DUMBBELL_HANG_SNATCH: vas gmax ut / ham es gas md ad
    ('deltoids', 18, 22, 1), ('gluteal', 18, 22, 1), ('quadriceps', 18, 22, 1), ('trapezius', 18, 22, 1), ('calves', 18, 22, 0), ('hamstring', 18, 22, 0), ('lower-back', 18, 22, 0), ('triceps', 18, 22, 0), -- DUMBBELL_POWER_CLEAN_AND_JERK: vas gmax ut ad md / ham es gas tb
    ('deltoids', 18, 23, 1), ('gluteal', 18, 23, 1), ('quadriceps', 18, 23, 1), ('trapezius', 18, 23, 1), ('calves', 18, 23, 0), ('hamstring', 18, 23, 0), ('lower-back', 18, 23, 0), ('triceps', 18, 23, 0), -- DUMBBELL_POWER_CLEAN_AND_PUSH_PRESS: vas gmax ut ad md / ham es gas tb
    ('deltoids', 18, 24, 1), ('gluteal', 18, 24, 1), ('quadriceps', 18, 24, 1), ('trapezius', 18, 24, 1), ('calves', 18, 24, 0), ('hamstring', 18, 24, 0), ('lower-back', 18, 24, 0), ('triceps', 18, 24, 0), -- DUMBBELL_POWER_CLEAN_AND_STRICT_PRESS: vas gmax ut ad md / ham es gas tb
    ('gluteal', 18, 25, 1), ('quadriceps', 18, 25, 1), ('trapezius', 18, 25, 1), ('calves', 18, 25, 0), ('deltoids', 18, 25, 0), ('hamstring', 18, 25, 0), ('lower-back', 18, 25, 0), -- DUMBBELL_SNATCH: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 26, 1), ('quadriceps', 18, 26, 1), ('trapezius', 18, 26, 1), ('calves', 18, 26, 0), ('hamstring', 18, 26, 0), ('lower-back', 18, 26, 0), -- MEDICINE_BALL_CLEAN: vas gmax ut / ham es gas
    ('deltoids', 18, 27, 1), ('gluteal', 18, 27, 1), ('quadriceps', 18, 27, 1), ('trapezius', 18, 27, 1), ('calves', 18, 27, 0), ('hamstring', 18, 27, 0), ('lower-back', 18, 27, 0), ('triceps', 18, 27, 0), -- CLEAN_AND_PRESS: vas gmax ut ad md / ham es gas tb
    ('gluteal', 18, 28, 1), ('quadriceps', 18, 28, 1), ('trapezius', 18, 28, 1), ('calves', 18, 28, 0), ('deltoids', 18, 28, 0), ('hamstring', 18, 28, 0), ('lower-back', 18, 28, 0), -- SNATCH: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 29, 1), ('quadriceps', 18, 29, 1), ('trapezius', 18, 29, 1), ('calves', 18, 29, 0), ('hamstring', 18, 29, 0), ('lower-back', 18, 29, 0), -- BARBELL_POWER_CLEAN_BLOCK: vas gmax ut / ham es gas
    ('gluteal', 18, 30, 1), ('quadriceps', 18, 30, 1), ('trapezius', 18, 30, 1), ('calves', 18, 30, 0), ('deltoids', 18, 30, 0), ('hamstring', 18, 30, 0), ('lower-back', 18, 30, 0), -- BARBELL_POWER_SNATCH_BLOCK: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 31, 1), ('quadriceps', 18, 31, 1), ('trapezius', 18, 31, 1), ('calves', 18, 31, 0), ('deltoids', 18, 31, 0), ('hamstring', 18, 31, 0), ('lower-back', 18, 31, 0), -- BARBELL_HIGH_PULL_BLOCK: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 32, 1), ('quadriceps', 18, 32, 1), ('trapezius', 18, 32, 1), ('calves', 18, 32, 0), ('deltoids', 18, 32, 0), ('hamstring', 18, 32, 0), ('lower-back', 18, 32, 0), -- TRAP_BAR_HIGH_PULL: vas gmax ut / ham es gas md ad
    ('gluteal', 18, 65535, 1), ('quadriceps', 18, 65535, 1), ('trapezius', 18, 65535, 1), ('calves', 18, 65535, 0), ('hamstring', 18, 65535, 0), ('lower-back', 18, 65535, 0); -- generic: vas gmax ut / ham es gas

-- PLANK
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('abs', 19, 0, 1), ('obliques', 19, 0, 1), -- _45_DEGREE_PLANK: ra eo
    ('abs', 19, 1, 1), ('obliques', 19, 1, 1), -- WEIGHTED_45_DEGREE_PLANK: ra eo
    ('abs', 19, 2, 1), ('obliques', 19, 2, 1), -- _90_DEGREE_STATIC_HOLD: ra eo
    ('abs', 19, 3, 1), ('obliques', 19, 3, 1), -- WEIGHTED_90_DEGREE_STATIC_HOLD: ra eo
    ('abs', 19, 4, 1), ('obliques', 19, 4, 1), ('deltoids', 19, 4, 0), ('quadriceps', 19, 4, 0), -- BEAR_CRAWL: ra eo / vas ad sa
    ('abs', 19, 5, 1), ('obliques', 19, 5, 1), ('deltoids', 19, 5, 0), ('quadriceps', 19, 5, 0), -- WEIGHTED_BEAR_CRAWL: ra eo / vas ad sa
    ('abs', 19, 6, 1), ('obliques', 19, 6, 1), ('quadriceps', 19, 6, 0), -- CROSS_BODY_MOUNTAIN_CLIMBER: eo ra / rf
    ('abs', 19, 7, 1), ('obliques', 19, 7, 1), ('quadriceps', 19, 7, 0), -- WEIGHTED_CROSS_BODY_MOUNTAIN_CLIMBER: eo ra / rf
    ('abs', 19, 8, 1), ('obliques', 19, 8, 1), -- ELBOW_PLANK_PIKE_JACKS: ra eo
    ('abs', 19, 9, 1), ('obliques', 19, 9, 1), -- WEIGHTED_ELBOW_PLANK_PIKE_JACKS: ra eo
    ('abs', 19, 10, 1), ('obliques', 19, 10, 1), -- ELEVATED_FEET_PLANK: ra eo
    ('abs', 19, 11, 1), ('obliques', 19, 11, 1), -- WEIGHTED_ELEVATED_FEET_PLANK: ra eo
    ('abs', 19, 12, 1), ('obliques', 19, 12, 1), -- ELEVATOR_ABS: ra eo
    ('abs', 19, 13, 1), ('obliques', 19, 13, 1), -- WEIGHTED_ELEVATOR_ABS: ra eo
    ('abs', 19, 14, 1), ('obliques', 19, 14, 1), -- EXTENDED_PLANK: ra eo
    ('abs', 19, 15, 1), ('obliques', 19, 15, 1), -- WEIGHTED_EXTENDED_PLANK: ra eo
    ('abs', 19, 16, 1), ('obliques', 19, 16, 1), -- FULL_PLANK_PASSE_TWIST: eo ra
    ('abs', 19, 17, 1), ('obliques', 19, 17, 1), -- WEIGHTED_FULL_PLANK_PASSE_TWIST: eo ra
    ('abs', 19, 18, 1), ('obliques', 19, 18, 1), -- INCHING_ELBOW_PLANK: ra eo
    ('abs', 19, 19, 1), ('obliques', 19, 19, 1), -- WEIGHTED_INCHING_ELBOW_PLANK: ra eo
    ('abs', 19, 20, 1), ('obliques', 19, 20, 1), ('chest', 19, 20, 0), ('deltoids', 19, 20, 0), ('gluteal', 19, 20, 0), -- INCHWORM_TO_SIDE_PLANK: ra eo / ad pms gmed
    ('abs', 19, 21, 1), ('obliques', 19, 21, 1), ('chest', 19, 21, 0), ('deltoids', 19, 21, 0), ('gluteal', 19, 21, 0), -- WEIGHTED_INCHWORM_TO_SIDE_PLANK: ra eo / ad pms gmed
    ('abs', 19, 22, 1), ('obliques', 19, 22, 1), -- KNEELING_PLANK: ra eo
    ('abs', 19, 23, 1), ('obliques', 19, 23, 1), -- WEIGHTED_KNEELING_PLANK: ra eo
    ('gluteal', 19, 24, 1), ('obliques', 19, 24, 1), ('abs', 19, 24, 0), ('lower-back', 19, 24, 0), -- KNEELING_SIDE_PLANK_WITH_LEG_LIFT: eo gmed / ra ql
    ('gluteal', 19, 25, 1), ('obliques', 19, 25, 1), ('abs', 19, 25, 0), ('lower-back', 19, 25, 0), -- WEIGHTED_KNEELING_SIDE_PLANK_WITH_LEG_LIFT: eo gmed / ra ql
    ('obliques', 19, 26, 1), ('abs', 19, 26, 0), ('lower-back', 19, 26, 0), -- LATERAL_ROLL: eo / ra es
    ('obliques', 19, 27, 1), ('abs', 19, 27, 0), ('lower-back', 19, 27, 0), -- WEIGHTED_LATERAL_ROLL: eo / ra es
    ('gluteal', 19, 28, 1), ('lower-back', 19, 28, 1), ('hamstring', 19, 28, 0), -- LYING_REVERSE_PLANK: gmax es / ham
    ('gluteal', 19, 29, 1), ('lower-back', 19, 29, 1), ('hamstring', 19, 29, 0), -- WEIGHTED_LYING_REVERSE_PLANK: gmax es / ham
    ('abs', 19, 30, 1), ('obliques', 19, 30, 1), ('quadriceps', 19, 30, 0), -- MEDICINE_BALL_MOUNTAIN_CLIMBER: ra eo / rf
    ('abs', 19, 31, 1), ('obliques', 19, 31, 1), ('quadriceps', 19, 31, 0), -- WEIGHTED_MEDICINE_BALL_MOUNTAIN_CLIMBER: ra eo / rf
    ('abs', 19, 32, 1), ('obliques', 19, 32, 1), ('quadriceps', 19, 32, 0), -- MODIFIED_MOUNTAIN_CLIMBER_AND_EXTENSION: ra eo / rf
    ('abs', 19, 33, 1), ('obliques', 19, 33, 1), ('quadriceps', 19, 33, 0), -- WEIGHTED_MODIFIED_MOUNTAIN_CLIMBER_AND_EXTENSION: ra eo / rf
    ('abs', 19, 34, 1), ('obliques', 19, 34, 1), ('quadriceps', 19, 34, 0), -- MOUNTAIN_CLIMBER: ra eo / rf
    ('abs', 19, 35, 1), ('obliques', 19, 35, 1), ('quadriceps', 19, 35, 0), -- WEIGHTED_MOUNTAIN_CLIMBER: ra eo / rf
    ('abs', 19, 36, 1), ('obliques', 19, 36, 1), ('quadriceps', 19, 36, 0), -- MOUNTAIN_CLIMBER_ON_SLIDING_DISCS: ra eo / rf
    ('abs', 19, 37, 1), ('obliques', 19, 37, 1), ('quadriceps', 19, 37, 0), -- WEIGHTED_MOUNTAIN_CLIMBER_ON_SLIDING_DISCS: ra eo / rf
    ('abs', 19, 38, 1), ('obliques', 19, 38, 1), ('quadriceps', 19, 38, 0), -- MOUNTAIN_CLIMBER_WITH_FEET_ON_BOSU_BALL: ra eo / rf
    ('abs', 19, 39, 1), ('obliques', 19, 39, 1), ('quadriceps', 19, 39, 0), -- WEIGHTED_MOUNTAIN_CLIMBER_WITH_FEET_ON_BOSU_BALL: ra eo / rf
    ('abs', 19, 40, 1), ('obliques', 19, 40, 1), ('quadriceps', 19, 40, 0), -- MOUNTAIN_CLIMBER_WITH_HANDS_ON_BENCH: ra eo / rf
    ('abs', 19, 41, 1), ('obliques', 19, 41, 1), ('quadriceps', 19, 41, 0), -- MOUNTAIN_CLIMBER_WITH_HANDS_ON_SWISS_BALL: ra eo / rf
    ('abs', 19, 42, 1), ('obliques', 19, 42, 1), ('quadriceps', 19, 42, 0), -- WEIGHTED_MOUNTAIN_CLIMBER_WITH_HANDS_ON_SWISS_BALL: ra eo / rf
    ('abs', 19, 43, 1), ('obliques', 19, 43, 1), -- PLANK: ra eo
    ('abs', 19, 44, 1), ('obliques', 19, 44, 1), -- PLANK_JACKS_WITH_FEET_ON_SLIDING_DISCS: ra eo
    ('abs', 19, 45, 1), ('obliques', 19, 45, 1), -- WEIGHTED_PLANK_JACKS_WITH_FEET_ON_SLIDING_DISCS: ra eo
    ('abs', 19, 46, 1), ('obliques', 19, 46, 1), ('quadriceps', 19, 46, 0), -- PLANK_KNEE_TWIST: eo ra / rf
    ('abs', 19, 47, 1), ('obliques', 19, 47, 1), ('quadriceps', 19, 47, 0), -- WEIGHTED_PLANK_KNEE_TWIST: eo ra / rf
    ('abs', 19, 48, 1), ('obliques', 19, 48, 1), -- PLANK_PIKE_JUMPS: ra eo
    ('abs', 19, 49, 1), ('obliques', 19, 49, 1), -- WEIGHTED_PLANK_PIKE_JUMPS: ra eo
    ('abs', 19, 50, 1), ('obliques', 19, 50, 1), -- PLANK_PIKES: ra eo
    ('abs', 19, 51, 1), ('obliques', 19, 51, 1), -- WEIGHTED_PLANK_PIKES: ra eo
    ('abs', 19, 52, 1), ('quadriceps', 19, 52, 1), ('deltoids', 19, 52, 0), ('obliques', 19, 52, 0), ('triceps', 19, 52, 0), -- PLANK_TO_STAND_UP: ra vas / eo ad tb
    ('abs', 19, 53, 1), ('quadriceps', 19, 53, 1), ('deltoids', 19, 53, 0), ('obliques', 19, 53, 0), ('triceps', 19, 53, 0), -- WEIGHTED_PLANK_TO_STAND_UP: ra vas / eo ad tb
    ('abs', 19, 54, 1), ('obliques', 19, 54, 1), ('deltoids', 19, 54, 0), -- PLANK_WITH_ARM_RAISE: eo ra / ad
    ('abs', 19, 55, 1), ('obliques', 19, 55, 1), ('deltoids', 19, 55, 0), -- WEIGHTED_PLANK_WITH_ARM_RAISE: eo ra / ad
    ('abs', 19, 56, 1), ('obliques', 19, 56, 1), ('quadriceps', 19, 56, 0), -- PLANK_WITH_KNEE_TO_ELBOW: eo ra / rf
    ('abs', 19, 57, 1), ('obliques', 19, 57, 1), ('quadriceps', 19, 57, 0), -- WEIGHTED_PLANK_WITH_KNEE_TO_ELBOW: eo ra / rf
    ('abs', 19, 58, 1), ('obliques', 19, 58, 1), ('quadriceps', 19, 58, 0), -- PLANK_WITH_OBLIQUE_CRUNCH: eo ra / rf
    ('abs', 19, 59, 1), ('obliques', 19, 59, 1), ('quadriceps', 19, 59, 0), -- WEIGHTED_PLANK_WITH_OBLIQUE_CRUNCH: eo ra / rf
    ('gluteal', 19, 60, 1), ('obliques', 19, 60, 1), ('abs', 19, 60, 0), ('lower-back', 19, 60, 0), -- PLYOMETRIC_SIDE_PLANK: eo gmed / ra ql
    ('gluteal', 19, 61, 1), ('obliques', 19, 61, 1), ('abs', 19, 61, 0), ('lower-back', 19, 61, 0), -- WEIGHTED_PLYOMETRIC_SIDE_PLANK: eo gmed / ra ql
    ('abs', 19, 62, 1), ('obliques', 19, 62, 1), ('gluteal', 19, 62, 0), -- ROLLING_SIDE_PLANK: eo ra / gmed
    ('abs', 19, 63, 1), ('obliques', 19, 63, 1), ('gluteal', 19, 63, 0), -- WEIGHTED_ROLLING_SIDE_PLANK: eo ra / gmed
    ('gluteal', 19, 64, 1), ('obliques', 19, 64, 1), ('abs', 19, 64, 0), ('lower-back', 19, 64, 0), -- SIDE_KICK_PLANK: eo gmed / ra ql
    ('gluteal', 19, 65, 1), ('obliques', 19, 65, 1), ('abs', 19, 65, 0), ('lower-back', 19, 65, 0), -- WEIGHTED_SIDE_KICK_PLANK: eo gmed / ra ql
    ('gluteal', 19, 66, 1), ('obliques', 19, 66, 1), ('abs', 19, 66, 0), ('lower-back', 19, 66, 0), -- SIDE_PLANK: eo gmed / ra ql
    ('gluteal', 19, 67, 1), ('obliques', 19, 67, 1), ('abs', 19, 67, 0), ('lower-back', 19, 67, 0), -- WEIGHTED_SIDE_PLANK: eo gmed / ra ql
    ('gluteal', 19, 68, 1), ('obliques', 19, 68, 1), ('upper-back', 19, 68, 1), ('abs', 19, 68, 0), ('biceps', 19, 68, 0), ('deltoids', 19, 68, 0), ('lower-back', 19, 68, 0), ('trapezius', 19, 68, 0), -- SIDE_PLANK_AND_ROW: eo gmed ld / ra ql mt rh pd bb
    ('gluteal', 19, 69, 1), ('obliques', 19, 69, 1), ('upper-back', 19, 69, 1), ('abs', 19, 69, 0), ('biceps', 19, 69, 0), ('deltoids', 19, 69, 0), ('lower-back', 19, 69, 0), ('trapezius', 19, 69, 0), -- WEIGHTED_SIDE_PLANK_AND_ROW: eo gmed ld / ra ql mt rh pd bb
    ('gluteal', 19, 70, 1), ('obliques', 19, 70, 1), ('abs', 19, 70, 0), ('lower-back', 19, 70, 0), -- SIDE_PLANK_LIFT: eo gmed / ra ql
    ('gluteal', 19, 71, 1), ('obliques', 19, 71, 1), ('abs', 19, 71, 0), ('lower-back', 19, 71, 0), -- WEIGHTED_SIDE_PLANK_LIFT: eo gmed / ra ql
    ('gluteal', 19, 72, 1), ('obliques', 19, 72, 1), ('abs', 19, 72, 0), ('lower-back', 19, 72, 0), -- SIDE_PLANK_WITH_ELBOW_ON_BOSU_BALL: eo gmed / ra ql
    ('gluteal', 19, 73, 1), ('obliques', 19, 73, 1), ('abs', 19, 73, 0), ('lower-back', 19, 73, 0), -- WEIGHTED_SIDE_PLANK_WITH_ELBOW_ON_BOSU_BALL: eo gmed / ra ql
    ('gluteal', 19, 74, 1), ('obliques', 19, 74, 1), ('abs', 19, 74, 0), ('lower-back', 19, 74, 0), -- SIDE_PLANK_WITH_FEET_ON_BENCH: eo gmed / ra ql
    ('gluteal', 19, 75, 1), ('obliques', 19, 75, 1), ('abs', 19, 75, 0), ('lower-back', 19, 75, 0), -- WEIGHTED_SIDE_PLANK_WITH_FEET_ON_BENCH: eo gmed / ra ql
    ('gluteal', 19, 76, 1), ('obliques', 19, 76, 1), ('abs', 19, 76, 0), ('lower-back', 19, 76, 0), -- SIDE_PLANK_WITH_KNEE_CIRCLE: eo gmed / ra ql
    ('gluteal', 19, 77, 1), ('obliques', 19, 77, 1), ('abs', 19, 77, 0), ('lower-back', 19, 77, 0), -- WEIGHTED_SIDE_PLANK_WITH_KNEE_CIRCLE: eo gmed / ra ql
    ('gluteal', 19, 78, 1), ('obliques', 19, 78, 1), ('abs', 19, 78, 0), ('lower-back', 19, 78, 0), -- SIDE_PLANK_WITH_KNEE_TUCK: eo gmed / ra ql
    ('gluteal', 19, 79, 1), ('obliques', 19, 79, 1), ('abs', 19, 79, 0), ('lower-back', 19, 79, 0), -- WEIGHTED_SIDE_PLANK_WITH_KNEE_TUCK: eo gmed / ra ql
    ('gluteal', 19, 80, 1), ('obliques', 19, 80, 1), ('abs', 19, 80, 0), ('lower-back', 19, 80, 0), -- SIDE_PLANK_WITH_LEG_LIFT: eo gmed / ra ql
    ('gluteal', 19, 81, 1), ('obliques', 19, 81, 1), ('abs', 19, 81, 0), ('lower-back', 19, 81, 0), -- WEIGHTED_SIDE_PLANK_WITH_LEG_LIFT: eo gmed / ra ql
    ('abs', 19, 82, 1), ('obliques', 19, 82, 1), ('gluteal', 19, 82, 0), -- SIDE_PLANK_WITH_REACH_UNDER: eo ra / gmed
    ('abs', 19, 83, 1), ('obliques', 19, 83, 1), ('gluteal', 19, 83, 0), -- WEIGHTED_SIDE_PLANK_WITH_REACH_UNDER: eo ra / gmed
    ('abs', 19, 84, 1), ('obliques', 19, 84, 1), ('gluteal', 19, 84, 0), -- SINGLE_LEG_ELEVATED_FEET_PLANK: ra eo / gmax
    ('abs', 19, 85, 1), ('obliques', 19, 85, 1), ('gluteal', 19, 85, 0), -- WEIGHTED_SINGLE_LEG_ELEVATED_FEET_PLANK: ra eo / gmax
    ('abs', 19, 86, 1), ('obliques', 19, 86, 1), ('gluteal', 19, 86, 0), -- SINGLE_LEG_FLEX_AND_EXTEND: ra eo / gmax
    ('abs', 19, 87, 1), ('obliques', 19, 87, 1), ('gluteal', 19, 87, 0), -- WEIGHTED_SINGLE_LEG_FLEX_AND_EXTEND: ra eo / gmax
    ('gluteal', 19, 88, 1), ('obliques', 19, 88, 1), ('abs', 19, 88, 0), ('lower-back', 19, 88, 0), -- SINGLE_LEG_SIDE_PLANK: eo gmed / ra ql
    ('gluteal', 19, 89, 1), ('obliques', 19, 89, 1), ('abs', 19, 89, 0), ('lower-back', 19, 89, 0), -- WEIGHTED_SINGLE_LEG_SIDE_PLANK: eo gmed / ra ql
    ('abs', 19, 90, 1), ('obliques', 19, 90, 1), ('quadriceps', 19, 90, 0), -- SPIDERMAN_PLANK: eo ra / rf
    ('abs', 19, 91, 1), ('obliques', 19, 91, 1), ('quadriceps', 19, 91, 0), -- WEIGHTED_SPIDERMAN_PLANK: eo ra / rf
    ('abs', 19, 92, 1), ('obliques', 19, 92, 1), -- STRAIGHT_ARM_PLANK: ra eo
    ('abs', 19, 93, 1), ('obliques', 19, 93, 1), -- WEIGHTED_STRAIGHT_ARM_PLANK: ra eo
    ('abs', 19, 94, 1), ('obliques', 19, 94, 1), ('deltoids', 19, 94, 0), -- STRAIGHT_ARM_PLANK_WITH_SHOULDER_TOUCH: eo ra / ad
    ('abs', 19, 95, 1), ('obliques', 19, 95, 1), ('deltoids', 19, 95, 0), -- WEIGHTED_STRAIGHT_ARM_PLANK_WITH_SHOULDER_TOUCH: eo ra / ad
    ('abs', 19, 96, 1), ('obliques', 19, 96, 1), -- SWISS_BALL_PLANK: ra eo
    ('abs', 19, 97, 1), ('obliques', 19, 97, 1), -- WEIGHTED_SWISS_BALL_PLANK: ra eo
    ('abs', 19, 98, 1), ('obliques', 19, 98, 1), ('gluteal', 19, 98, 0), -- SWISS_BALL_PLANK_LEG_LIFT: ra eo / gmax
    ('abs', 19, 99, 1), ('obliques', 19, 99, 1), ('gluteal', 19, 99, 0), -- WEIGHTED_SWISS_BALL_PLANK_LEG_LIFT: ra eo / gmax
    ('abs', 19, 100, 1), ('obliques', 19, 100, 1), ('gluteal', 19, 100, 0), -- SWISS_BALL_PLANK_LEG_LIFT_AND_HOLD: ra eo / gmax
    ('abs', 19, 101, 1), ('obliques', 19, 101, 1), -- SWISS_BALL_PLANK_WITH_FEET_ON_BENCH: ra eo
    ('abs', 19, 102, 1), ('obliques', 19, 102, 1), -- WEIGHTED_SWISS_BALL_PLANK_WITH_FEET_ON_BENCH: ra eo
    ('abs', 19, 103, 1), ('obliques', 19, 103, 1), ('quadriceps', 19, 103, 0), -- SWISS_BALL_PRONE_JACKKNIFE: ra eo / rf
    ('abs', 19, 104, 1), ('obliques', 19, 104, 1), ('quadriceps', 19, 104, 0), -- WEIGHTED_SWISS_BALL_PRONE_JACKKNIFE: ra eo / rf
    ('gluteal', 19, 105, 1), ('obliques', 19, 105, 1), ('abs', 19, 105, 0), ('lower-back', 19, 105, 0), -- SWISS_BALL_SIDE_PLANK: eo gmed / ra ql
    ('gluteal', 19, 106, 1), ('obliques', 19, 106, 1), ('abs', 19, 106, 0), ('lower-back', 19, 106, 0), -- WEIGHTED_SWISS_BALL_SIDE_PLANK: eo gmed / ra ql
    ('abs', 19, 107, 1), ('obliques', 19, 107, 1), ('gluteal', 19, 107, 0), -- THREE_WAY_PLANK: eo ra / gmed
    ('abs', 19, 108, 1), ('obliques', 19, 108, 1), ('gluteal', 19, 108, 0), -- WEIGHTED_THREE_WAY_PLANK: eo ra / gmed
    ('abs', 19, 109, 1), ('obliques', 19, 109, 1), ('quadriceps', 19, 109, 0), -- TOWEL_PLANK_AND_KNEE_IN: ra eo / rf
    ('abs', 19, 110, 1), ('obliques', 19, 110, 1), ('quadriceps', 19, 110, 0), -- WEIGHTED_TOWEL_PLANK_AND_KNEE_IN: ra eo / rf
    ('abs', 19, 111, 1), ('obliques', 19, 111, 1), ('gluteal', 19, 111, 0), -- T_STABILIZATION: eo ra / gmed
    ('abs', 19, 112, 1), ('obliques', 19, 112, 1), ('gluteal', 19, 112, 0), -- WEIGHTED_T_STABILIZATION: eo ra / gmed
    ('abs', 19, 113, 1), ('obliques', 19, 113, 1), ('deltoids', 19, 113, 0), ('gluteal', 19, 113, 0), -- TURKISH_GET_UP_TO_SIDE_PLANK: eo ra / ad md gmed
    ('abs', 19, 114, 1), ('obliques', 19, 114, 1), ('deltoids', 19, 114, 0), ('gluteal', 19, 114, 0), -- WEIGHTED_TURKISH_GET_UP_TO_SIDE_PLANK: eo ra / ad md gmed
    ('abs', 19, 115, 1), ('obliques', 19, 115, 1), ('deltoids', 19, 115, 0), -- TWO_POINT_PLANK: eo ra / ad
    ('abs', 19, 116, 1), ('obliques', 19, 116, 1), ('deltoids', 19, 116, 0), -- WEIGHTED_TWO_POINT_PLANK: eo ra / ad
    ('abs', 19, 117, 1), ('obliques', 19, 117, 1), -- WEIGHTED_PLANK: ra eo
    ('abs', 19, 118, 1), ('obliques', 19, 118, 1), ('deltoids', 19, 118, 0), -- WIDE_STANCE_PLANK_WITH_DIAGONAL_ARM_LIFT: eo ra / ad
    ('abs', 19, 119, 1), ('obliques', 19, 119, 1), ('deltoids', 19, 119, 0), -- WEIGHTED_WIDE_STANCE_PLANK_WITH_DIAGONAL_ARM_LIFT: eo ra / ad
    ('abs', 19, 120, 1), ('obliques', 19, 120, 1), ('gluteal', 19, 120, 0), -- WIDE_STANCE_PLANK_WITH_DIAGONAL_LEG_LIFT: ra eo / gmax
    ('abs', 19, 121, 1), ('obliques', 19, 121, 1), ('gluteal', 19, 121, 0), -- WEIGHTED_WIDE_STANCE_PLANK_WITH_DIAGONAL_LEG_LIFT: ra eo / gmax
    ('abs', 19, 122, 1), ('obliques', 19, 122, 1), ('gluteal', 19, 122, 0), -- WIDE_STANCE_PLANK_WITH_LEG_LIFT: ra eo / gmax
    ('abs', 19, 123, 1), ('obliques', 19, 123, 1), ('gluteal', 19, 123, 0), -- WEIGHTED_WIDE_STANCE_PLANK_WITH_LEG_LIFT: ra eo / gmax
    ('abs', 19, 124, 1), ('obliques', 19, 124, 1), ('deltoids', 19, 124, 0), ('gluteal', 19, 124, 0), -- WIDE_STANCE_PLANK_WITH_OPPOSITE_ARM_AND_LEG_LIFT: ra eo / gmax ad
    ('abs', 19, 125, 1), ('obliques', 19, 125, 1), ('quadriceps', 19, 125, 0), -- WEIGHTED_MOUNTAIN_CLIMBER_WITH_HANDS_ON_BENCH: ra eo / rf
    ('abs', 19, 126, 1), ('obliques', 19, 126, 1), ('gluteal', 19, 126, 0), -- WEIGHTED_SWISS_BALL_PLANK_LEG_LIFT_AND_HOLD: ra eo / gmax
    ('abs', 19, 128, 1), ('obliques', 19, 128, 1), -- PLANK_WITH_FEET_ON_SWISS_BALL: ra eo
    ('abs', 19, 129, 1), ('obliques', 19, 129, 1), ('gluteal', 19, 129, 0), -- SIDE_PLANK_TO_PLANK_WITH_REACH_UNDER: eo ra / gmed
    ('abs', 19, 133, 1), ('obliques', 19, 133, 1), ('gluteal', 19, 133, 0), -- PLANK_WITH_LEG_LIFT: ra eo / gmax
    ('abs', 19, 135, 1), ('chest', 19, 135, 1), ('deltoids', 19, 135, 1), ('triceps', 19, 135, 1), ('obliques', 19, 135, 0), -- RING_PLANK_SPRAWLS: ra pms tb ad / eo
    ('abs', 19, 65535, 1), ('obliques', 19, 65535, 1); -- generic: ra eo

-- PLYO
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('calves', 20, 0, 1), ('gluteal', 20, 0, 1), ('quadriceps', 20, 0, 1), ('hamstring', 20, 0, 0), -- ALTERNATING_JUMP_LUNGE: vas gmax gas / ham
    ('calves', 20, 1, 1), ('gluteal', 20, 1, 1), ('quadriceps', 20, 1, 1), ('hamstring', 20, 1, 0), -- WEIGHTED_ALTERNATING_JUMP_LUNGE: vas gmax gas / ham
    ('calves', 20, 2, 1), ('gluteal', 20, 2, 1), ('quadriceps', 20, 2, 1), ('hamstring', 20, 2, 0), -- BARBELL_JUMP_SQUAT: vas gmax gas / ham
    ('calves', 20, 3, 1), ('gluteal', 20, 3, 1), ('quadriceps', 20, 3, 1), ('hamstring', 20, 3, 0), -- BODY_WEIGHT_JUMP_SQUAT: vas gmax gas / ham
    ('calves', 20, 4, 1), ('gluteal', 20, 4, 1), ('quadriceps', 20, 4, 1), ('hamstring', 20, 4, 0), -- WEIGHTED_JUMP_SQUAT: vas gmax gas / ham
    ('abs', 20, 5, 1), ('obliques', 20, 5, 1), ('quadriceps', 20, 5, 0), -- CROSS_KNEE_STRIKE: eo ra / rf
    ('abs', 20, 6, 1), ('obliques', 20, 6, 1), ('quadriceps', 20, 6, 0), -- WEIGHTED_CROSS_KNEE_STRIKE: eo ra / rf
    ('calves', 20, 7, 1), ('gluteal', 20, 7, 1), ('quadriceps', 20, 7, 1), ('hamstring', 20, 7, 0), -- DEPTH_JUMP: vas gmax gas / ham
    ('calves', 20, 8, 1), ('gluteal', 20, 8, 1), ('quadriceps', 20, 8, 1), ('hamstring', 20, 8, 0), -- WEIGHTED_DEPTH_JUMP: vas gmax gas / ham
    ('calves', 20, 9, 1), ('gluteal', 20, 9, 1), ('quadriceps', 20, 9, 1), ('hamstring', 20, 9, 0), -- DUMBBELL_JUMP_SQUAT: vas gmax gas / ham
    ('calves', 20, 10, 1), ('gluteal', 20, 10, 1), ('quadriceps', 20, 10, 1), ('hamstring', 20, 10, 0), -- DUMBBELL_SPLIT_JUMP: vas gmax gas / ham
    ('abs', 20, 11, 1), ('quadriceps', 20, 11, 1), ('obliques', 20, 11, 0), -- FRONT_KNEE_STRIKE: ra rf / eo
    ('abs', 20, 12, 1), ('quadriceps', 20, 12, 1), ('obliques', 20, 12, 0), -- WEIGHTED_FRONT_KNEE_STRIKE: ra rf / eo
    ('calves', 20, 13, 1), ('gluteal', 20, 13, 1), ('quadriceps', 20, 13, 1), ('hamstring', 20, 13, 0), -- HIGH_BOX_JUMP: vas gmax gas / ham
    ('calves', 20, 14, 1), ('gluteal', 20, 14, 1), ('quadriceps', 20, 14, 1), ('hamstring', 20, 14, 0), -- WEIGHTED_HIGH_BOX_JUMP: vas gmax gas / ham
    ('calves', 20, 15, 1), ('gluteal', 20, 15, 1), ('quadriceps', 20, 15, 1), ('hamstring', 20, 15, 0), -- ISOMETRIC_EXPLOSIVE_BODY_WEIGHT_JUMP_SQUAT: vas gmax gas / ham
    ('calves', 20, 16, 1), ('gluteal', 20, 16, 1), ('quadriceps', 20, 16, 1), ('hamstring', 20, 16, 0), -- WEIGHTED_ISOMETRIC_EXPLOSIVE_JUMP_SQUAT: vas gmax gas / ham
    ('calves', 20, 17, 1), ('gluteal', 20, 17, 1), ('quadriceps', 20, 17, 1), ('adductors', 20, 17, 0), ('hamstring', 20, 17, 0), -- LATERAL_LEAP_AND_HOP: vas gmax gas / add ham
    ('calves', 20, 18, 1), ('gluteal', 20, 18, 1), ('quadriceps', 20, 18, 1), ('adductors', 20, 18, 0), ('hamstring', 20, 18, 0), -- WEIGHTED_LATERAL_LEAP_AND_HOP: vas gmax gas / add ham
    ('calves', 20, 19, 1), ('gluteal', 20, 19, 1), ('quadriceps', 20, 19, 1), ('adductors', 20, 19, 0), ('hamstring', 20, 19, 0), -- LATERAL_PLYO_SQUATS: vas gmax gas / add ham
    ('calves', 20, 20, 1), ('gluteal', 20, 20, 1), ('quadriceps', 20, 20, 1), ('adductors', 20, 20, 0), ('hamstring', 20, 20, 0), -- WEIGHTED_LATERAL_PLYO_SQUATS: vas gmax gas / add ham
    ('gluteal', 20, 21, 1), ('quadriceps', 20, 21, 1), ('adductors', 20, 21, 0), -- LATERAL_SLIDE: gmed vas / add
    ('gluteal', 20, 22, 1), ('quadriceps', 20, 22, 1), ('adductors', 20, 22, 0), -- WEIGHTED_LATERAL_SLIDE: gmed vas / add
    ('abs', 20, 23, 1), ('upper-back', 20, 23, 1), ('deltoids', 20, 23, 0), ('triceps', 20, 23, 0), -- MEDICINE_BALL_OVERHEAD_THROWS: ra ld / ad tb
    ('obliques', 20, 24, 1), ('abs', 20, 24, 0), ('deltoids', 20, 24, 0), -- MEDICINE_BALL_SIDE_THROW: eo / ra ad
    ('abs', 20, 25, 1), ('upper-back', 20, 25, 1), ('deltoids', 20, 25, 0), ('obliques', 20, 25, 0), ('triceps', 20, 25, 0), -- MEDICINE_BALL_SLAM: ra ld / tb pd eo
    ('obliques', 20, 26, 1), ('abs', 20, 26, 0), ('deltoids', 20, 26, 0), -- SIDE_TO_SIDE_MEDICINE_BALL_THROWS: eo / ra ad
    ('calves', 20, 27, 1), ('gluteal', 20, 27, 1), ('quadriceps', 20, 27, 1), ('adductors', 20, 27, 0), ('hamstring', 20, 27, 0), -- SIDE_TO_SIDE_SHUFFLE_JUMP: vas gmax gas / add ham
    ('calves', 20, 28, 1), ('gluteal', 20, 28, 1), ('quadriceps', 20, 28, 1), ('adductors', 20, 28, 0), ('hamstring', 20, 28, 0), -- WEIGHTED_SIDE_TO_SIDE_SHUFFLE_JUMP: vas gmax gas / add ham
    ('calves', 20, 29, 1), ('gluteal', 20, 29, 1), ('quadriceps', 20, 29, 1), ('hamstring', 20, 29, 0), -- SQUAT_JUMP_ONTO_BOX: vas gmax gas / ham
    ('calves', 20, 30, 1), ('gluteal', 20, 30, 1), ('quadriceps', 20, 30, 1), ('hamstring', 20, 30, 0), -- WEIGHTED_SQUAT_JUMP_ONTO_BOX: vas gmax gas / ham
    ('calves', 20, 31, 1), ('gluteal', 20, 31, 1), ('quadriceps', 20, 31, 1), ('adductors', 20, 31, 0), ('hamstring', 20, 31, 0), -- SQUAT_JUMPS_IN_AND_OUT: vas gmax gas / add ham
    ('calves', 20, 32, 1), ('gluteal', 20, 32, 1), ('quadriceps', 20, 32, 1), ('adductors', 20, 32, 0), ('hamstring', 20, 32, 0), -- WEIGHTED_SQUAT_JUMPS_IN_AND_OUT: vas gmax gas / add ham
    ('calves', 20, 33, 1), ('gluteal', 20, 33, 1), ('quadriceps', 20, 33, 1), ('hamstring', 20, 33, 0), -- BOX_JUMP: vas gmax gas / ham
    ('calves', 20, 34, 1), ('gluteal', 20, 34, 1), ('quadriceps', 20, 34, 1), ('hamstring', 20, 34, 0), -- BOX_JUMP_OVERS: vas gmax gas / ham
    ('calves', 20, 35, 1), ('gluteal', 20, 35, 1), ('quadriceps', 20, 35, 1), ('hamstring', 20, 35, 0), -- BOX_JUMP_OVERS_OVER_THE_BOX: vas gmax gas / ham
    ('calves', 20, 36, 1), ('gluteal', 20, 36, 1), ('quadriceps', 20, 36, 1), ('hamstring', 20, 36, 0), -- STAR_JUMP_SQUATS: vas gmax gas / ham
    ('calves', 20, 37, 1), ('gluteal', 20, 37, 1), ('quadriceps', 20, 37, 1), ('hamstring', 20, 37, 0), -- JUMP_SQUAT: vas gmax gas / ham
    ('calves', 20, 38, 1), ('gluteal', 20, 38, 1), ('quadriceps', 20, 38, 1), ('hamstring', 20, 38, 0), ('trapezius', 20, 38, 0), -- JUMP_TRAP_BAR: vas gmax gas / ham ut
    ('calves', 20, 39, 1), ('gluteal', 20, 39, 1), ('quadriceps', 20, 39, 1), ('hamstring', 20, 39, 0), -- BARBELL_SPLIT_JUMP: vas gmax gas / ham
    ('calves', 20, 65535, 1), ('gluteal', 20, 65535, 1), ('quadriceps', 20, 65535, 1), ('hamstring', 20, 65535, 0); -- generic: vas gmax gas / ham

-- PULL_UP
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('upper-back', 21, 0, 1), ('biceps', 21, 0, 0), ('deltoids', 21, 0, 0), ('trapezius', 21, 0, 0), -- BANDED_PULL_UPS: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 1, 1), ('biceps', 21, 1, 0), ('deltoids', 21, 1, 0), ('trapezius', 21, 1, 0), -- _30_DEGREE_LAT_PULLDOWN: ld tm / mt lt rh pd bb br
    ('biceps', 21, 2, 1), ('upper-back', 21, 2, 1), ('deltoids', 21, 2, 0), ('trapezius', 21, 2, 0), -- BAND_ASSISTED_CHIN_UP: ld tm bb br / mt lt rh pd
    ('biceps', 21, 3, 1), ('upper-back', 21, 3, 1), ('deltoids', 21, 3, 0), ('trapezius', 21, 3, 0), -- CLOSE_GRIP_CHIN_UP: ld tm bb br / mt lt rh pd
    ('biceps', 21, 4, 1), ('upper-back', 21, 4, 1), ('deltoids', 21, 4, 0), ('trapezius', 21, 4, 0), -- WEIGHTED_CLOSE_GRIP_CHIN_UP: ld tm bb br / mt lt rh pd
    ('upper-back', 21, 5, 1), ('biceps', 21, 5, 0), ('deltoids', 21, 5, 0), ('trapezius', 21, 5, 0), -- CLOSE_GRIP_LAT_PULLDOWN: ld tm / mt lt rh pd bb br
    ('biceps', 21, 6, 1), ('upper-back', 21, 6, 1), ('deltoids', 21, 6, 0), ('trapezius', 21, 6, 0), -- CROSSOVER_CHIN_UP: ld tm bb br / mt lt rh pd
    ('biceps', 21, 7, 1), ('upper-back', 21, 7, 1), ('deltoids', 21, 7, 0), ('trapezius', 21, 7, 0), -- WEIGHTED_CROSSOVER_CHIN_UP: ld tm bb br / mt lt rh pd
    ('chest', 21, 8, 1), ('upper-back', 21, 8, 1), ('triceps', 21, 8, 0), -- EZ_BAR_PULLOVER: pms ld tm / tb
    ('abs', 21, 9, 1), ('obliques', 21, 9, 1), ('forearm', 21, 9, 0), ('quadriceps', 21, 9, 0), -- HANGING_HURDLE: ra eo / rf wf
    ('abs', 21, 10, 1), ('obliques', 21, 10, 1), ('forearm', 21, 10, 0), ('quadriceps', 21, 10, 0), -- WEIGHTED_HANGING_HURDLE: ra eo / rf wf
    ('upper-back', 21, 11, 1), ('biceps', 21, 11, 0), ('deltoids', 21, 11, 0), ('trapezius', 21, 11, 0), -- KNEELING_LAT_PULLDOWN: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 12, 1), ('biceps', 21, 12, 0), ('deltoids', 21, 12, 0), ('trapezius', 21, 12, 0), -- KNEELING_UNDERHAND_GRIP_LAT_PULLDOWN: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 13, 1), ('biceps', 21, 13, 0), ('deltoids', 21, 13, 0), ('trapezius', 21, 13, 0), -- LAT_PULLDOWN: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 14, 1), ('biceps', 21, 14, 0), ('deltoids', 21, 14, 0), ('trapezius', 21, 14, 0), -- MIXED_GRIP_CHIN_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 15, 1), ('biceps', 21, 15, 0), ('deltoids', 21, 15, 0), ('trapezius', 21, 15, 0), -- WEIGHTED_MIXED_GRIP_CHIN_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 16, 1), ('biceps', 21, 16, 0), ('deltoids', 21, 16, 0), ('trapezius', 21, 16, 0), -- MIXED_GRIP_PULL_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 17, 1), ('biceps', 21, 17, 0), ('deltoids', 21, 17, 0), ('trapezius', 21, 17, 0), -- WEIGHTED_MIXED_GRIP_PULL_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 18, 1), ('biceps', 21, 18, 0), ('deltoids', 21, 18, 0), ('trapezius', 21, 18, 0), -- REVERSE_GRIP_PULLDOWN: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 19, 1), ('deltoids', 21, 19, 0), ('triceps', 21, 19, 0), -- STANDING_CABLE_PULLOVER: ld tm / pd tb
    ('upper-back', 21, 20, 1), ('deltoids', 21, 20, 0), ('triceps', 21, 20, 0), -- STRAIGHT_ARM_PULLDOWN: ld tm / pd tb
    ('chest', 21, 21, 1), ('upper-back', 21, 21, 1), ('triceps', 21, 21, 0), -- SWISS_BALL_EZ_BAR_PULLOVER: pms ld tm / tb
    ('forearm', 21, 22, 1), ('upper-back', 21, 22, 1), ('biceps', 21, 22, 0), ('deltoids', 21, 22, 0), ('trapezius', 21, 22, 0), -- TOWEL_PULL_UP: ld tm wf / mt lt rh pd bb br
    ('forearm', 21, 23, 1), ('upper-back', 21, 23, 1), ('biceps', 21, 23, 0), ('deltoids', 21, 23, 0), ('trapezius', 21, 23, 0), -- WEIGHTED_TOWEL_PULL_UP: ld tm wf / mt lt rh pd bb br
    ('upper-back', 21, 24, 1), ('biceps', 21, 24, 0), ('deltoids', 21, 24, 0), ('trapezius', 21, 24, 0), -- WEIGHTED_PULL_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 25, 1), ('biceps', 21, 25, 0), ('deltoids', 21, 25, 0), ('trapezius', 21, 25, 0), -- WIDE_GRIP_LAT_PULLDOWN: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 26, 1), ('biceps', 21, 26, 0), ('deltoids', 21, 26, 0), ('trapezius', 21, 26, 0), -- WIDE_GRIP_PULL_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 27, 1), ('biceps', 21, 27, 0), ('deltoids', 21, 27, 0), ('trapezius', 21, 27, 0), -- WEIGHTED_WIDE_GRIP_PULL_UP: ld tm / mt lt rh pd bb br
    ('quadriceps', 21, 28, 1), ('upper-back', 21, 28, 1), ('biceps', 21, 28, 0), ('chest', 21, 28, 0), ('deltoids', 21, 28, 0), ('gluteal', 21, 28, 0), ('trapezius', 21, 28, 0), ('triceps', 21, 28, 0), -- BURPEE_PULL_UP: ld tm vas / gmax pms ad tb bb mt
    ('quadriceps', 21, 29, 1), ('upper-back', 21, 29, 1), ('biceps', 21, 29, 0), ('chest', 21, 29, 0), ('deltoids', 21, 29, 0), ('gluteal', 21, 29, 0), ('trapezius', 21, 29, 0), ('triceps', 21, 29, 0), -- WEIGHTED_BURPEE_PULL_UP: ld tm vas / gmax pms ad tb bb mt
    ('upper-back', 21, 30, 1), ('biceps', 21, 30, 0), ('calves', 21, 30, 0), ('deltoids', 21, 30, 0), ('quadriceps', 21, 30, 0), ('trapezius', 21, 30, 0), -- JUMPING_PULL_UPS: ld tm / mt rh pd bb vas gas
    ('upper-back', 21, 31, 1), ('biceps', 21, 31, 0), ('calves', 21, 31, 0), ('deltoids', 21, 31, 0), ('quadriceps', 21, 31, 0), ('trapezius', 21, 31, 0), -- WEIGHTED_JUMPING_PULL_UPS: ld tm / mt rh pd bb vas gas
    ('upper-back', 21, 32, 1), ('abs', 21, 32, 0), ('biceps', 21, 32, 0), ('deltoids', 21, 32, 0), ('trapezius', 21, 32, 0), -- KIPPING_PULL_UP: ld tm / mt lt rh pd bb ra
    ('upper-back', 21, 33, 1), ('abs', 21, 33, 0), ('biceps', 21, 33, 0), ('deltoids', 21, 33, 0), ('trapezius', 21, 33, 0), -- WEIGHTED_KIPPING_PULL_UP: ld tm / mt lt rh pd bb ra
    ('abs', 21, 34, 1), ('upper-back', 21, 34, 1), ('biceps', 21, 34, 0), ('deltoids', 21, 34, 0), ('quadriceps', 21, 34, 0), ('trapezius', 21, 34, 0), -- L_PULL_UP: ld tm ra / mt lt rh pd bb rf
    ('abs', 21, 35, 1), ('upper-back', 21, 35, 1), ('biceps', 21, 35, 0), ('deltoids', 21, 35, 0), ('quadriceps', 21, 35, 0), ('trapezius', 21, 35, 0), -- WEIGHTED_L_PULL_UP: ld tm ra / mt lt rh pd bb rf
    ('biceps', 21, 36, 1), ('upper-back', 21, 36, 1), ('deltoids', 21, 36, 0), ('trapezius', 21, 36, 0), -- SUSPENDED_CHIN_UP: ld tm bb br / mt lt rh pd
    ('biceps', 21, 37, 1), ('upper-back', 21, 37, 1), ('deltoids', 21, 37, 0), ('trapezius', 21, 37, 0), -- WEIGHTED_SUSPENDED_CHIN_UP: ld tm bb br / mt lt rh pd
    ('upper-back', 21, 38, 1), ('biceps', 21, 38, 0), ('deltoids', 21, 38, 0), ('trapezius', 21, 38, 0), -- PULL_UP: ld tm / mt lt rh pd bb br
    ('biceps', 21, 39, 1), ('upper-back', 21, 39, 1), ('deltoids', 21, 39, 0), ('trapezius', 21, 39, 0), -- CHIN_UP: ld tm bb br / mt lt rh pd
    ('upper-back', 21, 40, 1), ('biceps', 21, 40, 0), ('deltoids', 21, 40, 0), ('trapezius', 21, 40, 0), -- NEUTRAL_GRIP_CHIN_UP: ld tm / mt lt rh pd bb br
    ('biceps', 21, 41, 1), ('upper-back', 21, 41, 1), ('deltoids', 21, 41, 0), ('trapezius', 21, 41, 0), -- WEIGHTED_CHIN_UP: ld tm bb br / mt lt rh pd
    ('upper-back', 21, 42, 1), ('biceps', 21, 42, 0), ('deltoids', 21, 42, 0), ('trapezius', 21, 42, 0), -- BAND_ASSISTED_PULL_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 43, 1), ('biceps', 21, 43, 0), ('deltoids', 21, 43, 0), ('trapezius', 21, 43, 0), -- NEUTRAL_GRIP_PULL_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 44, 1), ('biceps', 21, 44, 0), ('deltoids', 21, 44, 0), ('trapezius', 21, 44, 0), -- WEIGHTED_NEUTRAL_GRIP_CHIN_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 45, 1), ('biceps', 21, 45, 0), ('deltoids', 21, 45, 0), ('trapezius', 21, 45, 0), -- WEIGHTED_NEUTRAL_GRIP_PULL_UP: ld tm / mt lt rh pd bb br
    ('upper-back', 21, 65535, 1), ('biceps', 21, 65535, 0), ('deltoids', 21, 65535, 0), ('trapezius', 21, 65535, 0); -- generic: ld tm / mt lt rh pd bb br

-- PUSH_UP
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('chest', 22, 0, 1), ('deltoids', 22, 0, 0), ('triceps', 22, 0, 0), -- CHEST_PRESS_WITH_BAND: pms pmc / ad tb
    ('chest', 22, 1, 1), ('deltoids', 22, 1, 0), ('triceps', 22, 1, 0), -- ALTERNATING_STAGGERED_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 2, 1), ('deltoids', 22, 2, 0), ('triceps', 22, 2, 0), -- WEIGHTED_ALTERNATING_STAGGERED_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 3, 1), ('deltoids', 22, 3, 0), ('triceps', 22, 3, 0), -- ALTERNATING_HANDS_MEDICINE_BALL_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 4, 1), ('deltoids', 22, 4, 0), ('triceps', 22, 4, 0), -- WEIGHTED_ALTERNATING_HANDS_MEDICINE_BALL_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 5, 1), ('abs', 22, 5, 0), ('deltoids', 22, 5, 0), ('triceps', 22, 5, 0), -- BOSU_BALL_PUSH_UP: pms pmc / ad tb ra
    ('chest', 22, 6, 1), ('abs', 22, 6, 0), ('deltoids', 22, 6, 0), ('triceps', 22, 6, 0), -- WEIGHTED_BOSU_BALL_PUSH_UP: pms pmc / ad tb ra
    ('chest', 22, 7, 1), ('deltoids', 22, 7, 0), ('triceps', 22, 7, 0), -- CLAPPING_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 8, 1), ('deltoids', 22, 8, 0), ('triceps', 22, 8, 0), -- WEIGHTED_CLAPPING_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 9, 1), ('triceps', 22, 9, 1), ('deltoids', 22, 9, 0), -- CLOSE_GRIP_MEDICINE_BALL_PUSH_UP: pms tb / ad
    ('chest', 22, 10, 1), ('triceps', 22, 10, 1), ('deltoids', 22, 10, 0), -- WEIGHTED_CLOSE_GRIP_MEDICINE_BALL_PUSH_UP: pms tb / ad
    ('chest', 22, 11, 1), ('triceps', 22, 11, 1), ('deltoids', 22, 11, 0), -- CLOSE_HANDS_PUSH_UP: pms tb / ad
    ('chest', 22, 12, 1), ('triceps', 22, 12, 1), ('deltoids', 22, 12, 0), -- WEIGHTED_CLOSE_HANDS_PUSH_UP: pms tb / ad
    ('chest', 22, 13, 1), ('deltoids', 22, 13, 0), ('triceps', 22, 13, 0), -- DECLINE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 14, 1), ('deltoids', 22, 14, 0), ('triceps', 22, 14, 0), -- WEIGHTED_DECLINE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 15, 1), ('triceps', 22, 15, 1), ('deltoids', 22, 15, 0), -- DIAMOND_PUSH_UP: pms tb / ad
    ('chest', 22, 16, 1), ('triceps', 22, 16, 1), ('deltoids', 22, 16, 0), -- WEIGHTED_DIAMOND_PUSH_UP: pms tb / ad
    ('chest', 22, 17, 1), ('deltoids', 22, 17, 0), ('triceps', 22, 17, 0), -- EXPLOSIVE_CROSSOVER_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 18, 1), ('deltoids', 22, 18, 0), ('triceps', 22, 18, 0), -- WEIGHTED_EXPLOSIVE_CROSSOVER_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 19, 1), ('deltoids', 22, 19, 0), ('triceps', 22, 19, 0), -- EXPLOSIVE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 20, 1), ('deltoids', 22, 20, 0), ('triceps', 22, 20, 0), -- WEIGHTED_EXPLOSIVE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 21, 1), ('deltoids', 22, 21, 0), ('triceps', 22, 21, 0), -- FEET_ELEVATED_SIDE_TO_SIDE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 22, 1), ('deltoids', 22, 22, 0), ('triceps', 22, 22, 0), -- WEIGHTED_FEET_ELEVATED_SIDE_TO_SIDE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 23, 1), ('deltoids', 22, 23, 0), ('triceps', 22, 23, 0), -- HAND_RELEASE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 24, 1), ('deltoids', 22, 24, 0), ('triceps', 22, 24, 0), -- WEIGHTED_HAND_RELEASE_PUSH_UP: pms pmc / ad tb
    ('deltoids', 22, 25, 1), ('triceps', 22, 25, 1), ('chest', 22, 25, 0), ('trapezius', 22, 25, 0), -- HANDSTAND_PUSH_UP: ad md tb / ut pmc
    ('deltoids', 22, 26, 1), ('triceps', 22, 26, 1), ('chest', 22, 26, 0), ('trapezius', 22, 26, 0), -- WEIGHTED_HANDSTAND_PUSH_UP: ad md tb / ut pmc
    ('chest', 22, 27, 1), ('deltoids', 22, 27, 0), ('triceps', 22, 27, 0), -- INCLINE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 28, 1), ('deltoids', 22, 28, 0), ('triceps', 22, 28, 0), -- WEIGHTED_INCLINE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 29, 1), ('deltoids', 22, 29, 0), ('triceps', 22, 29, 0), -- ISOMETRIC_EXPLOSIVE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 30, 1), ('deltoids', 22, 30, 0), ('triceps', 22, 30, 0), -- WEIGHTED_ISOMETRIC_EXPLOSIVE_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 31, 1), ('deltoids', 22, 31, 1), ('triceps', 22, 31, 0), -- JUDO_PUSH_UP: pms pmc ad / tb
    ('chest', 22, 32, 1), ('deltoids', 22, 32, 1), ('triceps', 22, 32, 0), -- WEIGHTED_JUDO_PUSH_UP: pms pmc ad / tb
    ('chest', 22, 33, 1), ('deltoids', 22, 33, 0), ('triceps', 22, 33, 0), -- KNEELING_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 34, 1), ('deltoids', 22, 34, 0), ('triceps', 22, 34, 0), -- WEIGHTED_KNEELING_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 35, 1), ('deltoids', 22, 35, 0), ('triceps', 22, 35, 0), -- MEDICINE_BALL_CHEST_PASS: pms pmc / ad tb
    ('chest', 22, 36, 1), ('triceps', 22, 36, 1), ('deltoids', 22, 36, 0), -- MEDICINE_BALL_PUSH_UP: pms tb / ad
    ('chest', 22, 37, 1), ('triceps', 22, 37, 1), ('deltoids', 22, 37, 0), -- WEIGHTED_MEDICINE_BALL_PUSH_UP: pms tb / ad
    ('chest', 22, 38, 1), ('abs', 22, 38, 0), ('deltoids', 22, 38, 0), ('obliques', 22, 38, 0), ('triceps', 22, 38, 0), -- ONE_ARM_PUSH_UP: pms pmc / ad tb ra eo
    ('chest', 22, 39, 1), ('abs', 22, 39, 0), ('deltoids', 22, 39, 0), ('obliques', 22, 39, 0), ('triceps', 22, 39, 0), -- WEIGHTED_ONE_ARM_PUSH_UP: pms pmc / ad tb ra eo
    ('chest', 22, 40, 1), ('deltoids', 22, 40, 0), ('triceps', 22, 40, 0), -- WEIGHTED_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 41, 1), ('upper-back', 22, 41, 1), ('abs', 22, 41, 0), ('biceps', 22, 41, 0), ('deltoids', 22, 41, 0), ('trapezius', 22, 41, 0), ('triceps', 22, 41, 0), -- PUSH_UP_AND_ROW: pms ld / tb ad ra mt rh pd bb
    ('chest', 22, 42, 1), ('upper-back', 22, 42, 1), ('abs', 22, 42, 0), ('biceps', 22, 42, 0), ('deltoids', 22, 42, 0), ('trapezius', 22, 42, 0), ('triceps', 22, 42, 0), -- WEIGHTED_PUSH_UP_AND_ROW: pms ld / tb ad ra mt rh pd bb
    ('chest', 22, 43, 1), ('deltoids', 22, 43, 0), ('obliques', 22, 43, 0), ('triceps', 22, 43, 0), -- PUSH_UP_PLUS: pms pmc / ad tb sa
    ('chest', 22, 44, 1), ('deltoids', 22, 44, 0), ('obliques', 22, 44, 0), ('triceps', 22, 44, 0), -- WEIGHTED_PUSH_UP_PLUS: pms pmc / ad tb sa
    ('chest', 22, 45, 1), ('abs', 22, 45, 0), ('deltoids', 22, 45, 0), ('triceps', 22, 45, 0), -- PUSH_UP_WITH_FEET_ON_SWISS_BALL: pms pmc / ad tb ra
    ('chest', 22, 46, 1), ('abs', 22, 46, 0), ('deltoids', 22, 46, 0), ('triceps', 22, 46, 0), -- WEIGHTED_PUSH_UP_WITH_FEET_ON_SWISS_BALL: pms pmc / ad tb ra
    ('chest', 22, 47, 1), ('deltoids', 22, 47, 0), ('triceps', 22, 47, 0), -- PUSH_UP_WITH_ONE_HAND_ON_MEDICINE_BALL: pms pmc / ad tb
    ('chest', 22, 48, 1), ('deltoids', 22, 48, 0), ('triceps', 22, 48, 0), -- WEIGHTED_PUSH_UP_WITH_ONE_HAND_ON_MEDICINE_BALL: pms pmc / ad tb
    ('deltoids', 22, 49, 1), ('chest', 22, 49, 0), ('trapezius', 22, 49, 0), ('triceps', 22, 49, 0), -- SHOULDER_PUSH_UP: ad md / pmc tb ut
    ('deltoids', 22, 50, 1), ('chest', 22, 50, 0), ('trapezius', 22, 50, 0), ('triceps', 22, 50, 0), -- WEIGHTED_SHOULDER_PUSH_UP: ad md / pmc tb ut
    ('chest', 22, 51, 1), ('abs', 22, 51, 0), ('deltoids', 22, 51, 0), ('obliques', 22, 51, 0), ('triceps', 22, 51, 0), -- SINGLE_ARM_MEDICINE_BALL_PUSH_UP: pms pmc / ad tb ra eo
    ('chest', 22, 52, 1), ('abs', 22, 52, 0), ('deltoids', 22, 52, 0), ('obliques', 22, 52, 0), ('triceps', 22, 52, 0), -- WEIGHTED_SINGLE_ARM_MEDICINE_BALL_PUSH_UP: pms pmc / ad tb ra eo
    ('chest', 22, 53, 1), ('deltoids', 22, 53, 0), ('obliques', 22, 53, 0), ('triceps', 22, 53, 0), -- SPIDERMAN_PUSH_UP: pms pmc / ad tb eo
    ('chest', 22, 54, 1), ('deltoids', 22, 54, 0), ('obliques', 22, 54, 0), ('triceps', 22, 54, 0), -- WEIGHTED_SPIDERMAN_PUSH_UP: pms pmc / ad tb eo
    ('chest', 22, 55, 1), ('deltoids', 22, 55, 0), ('triceps', 22, 55, 0), -- STACKED_FEET_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 56, 1), ('deltoids', 22, 56, 0), ('triceps', 22, 56, 0), -- WEIGHTED_STACKED_FEET_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 57, 1), ('deltoids', 22, 57, 0), ('triceps', 22, 57, 0), -- STAGGERED_HANDS_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 58, 1), ('deltoids', 22, 58, 0), ('triceps', 22, 58, 0), -- WEIGHTED_STAGGERED_HANDS_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 59, 1), ('abs', 22, 59, 0), ('deltoids', 22, 59, 0), ('triceps', 22, 59, 0), -- SUSPENDED_PUSH_UP: pms pmc / ad tb ra
    ('chest', 22, 60, 1), ('abs', 22, 60, 0), ('deltoids', 22, 60, 0), ('triceps', 22, 60, 0), -- WEIGHTED_SUSPENDED_PUSH_UP: pms pmc / ad tb ra
    ('chest', 22, 61, 1), ('abs', 22, 61, 0), ('deltoids', 22, 61, 0), ('triceps', 22, 61, 0), -- SWISS_BALL_PUSH_UP: pms pmc / ad tb ra
    ('chest', 22, 62, 1), ('abs', 22, 62, 0), ('deltoids', 22, 62, 0), ('triceps', 22, 62, 0), -- WEIGHTED_SWISS_BALL_PUSH_UP: pms pmc / ad tb ra
    ('chest', 22, 63, 1), ('abs', 22, 63, 0), ('deltoids', 22, 63, 0), ('obliques', 22, 63, 0), ('triceps', 22, 63, 0), -- SWISS_BALL_PUSH_UP_PLUS: pms pmc / ad tb ra sa
    ('chest', 22, 64, 1), ('abs', 22, 64, 0), ('deltoids', 22, 64, 0), ('obliques', 22, 64, 0), ('triceps', 22, 64, 0), -- WEIGHTED_SWISS_BALL_PUSH_UP_PLUS: pms pmc / ad tb ra sa
    ('chest', 22, 65, 1), ('deltoids', 22, 65, 0), ('obliques', 22, 65, 0), ('triceps', 22, 65, 0), -- T_PUSH_UP: pms pmc / ad tb eo
    ('chest', 22, 66, 1), ('deltoids', 22, 66, 0), ('obliques', 22, 66, 0), ('triceps', 22, 66, 0), -- WEIGHTED_T_PUSH_UP: pms pmc / ad tb eo
    ('chest', 22, 67, 1), ('deltoids', 22, 67, 0), ('triceps', 22, 67, 0), -- TRIPLE_STOP_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 68, 1), ('deltoids', 22, 68, 0), ('triceps', 22, 68, 0), -- WEIGHTED_TRIPLE_STOP_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 69, 1), ('deltoids', 22, 69, 0), ('triceps', 22, 69, 0), -- WIDE_HANDS_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 70, 1), ('deltoids', 22, 70, 0), ('triceps', 22, 70, 0), -- WEIGHTED_WIDE_HANDS_PUSH_UP: pms pmc / ad tb
    ('deltoids', 22, 71, 1), ('triceps', 22, 71, 1), ('chest', 22, 71, 0), ('trapezius', 22, 71, 0), -- PARALLETTE_HANDSTAND_PUSH_UP: ad md tb / ut pmc
    ('deltoids', 22, 72, 1), ('triceps', 22, 72, 1), ('chest', 22, 72, 0), ('trapezius', 22, 72, 0), -- WEIGHTED_PARALLETTE_HANDSTAND_PUSH_UP: ad md tb / ut pmc
    ('deltoids', 22, 73, 1), ('triceps', 22, 73, 1), ('chest', 22, 73, 0), ('trapezius', 22, 73, 0), -- RING_HANDSTAND_PUSH_UP: ad md tb / ut pmc
    ('deltoids', 22, 74, 1), ('triceps', 22, 74, 1), ('chest', 22, 74, 0), ('trapezius', 22, 74, 0), -- WEIGHTED_RING_HANDSTAND_PUSH_UP: ad md tb / ut pmc
    ('chest', 22, 75, 1), ('abs', 22, 75, 0), ('deltoids', 22, 75, 0), ('triceps', 22, 75, 0), -- RING_PUSH_UP: pms pmc / ad tb ra
    ('chest', 22, 76, 1), ('abs', 22, 76, 0), ('deltoids', 22, 76, 0), ('triceps', 22, 76, 0), -- WEIGHTED_RING_PUSH_UP: pms pmc / ad tb ra
    ('chest', 22, 77, 1), ('deltoids', 22, 77, 0), ('triceps', 22, 77, 0), -- PUSH_UP: pms pmc / ad tb
    ('chest', 22, 79, 1), ('deltoids', 22, 79, 0), ('triceps', 22, 79, 0), -- DYNAMIC_PUSH_UP: pms pmc / ad tb
    ('deltoids', 22, 80, 1), ('triceps', 22, 80, 1), ('chest', 22, 80, 0), ('trapezius', 22, 80, 0), -- KIPPING_HANDSTAND_PUSH_UP: ad md tb / ut pmc
    ('chest', 22, 81, 1), ('abs', 22, 81, 0), ('deltoids', 22, 81, 0), ('triceps', 22, 81, 0), -- SHOULDER_TAPPING_PUSH_UP: pms pmc / ad tb ra
    ('chest', 22, 82, 1), ('biceps', 22, 82, 0), ('deltoids', 22, 82, 0), ('triceps', 22, 82, 0), -- BICEPS_PUSH_UP: pms pmc / ad tb bb
    ('chest', 22, 83, 1), ('deltoids', 22, 83, 1), ('triceps', 22, 83, 0), -- HINDU_PUSH_UP: pms pmc ad / tb
    ('deltoids', 22, 84, 1), ('chest', 22, 84, 0), ('trapezius', 22, 84, 0), ('triceps', 22, 84, 0), -- PIKE_PUSH_UP: ad md / pmc tb ut
    ('chest', 22, 85, 1), ('deltoids', 22, 85, 0), ('triceps', 22, 85, 0), -- WIDE_GRIP_PUSH_UP: pms pmc / ad tb
    ('chest', 22, 86, 1), ('biceps', 22, 86, 0), ('deltoids', 22, 86, 0), ('triceps', 22, 86, 0), -- WEIGHTED_BICEPS_PUSH_UP: pms pmc / ad tb bb
    ('chest', 22, 87, 1), ('deltoids', 22, 87, 1), ('triceps', 22, 87, 0), -- WEIGHTED_HINDU_PUSH_UP: pms pmc ad / tb
    ('deltoids', 22, 88, 1), ('chest', 22, 88, 0), ('trapezius', 22, 88, 0), ('triceps', 22, 88, 0), -- WEIGHTED_PIKE_PUSH_UP: ad md / pmc tb ut
    ('deltoids', 22, 89, 1), ('triceps', 22, 89, 1), ('chest', 22, 89, 0), ('trapezius', 22, 89, 0), -- KIPPING_PARALLETTE_HANDSTAND_PUSH_UP: ad md tb / ut pmc
    ('chest', 22, 65535, 1), ('deltoids', 22, 65535, 0), ('triceps', 22, 65535, 0); -- generic: pms pmc / ad tb

-- ROW
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 23, 0, 1), ('hamstring', 23, 0, 1), ('upper-back', 23, 0, 1), ('biceps', 23, 0, 0), ('deltoids', 23, 0, 0), ('lower-back', 23, 0, 0), ('trapezius', 23, 0, 0), -- BARBELL_STRAIGHT_LEG_DEADLIFT_TO_ROW: ham gmax ld / es mt rh pd bb
    ('trapezius', 23, 1, 1), ('upper-back', 23, 1, 1), ('biceps', 23, 1, 0), ('deltoids', 23, 1, 0), -- CABLE_ROW_STANDING: ld tm mt rh / pd bb br
    ('trapezius', 23, 2, 1), ('upper-back', 23, 2, 1), ('biceps', 23, 2, 0), ('deltoids', 23, 2, 0), -- DUMBBELL_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 3, 1), ('upper-back', 23, 3, 1), ('biceps', 23, 3, 0), ('deltoids', 23, 3, 0), -- ELEVATED_FEET_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 4, 1), ('upper-back', 23, 4, 1), ('biceps', 23, 4, 0), ('deltoids', 23, 4, 0), -- WEIGHTED_ELEVATED_FEET_INVERTED_ROW: ld tm mt rh / pd bb br
    ('deltoids', 23, 5, 1), ('trapezius', 23, 5, 1), ('upper-back', 23, 5, 0), -- FACE_PULL: pd mt lt rh / inf tmi
    ('deltoids', 23, 6, 1), ('trapezius', 23, 6, 1), ('upper-back', 23, 6, 0), -- FACE_PULL_WITH_EXTERNAL_ROTATION: pd mt lt rh / inf tmi
    ('trapezius', 23, 7, 1), ('upper-back', 23, 7, 1), ('biceps', 23, 7, 0), ('deltoids', 23, 7, 0), -- INVERTED_ROW_WITH_FEET_ON_SWISS_BALL: ld tm mt rh / pd bb br
    ('trapezius', 23, 8, 1), ('upper-back', 23, 8, 1), ('biceps', 23, 8, 0), ('deltoids', 23, 8, 0), -- WEIGHTED_INVERTED_ROW_WITH_FEET_ON_SWISS_BALL: ld tm mt rh / pd bb br
    ('trapezius', 23, 9, 1), ('upper-back', 23, 9, 1), ('biceps', 23, 9, 0), ('deltoids', 23, 9, 0), -- KETTLEBELL_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 10, 1), ('upper-back', 23, 10, 1), ('biceps', 23, 10, 0), ('deltoids', 23, 10, 0), -- MODIFIED_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 11, 1), ('upper-back', 23, 11, 1), ('biceps', 23, 11, 0), ('deltoids', 23, 11, 0), -- WEIGHTED_MODIFIED_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 12, 1), ('upper-back', 23, 12, 1), ('biceps', 23, 12, 0), ('deltoids', 23, 12, 0), -- NEUTRAL_GRIP_ALTERNATING_DUMBBELL_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 13, 1), ('upper-back', 23, 13, 1), ('biceps', 23, 13, 0), ('deltoids', 23, 13, 0), ('lower-back', 23, 13, 0), -- ONE_ARM_BENT_OVER_ROW: ld tm mt rh / pd bb br es
    ('trapezius', 23, 14, 1), ('upper-back', 23, 14, 1), ('biceps', 23, 14, 0), ('deltoids', 23, 14, 0), ('gluteal', 23, 14, 0), ('hamstring', 23, 14, 0), -- ONE_LEGGED_DUMBBELL_ROW: ld tm mt rh / pd bb br gmax ham
    ('abs', 23, 15, 1), ('obliques', 23, 15, 1), ('upper-back', 23, 15, 1), ('biceps', 23, 15, 0), ('deltoids', 23, 15, 0), ('trapezius', 23, 15, 0), -- RENEGADE_ROW: ld tm ra eo / mt rh pd bb
    ('trapezius', 23, 16, 1), ('upper-back', 23, 16, 1), ('biceps', 23, 16, 0), ('deltoids', 23, 16, 0), ('lower-back', 23, 16, 0), -- REVERSE_GRIP_BARBELL_ROW: ld tm mt rh / pd bb br es
    ('trapezius', 23, 17, 1), ('upper-back', 23, 17, 1), ('biceps', 23, 17, 0), ('deltoids', 23, 17, 0), -- ROPE_HANDLE_CABLE_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 18, 1), ('upper-back', 23, 18, 1), ('biceps', 23, 18, 0), ('deltoids', 23, 18, 0), -- SEATED_CABLE_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 19, 1), ('upper-back', 23, 19, 1), ('biceps', 23, 19, 0), ('deltoids', 23, 19, 0), -- SEATED_DUMBBELL_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 20, 1), ('upper-back', 23, 20, 1), ('biceps', 23, 20, 0), ('deltoids', 23, 20, 0), -- SINGLE_ARM_CABLE_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 21, 1), ('upper-back', 23, 21, 1), ('biceps', 23, 21, 0), ('deltoids', 23, 21, 0), ('obliques', 23, 21, 0), -- SINGLE_ARM_CABLE_ROW_AND_ROTATION: ld tm mt rh / pd bb br eo
    ('trapezius', 23, 22, 1), ('upper-back', 23, 22, 1), ('biceps', 23, 22, 0), ('deltoids', 23, 22, 0), -- SINGLE_ARM_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 23, 1), ('upper-back', 23, 23, 1), ('biceps', 23, 23, 0), ('deltoids', 23, 23, 0), -- WEIGHTED_SINGLE_ARM_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 24, 1), ('upper-back', 23, 24, 1), ('biceps', 23, 24, 0), ('deltoids', 23, 24, 0), -- SINGLE_ARM_NEUTRAL_GRIP_DUMBBELL_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 25, 1), ('upper-back', 23, 25, 1), ('biceps', 23, 25, 0), ('deltoids', 23, 25, 0), ('obliques', 23, 25, 0), -- SINGLE_ARM_NEUTRAL_GRIP_DUMBBELL_ROW_AND_ROTATION: ld tm mt rh / pd bb br eo
    ('trapezius', 23, 26, 1), ('upper-back', 23, 26, 1), ('biceps', 23, 26, 0), ('deltoids', 23, 26, 0), -- SUSPENDED_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 27, 1), ('upper-back', 23, 27, 1), ('biceps', 23, 27, 0), ('deltoids', 23, 27, 0), -- WEIGHTED_SUSPENDED_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 28, 1), ('upper-back', 23, 28, 1), ('biceps', 23, 28, 0), ('deltoids', 23, 28, 0), ('lower-back', 23, 28, 0), -- T_BAR_ROW: ld tm mt rh / pd bb br es
    ('forearm', 23, 29, 1), ('trapezius', 23, 29, 1), ('upper-back', 23, 29, 1), ('biceps', 23, 29, 0), ('deltoids', 23, 29, 0), -- TOWEL_GRIP_INVERTED_ROW: ld tm mt rh wf / pd bb br
    ('forearm', 23, 30, 1), ('trapezius', 23, 30, 1), ('upper-back', 23, 30, 1), ('biceps', 23, 30, 0), ('deltoids', 23, 30, 0), -- WEIGHTED_TOWEL_GRIP_INVERTED_ROW: ld tm mt rh wf / pd bb br
    ('trapezius', 23, 31, 1), ('upper-back', 23, 31, 1), ('biceps', 23, 31, 0), ('deltoids', 23, 31, 0), -- UNDERHAND_GRIP_CABLE_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 32, 1), ('upper-back', 23, 32, 1), ('biceps', 23, 32, 0), ('deltoids', 23, 32, 0), -- V_GRIP_CABLE_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 33, 1), ('upper-back', 23, 33, 1), ('biceps', 23, 33, 0), ('deltoids', 23, 33, 0), -- WIDE_GRIP_SEATED_CABLE_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 34, 1), ('upper-back', 23, 34, 1), ('biceps', 23, 34, 0), ('deltoids', 23, 34, 0), -- ALTERNATING_DUMBBELL_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 35, 1), ('upper-back', 23, 35, 1), ('biceps', 23, 35, 0), ('deltoids', 23, 35, 0), -- INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 36, 1), ('upper-back', 23, 36, 1), ('biceps', 23, 36, 0), ('deltoids', 23, 36, 0), -- ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 37, 1), ('upper-back', 23, 37, 1), ('biceps', 23, 37, 0), ('deltoids', 23, 37, 0), -- WEIGHTED_ROW: ld tm mt rh / pd bb br
    ('quadriceps', 23, 38, 1), ('upper-back', 23, 38, 1), ('biceps', 23, 38, 0), ('gluteal', 23, 38, 0), ('hamstring', 23, 38, 0), ('lower-back', 23, 38, 0), ('trapezius', 23, 38, 0), -- INDOOR_ROW: vas ld tm / gmax ham es mt rh bb
    ('deltoids', 23, 39, 1), ('trapezius', 23, 39, 1), ('upper-back', 23, 39, 0), -- BANDED_FACE_PULLS: pd mt lt rh / inf tmi
    ('trapezius', 23, 40, 1), ('upper-back', 23, 40, 1), ('biceps', 23, 40, 0), ('deltoids', 23, 40, 0), -- CHEST_SUPPORTED_DUMBBELL_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 41, 1), ('upper-back', 23, 41, 1), ('biceps', 23, 41, 0), ('deltoids', 23, 41, 0), -- DECLINE_RING_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 42, 1), ('upper-back', 23, 42, 1), ('biceps', 23, 42, 0), ('deltoids', 23, 42, 0), -- ELEVATED_RING_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 44, 1), ('upper-back', 23, 44, 1), ('biceps', 23, 44, 0), ('deltoids', 23, 44, 0), -- RING_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 45, 1), ('upper-back', 23, 45, 1), ('biceps', 23, 45, 0), ('deltoids', 23, 45, 0), ('lower-back', 23, 45, 0), -- BARBELL_ROW: ld tm mt rh / pd bb br es
    ('trapezius', 23, 46, 1), ('upper-back', 23, 46, 1), ('biceps', 23, 46, 0), ('deltoids', 23, 46, 0), ('lower-back', 23, 46, 0), -- BENT_OVER_ROW_WITH_BARBELL: ld tm mt rh / pd bb br es
    ('trapezius', 23, 47, 1), ('upper-back', 23, 47, 1), ('biceps', 23, 47, 0), ('deltoids', 23, 47, 0), ('lower-back', 23, 47, 0), -- BENT_OVER_ROW_WITH_DUMBELL: ld tm mt rh / pd bb br es
    ('trapezius', 23, 48, 1), ('upper-back', 23, 48, 1), ('biceps', 23, 48, 0), ('deltoids', 23, 48, 0), -- SEATED_UNDERHAND_GRIP_CABLE_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 49, 1), ('upper-back', 23, 49, 1), ('biceps', 23, 49, 0), ('deltoids', 23, 49, 0), -- TRX_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 50, 1), ('upper-back', 23, 50, 1), ('biceps', 23, 50, 0), ('deltoids', 23, 50, 0), -- WEIGHTED_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 51, 1), ('upper-back', 23, 51, 1), ('biceps', 23, 51, 0), ('deltoids', 23, 51, 0), -- WEIGHTED_TRX_INVERTED_ROW: ld tm mt rh / pd bb br
    ('trapezius', 23, 53, 1), ('upper-back', 23, 53, 1), ('biceps', 23, 53, 0), ('deltoids', 23, 53, 0), -- BARBELL_BENCH_PULL: ld tm mt rh / pd bb br
    ('trapezius', 23, 54, 1), ('upper-back', 23, 54, 1), ('biceps', 23, 54, 0), ('deltoids', 23, 54, 0), ('lower-back', 23, 54, 0), -- RUCK_BENTOVER_ROW: ld tm mt rh / pd bb br es
    ('trapezius', 23, 65535, 1), ('upper-back', 23, 65535, 1), ('biceps', 23, 65535, 0), ('deltoids', 23, 65535, 0); -- generic: ld tm mt rh / pd bb br

-- SHOULDER_PRESS
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('deltoids', 24, 0, 1), ('trapezius', 24, 0, 0), ('triceps', 24, 0, 0), -- ALTERNATING_DUMBBELL_SHOULDER_PRESS: ad md / tb ut
    ('deltoids', 24, 1, 1), ('trapezius', 24, 1, 0), ('triceps', 24, 1, 0), -- ARNOLD_PRESS: ad md / tb ut
    ('deltoids', 24, 2, 1), ('gluteal', 24, 2, 1), ('quadriceps', 24, 2, 1), ('adductors', 24, 2, 0), ('trapezius', 24, 2, 0), ('triceps', 24, 2, 0), -- BARBELL_FRONT_SQUAT_TO_PUSH_PRESS: vas gmax ad md / add tb ut
    ('deltoids', 24, 3, 1), ('quadriceps', 24, 3, 0), ('trapezius', 24, 3, 0), ('triceps', 24, 3, 0), -- BARBELL_PUSH_PRESS: ad md / tb ut vas
    ('deltoids', 24, 4, 1), ('trapezius', 24, 4, 0), ('triceps', 24, 4, 0), -- BARBELL_SHOULDER_PRESS: ad md / tb ut
    ('biceps', 24, 5, 1), ('deltoids', 24, 5, 1), ('forearm', 24, 5, 0), ('trapezius', 24, 5, 0), ('triceps', 24, 5, 0), -- DEAD_CURL_PRESS: bb br ad md / brd tb ut
    ('deltoids', 24, 6, 1), ('trapezius', 24, 6, 0), ('triceps', 24, 6, 0), -- DUMBBELL_ALTERNATING_SHOULDER_PRESS_AND_TWIST: ad md / tb ut
    ('biceps', 24, 7, 1), ('deltoids', 24, 7, 1), ('gluteal', 24, 7, 1), ('quadriceps', 24, 7, 1), ('adductors', 24, 7, 0), ('forearm', 24, 7, 0), ('hamstring', 24, 7, 0), ('trapezius', 24, 7, 0), ('triceps', 24, 7, 0), -- DUMBBELL_HAMMER_CURL_TO_LUNGE_TO_PRESS: bb br ad md vas gmax / brd tb add ham ut
    ('deltoids', 24, 8, 1), ('quadriceps', 24, 8, 0), ('trapezius', 24, 8, 0), ('triceps', 24, 8, 0), -- DUMBBELL_PUSH_PRESS: ad md / tb ut vas
    ('deltoids', 24, 9, 1), ('chest', 24, 9, 0), ('trapezius', 24, 9, 0), ('triceps', 24, 9, 0), -- FLOOR_INVERTED_SHOULDER_PRESS: ad md / tb ut pmc
    ('deltoids', 24, 10, 1), ('chest', 24, 10, 0), ('trapezius', 24, 10, 0), ('triceps', 24, 10, 0), -- WEIGHTED_FLOOR_INVERTED_SHOULDER_PRESS: ad md / tb ut pmc
    ('deltoids', 24, 11, 1), ('chest', 24, 11, 0), ('trapezius', 24, 11, 0), ('triceps', 24, 11, 0), -- INVERTED_SHOULDER_PRESS: ad md / tb ut pmc
    ('deltoids', 24, 12, 1), ('chest', 24, 12, 0), ('trapezius', 24, 12, 0), ('triceps', 24, 12, 0), -- WEIGHTED_INVERTED_SHOULDER_PRESS: ad md / tb ut pmc
    ('deltoids', 24, 13, 1), ('quadriceps', 24, 13, 0), ('trapezius', 24, 13, 0), ('triceps', 24, 13, 0), -- ONE_ARM_PUSH_PRESS: ad md / tb ut vas
    ('deltoids', 24, 14, 1), ('trapezius', 24, 14, 0), ('triceps', 24, 14, 0), -- OVERHEAD_BARBELL_PRESS: ad md / tb ut
    ('deltoids', 24, 15, 1), ('trapezius', 24, 15, 0), ('triceps', 24, 15, 0), -- OVERHEAD_DUMBBELL_PRESS: ad md / tb ut
    ('deltoids', 24, 16, 1), ('trapezius', 24, 16, 0), ('triceps', 24, 16, 0), -- SEATED_BARBELL_SHOULDER_PRESS: ad md / tb ut
    ('deltoids', 24, 17, 1), ('trapezius', 24, 17, 0), ('triceps', 24, 17, 0), -- SEATED_DUMBBELL_SHOULDER_PRESS: ad md / tb ut
    ('deltoids', 24, 18, 1), ('trapezius', 24, 18, 0), ('triceps', 24, 18, 0), -- SINGLE_ARM_DUMBBELL_SHOULDER_PRESS: ad md / tb ut
    ('deltoids', 24, 19, 1), ('gluteal', 24, 19, 1), ('quadriceps', 24, 19, 1), ('hamstring', 24, 19, 0), ('trapezius', 24, 19, 0), ('triceps', 24, 19, 0), -- SINGLE_ARM_STEP_UP_AND_PRESS: ad md vas gmax / ham tb ut
    ('deltoids', 24, 20, 1), ('trapezius', 24, 20, 0), ('triceps', 24, 20, 0), -- SMITH_MACHINE_OVERHEAD_PRESS: ad md / tb ut
    ('biceps', 24, 21, 1), ('deltoids', 24, 21, 1), ('forearm', 24, 21, 0), ('trapezius', 24, 21, 0), ('triceps', 24, 21, 0), -- SPLIT_STANCE_HAMMER_CURL_TO_PRESS: bb br ad md / brd tb ut
    ('deltoids', 24, 22, 1), ('trapezius', 24, 22, 0), ('triceps', 24, 22, 0), -- SWISS_BALL_DUMBBELL_SHOULDER_PRESS: ad md / tb ut
    ('deltoids', 24, 23, 1), ('chest', 24, 23, 0), -- WEIGHT_PLATE_FRONT_RAISE: ad / pmc
    ('deltoids', 24, 24, 1), ('trapezius', 24, 24, 0), ('triceps', 24, 24, 0), -- DUMBBELL_SHOULDER_PRESS: ad md / tb ut
    ('deltoids', 24, 25, 1), ('trapezius', 24, 25, 0), ('triceps', 24, 25, 0), -- MILITARY_PRESS: ad md / tb ut
    ('deltoids', 24, 27, 1), ('trapezius', 24, 27, 0), ('triceps', 24, 27, 0), -- STRICT_PRESS: ad md / tb ut
    ('deltoids', 24, 28, 1), ('chest', 24, 28, 0), -- DUMBBELL_FRONT_RAISE: ad / pmc
    ('deltoids', 24, 32, 1), ('chest', 24, 32, 0), ('obliques', 24, 32, 0), ('triceps', 24, 32, 0), -- KNEELING_LANDMINE_PRESS: ad / pmc tb sa
    ('deltoids', 24, 33, 1), ('chest', 24, 33, 0), ('obliques', 24, 33, 0), ('triceps', 24, 33, 0), -- STANDING_LANDMINE_PRESS: ad / pmc tb sa
    ('deltoids', 24, 34, 1), ('chest', 24, 34, 0), ('trapezius', 24, 34, 0), ('triceps', 24, 34, 0), -- RUCK_PRESS: ad md / tb ut pmc
    ('deltoids', 24, 65535, 1), ('trapezius', 24, 65535, 0), ('triceps', 24, 65535, 0); -- generic: ad md / tb ut

-- SHOULDER_STABILITY
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('upper-back', 25, 0, 1), ('deltoids', 25, 0, 0), ('trapezius', 25, 0, 0), -- _90_DEGREE_CABLE_EXTERNAL_ROTATION: inf tmi / pd lt
    ('upper-back', 25, 1, 1), ('deltoids', 25, 1, 0), -- BAND_EXTERNAL_ROTATION: inf tmi / pd
    ('upper-back', 25, 2, 1), ('chest', 25, 2, 0), -- BAND_INTERNAL_ROTATION: sub / pms
    ('deltoids', 25, 3, 1), ('upper-back', 25, 3, 1), ('trapezius', 25, 3, 0), -- BENT_ARM_LATERAL_RAISE_AND_EXTERNAL_ROTATION: md inf tmi / pd ut
    ('upper-back', 25, 4, 1), ('deltoids', 25, 4, 0), -- CABLE_EXTERNAL_ROTATION: inf tmi / pd
    ('deltoids', 25, 5, 1), ('trapezius', 25, 5, 1), ('upper-back', 25, 5, 0), -- DUMBBELL_FACE_PULL_WITH_EXTERNAL_ROTATION: pd mt lt rh / inf tmi
    ('deltoids', 25, 6, 1), ('trapezius', 25, 6, 1), ('upper-back', 25, 6, 0), -- FLOOR_I_RAISE: lt md / inf
    ('deltoids', 25, 7, 1), ('trapezius', 25, 7, 1), ('upper-back', 25, 7, 0), -- WEIGHTED_FLOOR_I_RAISE: lt md / inf
    ('deltoids', 25, 8, 1), ('trapezius', 25, 8, 1), ('upper-back', 25, 8, 0), -- FLOOR_T_RAISE: mt rh pd / inf
    ('deltoids', 25, 9, 1), ('trapezius', 25, 9, 1), ('upper-back', 25, 9, 0), -- WEIGHTED_FLOOR_T_RAISE: mt rh pd / inf
    ('deltoids', 25, 10, 1), ('trapezius', 25, 10, 1), ('upper-back', 25, 10, 0), -- FLOOR_Y_RAISE: lt mt md / inf
    ('deltoids', 25, 11, 1), ('trapezius', 25, 11, 1), ('upper-back', 25, 11, 0), -- WEIGHTED_FLOOR_Y_RAISE: lt mt md / inf
    ('deltoids', 25, 12, 1), ('trapezius', 25, 12, 1), ('upper-back', 25, 12, 0), -- INCLINE_I_RAISE: lt md / inf
    ('deltoids', 25, 13, 1), ('trapezius', 25, 13, 1), ('upper-back', 25, 13, 0), -- WEIGHTED_INCLINE_I_RAISE: lt md / inf
    ('upper-back', 25, 14, 1), ('deltoids', 25, 14, 0), ('trapezius', 25, 14, 0), -- INCLINE_L_RAISE: inf tmi / pd mt
    ('upper-back', 25, 15, 1), ('deltoids', 25, 15, 0), ('trapezius', 25, 15, 0), -- WEIGHTED_INCLINE_L_RAISE: inf tmi / pd mt
    ('deltoids', 25, 16, 1), ('trapezius', 25, 16, 1), ('upper-back', 25, 16, 0), -- INCLINE_T_RAISE: mt rh pd / inf
    ('deltoids', 25, 17, 1), ('trapezius', 25, 17, 1), ('upper-back', 25, 17, 0), -- WEIGHTED_INCLINE_T_RAISE: mt rh pd / inf
    ('trapezius', 25, 18, 1), ('deltoids', 25, 18, 0), ('upper-back', 25, 18, 0), -- INCLINE_W_RAISE: lt mt rh / pd inf
    ('trapezius', 25, 19, 1), ('deltoids', 25, 19, 0), ('upper-back', 25, 19, 0), -- WEIGHTED_INCLINE_W_RAISE: lt mt rh / pd inf
    ('deltoids', 25, 20, 1), ('trapezius', 25, 20, 1), ('upper-back', 25, 20, 0), -- INCLINE_Y_RAISE: lt mt md / inf
    ('deltoids', 25, 21, 1), ('trapezius', 25, 21, 1), ('upper-back', 25, 21, 0), -- WEIGHTED_INCLINE_Y_RAISE: lt mt md / inf
    ('upper-back', 25, 22, 1), ('deltoids', 25, 22, 0), -- LYING_EXTERNAL_ROTATION: inf tmi / pd
    ('upper-back', 25, 23, 1), ('deltoids', 25, 23, 0), -- SEATED_DUMBBELL_EXTERNAL_ROTATION: inf tmi / pd
    ('upper-back', 25, 24, 1), ('deltoids', 25, 24, 0), ('trapezius', 25, 24, 0), -- STANDING_L_RAISE: inf tmi / pd mt
    ('deltoids', 25, 25, 1), ('trapezius', 25, 25, 1), ('upper-back', 25, 25, 0), -- SWISS_BALL_I_RAISE: lt md / inf
    ('deltoids', 25, 26, 1), ('trapezius', 25, 26, 1), ('upper-back', 25, 26, 0), -- WEIGHTED_SWISS_BALL_I_RAISE: lt md / inf
    ('deltoids', 25, 27, 1), ('trapezius', 25, 27, 1), ('upper-back', 25, 27, 0), -- SWISS_BALL_T_RAISE: mt rh pd / inf
    ('deltoids', 25, 28, 1), ('trapezius', 25, 28, 1), ('upper-back', 25, 28, 0), -- WEIGHTED_SWISS_BALL_T_RAISE: mt rh pd / inf
    ('trapezius', 25, 29, 1), ('deltoids', 25, 29, 0), ('upper-back', 25, 29, 0), -- SWISS_BALL_W_RAISE: lt mt rh / pd inf
    ('trapezius', 25, 30, 1), ('deltoids', 25, 30, 0), ('upper-back', 25, 30, 0), -- WEIGHTED_SWISS_BALL_W_RAISE: lt mt rh / pd inf
    ('deltoids', 25, 31, 1), ('trapezius', 25, 31, 1), ('upper-back', 25, 31, 0), -- SWISS_BALL_Y_RAISE: lt mt md / inf
    ('deltoids', 25, 32, 1), ('trapezius', 25, 32, 1), ('upper-back', 25, 32, 0), -- WEIGHTED_SWISS_BALL_Y_RAISE: lt mt md / inf
    ('upper-back', 25, 33, 1), ('chest', 25, 33, 0), -- CABLE_INTERNAL_ROTATION: sub / pms
    ('upper-back', 25, 34, 1), ('chest', 25, 34, 0), -- LYING_INTERNAL_ROTATION: sub / pms
    ('upper-back', 25, 35, 1), ('chest', 25, 35, 0), -- SEATED_DUMBBELL_INTERNAL_ROTATION: sub / pms
    ('upper-back', 25, 65535, 1), ('deltoids', 25, 65535, 0); -- generic: inf tmi / pd

-- SHRUG
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('trapezius', 26, 0, 1), ('calves', 26, 0, 0), ('gluteal', 26, 0, 0), ('neck', 26, 0, 0), ('quadriceps', 26, 0, 0), -- BARBELL_JUMP_SHRUG: ut / lev vas gmax gas
    ('trapezius', 26, 1, 1), ('neck', 26, 1, 0), -- BARBELL_SHRUG: ut / lev
    ('deltoids', 26, 2, 1), ('trapezius', 26, 2, 1), ('biceps', 26, 2, 0), -- BARBELL_UPRIGHT_ROW: md ut / pd bb
    ('trapezius', 26, 3, 1), ('neck', 26, 3, 0), -- BEHIND_THE_BACK_SMITH_MACHINE_SHRUG: ut / lev
    ('trapezius', 26, 4, 1), ('calves', 26, 4, 0), ('gluteal', 26, 4, 0), ('neck', 26, 4, 0), ('quadriceps', 26, 4, 0), -- DUMBBELL_JUMP_SHRUG: ut / lev vas gmax gas
    ('trapezius', 26, 5, 1), ('neck', 26, 5, 0), -- DUMBBELL_SHRUG: ut / lev
    ('deltoids', 26, 6, 1), ('trapezius', 26, 6, 1), ('biceps', 26, 6, 0), -- DUMBBELL_UPRIGHT_ROW: md ut / pd bb
    ('trapezius', 26, 7, 1), ('neck', 26, 7, 0), -- INCLINE_DUMBBELL_SHRUG: mt ut rh / lev
    ('trapezius', 26, 8, 1), ('deltoids', 26, 8, 0), -- OVERHEAD_BARBELL_SHRUG: ut lt / md
    ('trapezius', 26, 9, 1), ('deltoids', 26, 9, 0), -- OVERHEAD_DUMBBELL_SHRUG: ut lt / md
    ('deltoids', 26, 10, 1), ('trapezius', 26, 10, 1), -- SCAPTION_AND_SHRUG: ut md
    ('trapezius', 26, 11, 1), -- SCAPULAR_RETRACTION: mt rh
    ('chest', 26, 12, 1), ('trapezius', 26, 12, 1), ('upper-back', 26, 12, 0), -- SERRATUS_CHAIR_SHRUG: lt pmi / ld
    ('chest', 26, 13, 1), ('trapezius', 26, 13, 1), ('upper-back', 26, 13, 0), -- WEIGHTED_SERRATUS_CHAIR_SHRUG: lt pmi / ld
    ('obliques', 26, 14, 1), ('chest', 26, 14, 0), -- SERRATUS_SHRUG: sa / pmi
    ('obliques', 26, 15, 1), ('chest', 26, 15, 0), -- WEIGHTED_SERRATUS_SHRUG: sa / pmi
    ('trapezius', 26, 16, 1), ('calves', 26, 16, 0), ('gluteal', 26, 16, 0), ('neck', 26, 16, 0), ('quadriceps', 26, 16, 0), -- WIDE_GRIP_JUMP_SHRUG: ut / lev vas gmax gas
    ('trapezius', 26, 17, 1), ('neck', 26, 17, 0), -- WIDE_GRIP_BARBELL_SHRUG: ut / lev
    ('trapezius', 26, 18, 1), ('neck', 26, 18, 0), -- BEHIND_THE_BACK_SHRUG: ut / lev
    ('deltoids', 26, 24, 1), ('trapezius', 26, 24, 1), ('biceps', 26, 24, 0), -- UPRIGHT_ROW: md ut / pd bb
    ('trapezius', 26, 65535, 1), ('neck', 26, 65535, 0); -- generic: ut / lev

-- SIT_UP
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('abs', 27, 0, 1), ('obliques', 27, 0, 1), ('quadriceps', 27, 0, 0), -- ALTERNATING_SIT_UP: ra eo / rf
    ('abs', 27, 1, 1), ('obliques', 27, 1, 1), ('quadriceps', 27, 1, 0), -- WEIGHTED_ALTERNATING_SIT_UP: ra eo / rf
    ('abs', 27, 2, 1), ('obliques', 27, 2, 0), ('quadriceps', 27, 2, 0), -- BENT_KNEE_V_UP: ra / eo rf
    ('abs', 27, 3, 1), ('obliques', 27, 3, 0), ('quadriceps', 27, 3, 0), -- WEIGHTED_BENT_KNEE_V_UP: ra / eo rf
    ('abs', 27, 4, 1), ('obliques', 27, 4, 0), -- BUTTERFLY_SIT_UP: ra / eo
    ('abs', 27, 5, 1), ('obliques', 27, 5, 0), -- WEIGHTED_BUTTERFLY_SITUP: ra / eo
    ('abs', 27, 6, 1), ('obliques', 27, 6, 1), ('quadriceps', 27, 6, 0), -- CROSS_PUNCH_ROLL_UP: ra eo / rf
    ('abs', 27, 7, 1), ('obliques', 27, 7, 1), ('quadriceps', 27, 7, 0), -- WEIGHTED_CROSS_PUNCH_ROLL_UP: ra eo / rf
    ('abs', 27, 8, 1), ('obliques', 27, 8, 0), ('quadriceps', 27, 8, 0), -- CROSSED_ARMS_SIT_UP: ra / eo rf
    ('abs', 27, 9, 1), ('obliques', 27, 9, 0), ('quadriceps', 27, 9, 0), -- WEIGHTED_CROSSED_ARMS_SIT_UP: ra / eo rf
    ('abs', 27, 10, 1), ('obliques', 27, 10, 1), ('deltoids', 27, 10, 0), ('quadriceps', 27, 10, 0), -- GET_UP_SIT_UP: ra eo / ad rf
    ('abs', 27, 11, 1), ('obliques', 27, 11, 1), ('deltoids', 27, 11, 0), ('quadriceps', 27, 11, 0), -- WEIGHTED_GET_UP_SIT_UP: ra eo / ad rf
    ('abs', 27, 12, 1), ('obliques', 27, 12, 0), ('quadriceps', 27, 12, 0), -- HOVERING_SIT_UP: ra / eo rf
    ('abs', 27, 13, 1), ('obliques', 27, 13, 0), ('quadriceps', 27, 13, 0), -- WEIGHTED_HOVERING_SIT_UP: ra / eo rf
    ('abs', 27, 14, 1), ('obliques', 27, 14, 0), ('quadriceps', 27, 14, 0), -- KETTLEBELL_SIT_UP: ra / eo rf
    ('abs', 27, 15, 1), ('obliques', 27, 15, 0), ('quadriceps', 27, 15, 0), -- MEDICINE_BALL_ALTERNATING_V_UP: ra / eo rf
    ('abs', 27, 16, 1), ('obliques', 27, 16, 0), ('quadriceps', 27, 16, 0), -- MEDICINE_BALL_SIT_UP: ra / eo rf
    ('abs', 27, 17, 1), ('obliques', 27, 17, 0), ('quadriceps', 27, 17, 0), -- MEDICINE_BALL_V_UP: ra / eo rf
    ('abs', 27, 18, 1), ('obliques', 27, 18, 0), ('quadriceps', 27, 18, 0), -- MODIFIED_SIT_UP: ra / eo rf
    ('abs', 27, 19, 1), ('obliques', 27, 19, 0), ('quadriceps', 27, 19, 0), -- NEGATIVE_SIT_UP: ra / eo rf
    ('abs', 27, 20, 1), ('obliques', 27, 20, 1), ('deltoids', 27, 20, 0), ('quadriceps', 27, 20, 0), -- ONE_ARM_FULL_SIT_UP: ra eo / ad rf
    ('abs', 27, 21, 1), ('obliques', 27, 21, 1), -- RECLINING_CIRCLE: eo ra
    ('abs', 27, 22, 1), ('obliques', 27, 22, 1), -- WEIGHTED_RECLINING_CIRCLE: eo ra
    ('abs', 27, 23, 1), ('obliques', 27, 23, 0), -- REVERSE_CURL_UP: ra / eo
    ('abs', 27, 24, 1), ('obliques', 27, 24, 0), -- WEIGHTED_REVERSE_CURL_UP: ra / eo
    ('abs', 27, 25, 1), ('obliques', 27, 25, 0), -- SINGLE_LEG_SWISS_BALL_JACKKNIFE: ra / eo
    ('abs', 27, 26, 1), ('obliques', 27, 26, 0), -- WEIGHTED_SINGLE_LEG_SWISS_BALL_JACKKNIFE: ra / eo
    ('abs', 27, 27, 1), ('obliques', 27, 27, 0), ('quadriceps', 27, 27, 0), -- THE_TEASER: ra / eo rf
    ('abs', 27, 28, 1), ('obliques', 27, 28, 0), ('quadriceps', 27, 28, 0), -- THE_TEASER_WEIGHTED: ra / eo rf
    ('abs', 27, 29, 1), ('obliques', 27, 29, 0), ('quadriceps', 27, 29, 0), -- THREE_PART_ROLL_DOWN: ra / eo rf
    ('abs', 27, 30, 1), ('obliques', 27, 30, 0), ('quadriceps', 27, 30, 0), -- WEIGHTED_THREE_PART_ROLL_DOWN: ra / eo rf
    ('abs', 27, 31, 1), ('obliques', 27, 31, 0), ('quadriceps', 27, 31, 0), -- V_UP: ra / eo rf
    ('abs', 27, 32, 1), ('obliques', 27, 32, 0), ('quadriceps', 27, 32, 0), -- WEIGHTED_V_UP: ra / eo rf
    ('abs', 27, 33, 1), ('obliques', 27, 33, 1), -- WEIGHTED_RUSSIAN_TWIST_ON_SWISS_BALL: eo ra
    ('abs', 27, 34, 1), ('obliques', 27, 34, 0), ('quadriceps', 27, 34, 0), -- WEIGHTED_SIT_UP: ra / eo rf
    ('abs', 27, 35, 1), ('obliques', 27, 35, 0), ('quadriceps', 27, 35, 0), -- X_ABS: ra / eo rf
    ('abs', 27, 36, 1), ('obliques', 27, 36, 0), ('quadriceps', 27, 36, 0), -- WEIGHTED_X_ABS: ra / eo rf
    ('abs', 27, 37, 1), ('obliques', 27, 37, 0), ('quadriceps', 27, 37, 0), -- SIT_UP: ra / eo rf
    ('abs', 27, 38, 1), ('obliques', 27, 38, 0), ('quadriceps', 27, 38, 0), -- GHD_SIT_UPS: ra / eo rf
    ('abs', 27, 39, 1), ('obliques', 27, 39, 1), ('deltoids', 27, 39, 0), ('quadriceps', 27, 39, 0), -- SIT_UP_TURKISH_GET_UP: ra eo / ad rf
    ('abs', 27, 40, 1), ('obliques', 27, 40, 1), -- RUSSIAN_TWIST_ON_SWISS_BALL: eo ra
    ('abs', 27, 65535, 1), ('obliques', 27, 65535, 0), ('quadriceps', 27, 65535, 0); -- generic: ra / eo rf

-- SQUAT
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('quadriceps', 28, 0, 1), ('adductors', 28, 0, 0), ('gluteal', 28, 0, 0), -- LEG_PRESS: vas / gmax add
    ('gluteal', 28, 1, 1), ('quadriceps', 28, 1, 1), ('adductors', 28, 1, 0), ('lower-back', 28, 1, 0), -- BACK_SQUAT_WITH_BODY_BAR: vas gmax / add es
    ('gluteal', 28, 2, 1), ('quadriceps', 28, 2, 1), ('adductors', 28, 2, 0), ('lower-back', 28, 2, 0), -- BACK_SQUATS: vas gmax / add es
    ('gluteal', 28, 3, 1), ('quadriceps', 28, 3, 1), ('adductors', 28, 3, 0), ('lower-back', 28, 3, 0), -- WEIGHTED_BACK_SQUATS: vas gmax / add es
    ('gluteal', 28, 4, 1), ('quadriceps', 28, 4, 1), ('adductors', 28, 4, 0), -- BALANCING_SQUAT: vas gmax / add
    ('gluteal', 28, 5, 1), ('quadriceps', 28, 5, 1), ('adductors', 28, 5, 0), -- WEIGHTED_BALANCING_SQUAT: vas gmax / add
    ('gluteal', 28, 6, 1), ('quadriceps', 28, 6, 1), ('adductors', 28, 6, 0), ('lower-back', 28, 6, 0), -- BARBELL_BACK_SQUAT: vas gmax / add es
    ('gluteal', 28, 7, 1), ('quadriceps', 28, 7, 1), ('adductors', 28, 7, 0), ('lower-back', 28, 7, 0), -- BARBELL_BOX_SQUAT: vas gmax / add es
    ('gluteal', 28, 8, 1), ('quadriceps', 28, 8, 1), ('adductors', 28, 8, 0), ('lower-back', 28, 8, 0), -- BARBELL_FRONT_SQUAT: vas gmax / add es
    ('quadriceps', 28, 9, 1), ('adductors', 28, 9, 0), ('gluteal', 28, 9, 0), -- BARBELL_HACK_SQUAT: vas / gmax add
    ('gluteal', 28, 10, 1), ('quadriceps', 28, 10, 1), ('trapezius', 28, 10, 1), ('adductors', 28, 10, 0), ('calves', 28, 10, 0), ('deltoids', 28, 10, 0), ('hamstring', 28, 10, 0), ('lower-back', 28, 10, 0), -- BARBELL_HANG_SQUAT_SNATCH: vas gmax ut / ham es gas md ad add
    ('gluteal', 28, 11, 1), ('quadriceps', 28, 11, 1), ('adductors', 28, 11, 0), ('hamstring', 28, 11, 0), -- BARBELL_LATERAL_STEP_UP: vas gmax / add ham
    ('quadriceps', 28, 12, 1), ('gluteal', 28, 12, 0), -- BARBELL_QUARTER_SQUAT: vas / gmax
    ('quadriceps', 28, 13, 1), ('adductors', 28, 13, 0), ('gluteal', 28, 13, 0), ('lower-back', 28, 13, 0), -- BARBELL_SIFF_SQUAT: vas / gmax add es
    ('gluteal', 28, 14, 1), ('quadriceps', 28, 14, 1), ('trapezius', 28, 14, 1), ('adductors', 28, 14, 0), ('calves', 28, 14, 0), ('deltoids', 28, 14, 0), ('hamstring', 28, 14, 0), ('lower-back', 28, 14, 0), -- BARBELL_SQUAT_SNATCH: vas gmax ut / ham es gas md ad add
    ('quadriceps', 28, 15, 1), ('adductors', 28, 15, 0), ('gluteal', 28, 15, 0), ('lower-back', 28, 15, 0), -- BARBELL_SQUAT_WITH_HEELS_RAISED: vas / gmax add es
    ('gluteal', 28, 16, 1), ('quadriceps', 28, 16, 1), ('adductors', 28, 16, 0), -- BARBELL_STEPOVER: vas gmed gmax / add
    ('gluteal', 28, 17, 1), ('quadriceps', 28, 17, 1), ('adductors', 28, 17, 0), ('hamstring', 28, 17, 0), -- BARBELL_STEP_UP: gmax vas / add ham
    ('gluteal', 28, 18, 1), ('quadriceps', 28, 18, 1), ('adductors', 28, 18, 0), ('obliques', 28, 18, 0), -- BENCH_SQUAT_WITH_ROTATIONAL_CHOP: vas gmax / add eo
    ('gluteal', 28, 19, 1), ('quadriceps', 28, 19, 1), ('adductors', 28, 19, 0), ('obliques', 28, 19, 0), -- WEIGHTED_BENCH_SQUAT_WITH_ROTATIONAL_CHOP: vas gmax / add eo
    ('quadriceps', 28, 20, 1), ('gluteal', 28, 20, 0), -- BODY_WEIGHT_WALL_SQUAT: vas / gmax
    ('quadriceps', 28, 21, 1), ('gluteal', 28, 21, 0), -- WEIGHTED_WALL_SQUAT: vas / gmax
    ('gluteal', 28, 22, 1), ('quadriceps', 28, 22, 1), ('adductors', 28, 22, 0), ('hamstring', 28, 22, 0), -- BOX_STEP_SQUAT: gmax vas / add ham
    ('gluteal', 28, 23, 1), ('quadriceps', 28, 23, 1), ('adductors', 28, 23, 0), ('hamstring', 28, 23, 0), -- WEIGHTED_BOX_STEP_SQUAT: gmax vas / add ham
    ('gluteal', 28, 24, 1), ('quadriceps', 28, 24, 1), ('adductors', 28, 24, 0), ('deltoids', 28, 24, 0), -- BRACED_SQUAT: vas gmax / add ad
    ('gluteal', 28, 25, 1), ('quadriceps', 28, 25, 1), ('adductors', 28, 25, 0), ('lower-back', 28, 25, 0), -- CROSSED_ARM_BARBELL_FRONT_SQUAT: vas gmax / add es
    ('gluteal', 28, 26, 1), ('quadriceps', 28, 26, 1), ('adductors', 28, 26, 0), ('hamstring', 28, 26, 0), -- CROSSOVER_DUMBBELL_STEP_UP: gmax vas / add ham
    ('gluteal', 28, 27, 1), ('quadriceps', 28, 27, 1), ('adductors', 28, 27, 0), ('lower-back', 28, 27, 0), -- DUMBBELL_FRONT_SQUAT: vas gmax / add es
    ('gluteal', 28, 28, 1), ('quadriceps', 28, 28, 1), ('adductors', 28, 28, 0), ('hamstring', 28, 28, 0), -- DUMBBELL_SPLIT_SQUAT: vas gmax / add ham
    ('gluteal', 28, 29, 1), ('quadriceps', 28, 29, 1), ('adductors', 28, 29, 0), -- DUMBBELL_SQUAT: vas gmax / add
    ('gluteal', 28, 30, 1), ('quadriceps', 28, 30, 1), ('trapezius', 28, 30, 1), ('calves', 28, 30, 0), ('hamstring', 28, 30, 0), ('lower-back', 28, 30, 0), -- DUMBBELL_SQUAT_CLEAN: vas gmax ut / ham es gas
    ('gluteal', 28, 31, 1), ('quadriceps', 28, 31, 1), ('adductors', 28, 31, 0), -- DUMBBELL_STEPOVER: vas gmed gmax / add
    ('gluteal', 28, 32, 1), ('quadriceps', 28, 32, 1), ('adductors', 28, 32, 0), ('hamstring', 28, 32, 0), -- DUMBBELL_STEP_UP: gmax vas / add ham
    ('gluteal', 28, 33, 1), ('quadriceps', 28, 33, 1), ('adductors', 28, 33, 0), ('hamstring', 28, 33, 0), -- ELEVATED_SINGLE_LEG_SQUAT: vas gmax / add ham
    ('gluteal', 28, 34, 1), ('quadriceps', 28, 34, 1), ('adductors', 28, 34, 0), ('hamstring', 28, 34, 0), -- WEIGHTED_ELEVATED_SINGLE_LEG_SQUAT: vas gmax / add ham
    ('gluteal', 28, 35, 1), ('quadriceps', 28, 35, 1), ('adductors', 28, 35, 0), -- FIGURE_FOUR_SQUATS: vas gmax / add
    ('gluteal', 28, 36, 1), ('quadriceps', 28, 36, 1), ('adductors', 28, 36, 0), -- WEIGHTED_FIGURE_FOUR_SQUATS: vas gmax / add
    ('gluteal', 28, 37, 1), ('quadriceps', 28, 37, 1), ('adductors', 28, 37, 0), -- GOBLET_SQUAT: vas gmax / add
    ('gluteal', 28, 38, 1), ('quadriceps', 28, 38, 1), ('adductors', 28, 38, 0), -- KETTLEBELL_SQUAT: vas gmax / add
    ('gluteal', 28, 39, 1), ('hamstring', 28, 39, 1), ('deltoids', 28, 39, 0), ('lower-back', 28, 39, 0), ('quadriceps', 28, 39, 0), -- KETTLEBELL_SWING_OVERHEAD: gmax ham / es ad md vas
    ('gluteal', 28, 40, 1), ('hamstring', 28, 40, 1), ('deltoids', 28, 40, 0), ('lower-back', 28, 40, 0), ('quadriceps', 28, 40, 0), -- KETTLEBELL_SWING_WITH_FLIP_TO_SQUAT: gmax ham / es ad md vas
    ('gluteal', 28, 41, 1), ('quadriceps', 28, 41, 1), ('adductors', 28, 41, 0), ('hamstring', 28, 41, 0), -- LATERAL_DUMBBELL_STEP_UP: vas gmax / add ham
    ('gluteal', 28, 42, 1), ('quadriceps', 28, 42, 1), ('adductors', 28, 42, 0), ('hamstring', 28, 42, 0), -- ONE_LEGGED_SQUAT: vas gmax / add ham
    ('gluteal', 28, 43, 1), ('quadriceps', 28, 43, 1), ('adductors', 28, 43, 0), ('deltoids', 28, 43, 0), ('lower-back', 28, 43, 0), ('trapezius', 28, 43, 0), -- OVERHEAD_DUMBBELL_SQUAT: vas gmax / add es ad md ut
    ('gluteal', 28, 44, 1), ('quadriceps', 28, 44, 1), ('adductors', 28, 44, 0), ('deltoids', 28, 44, 0), ('lower-back', 28, 44, 0), ('trapezius', 28, 44, 0), -- OVERHEAD_SQUAT: vas gmax / add es ad md ut
    ('quadriceps', 28, 45, 1), ('gluteal', 28, 45, 0), -- PARTIAL_SINGLE_LEG_SQUAT: vas / gmax
    ('quadriceps', 28, 46, 1), ('gluteal', 28, 46, 0), -- WEIGHTED_PARTIAL_SINGLE_LEG_SQUAT: vas / gmax
    ('gluteal', 28, 47, 1), ('quadriceps', 28, 47, 1), ('adductors', 28, 47, 0), ('hamstring', 28, 47, 0), -- PISTOL_SQUAT: vas gmax / add ham
    ('gluteal', 28, 48, 1), ('quadriceps', 28, 48, 1), ('adductors', 28, 48, 0), ('hamstring', 28, 48, 0), -- WEIGHTED_PISTOL_SQUAT: vas gmax / add ham
    ('adductors', 28, 49, 1), ('gluteal', 28, 49, 1), ('quadriceps', 28, 49, 1), -- PLIE_SLIDES: vas gmax add
    ('adductors', 28, 50, 1), ('gluteal', 28, 50, 1), ('quadriceps', 28, 50, 1), -- WEIGHTED_PLIE_SLIDES: vas gmax add
    ('adductors', 28, 51, 1), ('gluteal', 28, 51, 1), ('quadriceps', 28, 51, 1), -- PLIE_SQUAT: vas gmax add
    ('adductors', 28, 52, 1), ('gluteal', 28, 52, 1), ('quadriceps', 28, 52, 1), -- WEIGHTED_PLIE_SQUAT: vas gmax add
    ('gluteal', 28, 53, 1), ('quadriceps', 28, 53, 1), ('adductors', 28, 53, 0), -- PRISONER_SQUAT: vas gmax / add
    ('gluteal', 28, 54, 1), ('quadriceps', 28, 54, 1), ('adductors', 28, 54, 0), -- WEIGHTED_PRISONER_SQUAT: vas gmax / add
    ('gluteal', 28, 55, 1), ('quadriceps', 28, 55, 1), ('adductors', 28, 55, 0), ('hamstring', 28, 55, 0), -- SINGLE_LEG_BENCH_GET_UP: vas gmax / add ham
    ('gluteal', 28, 56, 1), ('quadriceps', 28, 56, 1), ('adductors', 28, 56, 0), ('hamstring', 28, 56, 0), -- WEIGHTED_SINGLE_LEG_BENCH_GET_UP: vas gmax / add ham
    ('gluteal', 28, 57, 1), ('quadriceps', 28, 57, 1), ('adductors', 28, 57, 0), ('hamstring', 28, 57, 0), -- SINGLE_LEG_BENCH_SQUAT: vas gmax / add ham
    ('gluteal', 28, 58, 1), ('quadriceps', 28, 58, 1), ('adductors', 28, 58, 0), ('hamstring', 28, 58, 0), -- WEIGHTED_SINGLE_LEG_BENCH_SQUAT: vas gmax / add ham
    ('gluteal', 28, 59, 1), ('quadriceps', 28, 59, 1), ('adductors', 28, 59, 0), ('hamstring', 28, 59, 0), -- SINGLE_LEG_SQUAT_ON_SWISS_BALL: vas gmax / add ham
    ('gluteal', 28, 60, 1), ('quadriceps', 28, 60, 1), ('adductors', 28, 60, 0), ('hamstring', 28, 60, 0), -- WEIGHTED_SINGLE_LEG_SQUAT_ON_SWISS_BALL: vas gmax / add ham
    ('gluteal', 28, 61, 1), ('quadriceps', 28, 61, 1), ('adductors', 28, 61, 0), -- SQUAT: vas gmax / add
    ('gluteal', 28, 62, 1), ('quadriceps', 28, 62, 1), ('adductors', 28, 62, 0), -- WEIGHTED_SQUAT: vas gmax / add
    ('gluteal', 28, 63, 1), ('quadriceps', 28, 63, 1), ('adductors', 28, 63, 0), -- SQUATS_WITH_BAND: vas gmax / add
    ('gluteal', 28, 64, 1), ('quadriceps', 28, 64, 1), ('adductors', 28, 64, 0), ('hamstring', 28, 64, 0), -- STAGGERED_SQUAT: vas gmax / add ham
    ('gluteal', 28, 65, 1), ('quadriceps', 28, 65, 1), ('adductors', 28, 65, 0), ('hamstring', 28, 65, 0), -- WEIGHTED_STAGGERED_SQUAT: vas gmax / add ham
    ('gluteal', 28, 66, 1), ('quadriceps', 28, 66, 1), ('adductors', 28, 66, 0), ('hamstring', 28, 66, 0), -- STEP_UP: gmax vas / add ham
    ('gluteal', 28, 67, 1), ('quadriceps', 28, 67, 1), ('adductors', 28, 67, 0), ('hamstring', 28, 67, 0), -- WEIGHTED_STEP_UP: gmax vas / add ham
    ('gluteal', 28, 68, 1), ('quadriceps', 28, 68, 1), ('adductors', 28, 68, 0), -- SUITCASE_SQUATS: vas gmax / add
    ('adductors', 28, 69, 1), ('gluteal', 28, 69, 1), ('quadriceps', 28, 69, 1), -- SUMO_SQUAT: vas gmax add
    ('adductors', 28, 70, 1), ('gluteal', 28, 70, 1), ('quadriceps', 28, 70, 1), -- SUMO_SQUAT_SLIDE_IN: vas gmax add
    ('adductors', 28, 71, 1), ('gluteal', 28, 71, 1), ('quadriceps', 28, 71, 1), -- WEIGHTED_SUMO_SQUAT_SLIDE_IN: vas gmax add
    ('adductors', 28, 72, 1), ('gluteal', 28, 72, 1), ('quadriceps', 28, 72, 1), ('deltoids', 28, 72, 0), ('trapezius', 28, 72, 0), -- SUMO_SQUAT_TO_HIGH_PULL: vas gmax add / ut md
    ('adductors', 28, 73, 1), ('gluteal', 28, 73, 1), ('quadriceps', 28, 73, 1), -- SUMO_SQUAT_TO_STAND: vas gmax add
    ('adductors', 28, 74, 1), ('gluteal', 28, 74, 1), ('quadriceps', 28, 74, 1), -- WEIGHTED_SUMO_SQUAT_TO_STAND: vas gmax add
    ('gluteal', 28, 75, 1), ('quadriceps', 28, 75, 1), ('adductors', 28, 75, 0), ('obliques', 28, 75, 0), -- SUMO_SQUAT_WITH_ROTATION: vas gmax / add eo
    ('gluteal', 28, 76, 1), ('quadriceps', 28, 76, 1), ('adductors', 28, 76, 0), ('obliques', 28, 76, 0), -- WEIGHTED_SUMO_SQUAT_WITH_ROTATION: vas gmax / add eo
    ('quadriceps', 28, 77, 1), ('gluteal', 28, 77, 0), -- SWISS_BALL_BODY_WEIGHT_WALL_SQUAT: vas / gmax
    ('quadriceps', 28, 78, 1), ('gluteal', 28, 78, 0), -- WEIGHTED_SWISS_BALL_WALL_SQUAT: vas / gmax
    ('deltoids', 28, 79, 1), ('gluteal', 28, 79, 1), ('quadriceps', 28, 79, 1), ('adductors', 28, 79, 0), ('trapezius', 28, 79, 0), ('triceps', 28, 79, 0), -- THRUSTERS: vas gmax ad md / add tb ut
    ('gluteal', 28, 80, 1), ('quadriceps', 28, 80, 1), ('adductors', 28, 80, 0), -- UNEVEN_SQUAT: vas gmax / add
    ('gluteal', 28, 81, 1), ('quadriceps', 28, 81, 1), ('adductors', 28, 81, 0), -- WEIGHTED_UNEVEN_SQUAT: vas gmax / add
    ('gluteal', 28, 82, 1), ('obliques', 28, 82, 1), ('quadriceps', 28, 82, 1), ('abs', 28, 82, 0), ('adductors', 28, 82, 0), -- WAIST_SLIMMING_SQUAT: vas gmax eo / add ra
    ('deltoids', 28, 83, 1), ('gluteal', 28, 83, 1), ('quadriceps', 28, 83, 1), ('adductors', 28, 83, 0), ('trapezius', 28, 83, 0), ('triceps', 28, 83, 0), -- WALL_BALL: vas gmax ad md / add tb ut
    ('adductors', 28, 84, 1), ('gluteal', 28, 84, 1), ('quadriceps', 28, 84, 1), -- WIDE_STANCE_BARBELL_SQUAT: vas gmax add
    ('adductors', 28, 85, 1), ('gluteal', 28, 85, 1), ('quadriceps', 28, 85, 1), -- WIDE_STANCE_GOBLET_SQUAT: vas gmax add
    ('gluteal', 28, 86, 1), ('quadriceps', 28, 86, 1), ('adductors', 28, 86, 0), ('lower-back', 28, 86, 0), -- ZERCHER_SQUAT: vas gmax / add es
    ('gluteal', 28, 88, 1), ('quadriceps', 28, 88, 1), ('adductors', 28, 88, 0), -- SQUAT_AND_SIDE_KICK: vas gmax / add
    ('calves', 28, 89, 1), ('gluteal', 28, 89, 1), ('quadriceps', 28, 89, 1), ('adductors', 28, 89, 0), ('hamstring', 28, 89, 0), -- SQUAT_JUMPS_IN_N_OUT: vas gmax gas / add ham
    ('gluteal', 28, 92, 1), ('quadriceps', 28, 92, 1), ('adductors', 28, 92, 0), ('hamstring', 28, 92, 0), -- ALTERNATING_BOX_DUMBBELL_STEP_UPS: gmax vas / add ham
    ('gluteal', 28, 93, 1), ('quadriceps', 28, 93, 1), ('adductors', 28, 93, 0), ('deltoids', 28, 93, 0), ('lower-back', 28, 93, 0), ('trapezius', 28, 93, 0), -- DUMBBELL_OVERHEAD_SQUAT_SINGLE_ARM: vas gmax / add es ad md ut
    ('gluteal', 28, 94, 1), ('quadriceps', 28, 94, 1), ('trapezius', 28, 94, 1), ('adductors', 28, 94, 0), ('calves', 28, 94, 0), ('deltoids', 28, 94, 0), ('hamstring', 28, 94, 0), ('lower-back', 28, 94, 0), -- DUMBBELL_SQUAT_SNATCH: vas gmax ut / ham es gas md ad add
    ('gluteal', 28, 95, 1), ('quadriceps', 28, 95, 1), ('adductors', 28, 95, 0), -- MEDICINE_BALL_SQUAT: vas gmax / add
    ('deltoids', 28, 97, 1), ('gluteal', 28, 97, 1), ('quadriceps', 28, 97, 1), ('adductors', 28, 97, 0), ('trapezius', 28, 97, 0), ('triceps', 28, 97, 0), -- WALL_BALL_SQUAT_AND_PRESS: vas gmax ad md / add tb ut
    ('gluteal', 28, 98, 1), ('hamstring', 28, 98, 1), ('deltoids', 28, 98, 0), ('lower-back', 28, 98, 0), ('quadriceps', 28, 98, 0), -- SQUAT_AMERICAN_SWING: gmax ham / es ad md vas
    ('gluteal', 28, 100, 1), ('quadriceps', 28, 100, 1), ('adductors', 28, 100, 0), -- AIR_SQUAT: vas gmax / add
    ('deltoids', 28, 101, 1), ('gluteal', 28, 101, 1), ('quadriceps', 28, 101, 1), ('adductors', 28, 101, 0), ('trapezius', 28, 101, 0), ('triceps', 28, 101, 0), -- DUMBBELL_THRUSTERS: vas gmax ad md / add tb ut
    ('gluteal', 28, 102, 1), ('quadriceps', 28, 102, 1), ('adductors', 28, 102, 0), ('deltoids', 28, 102, 0), ('lower-back', 28, 102, 0), ('trapezius', 28, 102, 0), -- OVERHEAD_BARBELL_SQUAT: vas gmax / add es ad md ut
    ('quadriceps', 28, 103, 1), ('gluteal', 28, 103, 0), -- BARBELL_HALF_SQUAT: vas / gmax
    ('gluteal', 28, 104, 1), ('quadriceps', 28, 104, 1), ('adductors', 28, 104, 0), -- BELT_SQUAT: vas gmax / add
    ('gluteal', 28, 105, 1), ('quadriceps', 28, 105, 1), ('adductors', 28, 105, 0), ('lower-back', 28, 105, 0), -- SAFETY_BAR_SQUAT: vas gmax / add es
    ('gluteal', 28, 106, 1), ('quadriceps', 28, 106, 1), ('adductors', 28, 106, 0), ('lower-back', 28, 106, 0), -- RUCK_BACK_SQUAT: vas gmax / add es
    ('gluteal', 28, 107, 1), ('quadriceps', 28, 107, 1), ('adductors', 28, 107, 0), ('deltoids', 28, 107, 0), ('lower-back', 28, 107, 0), ('trapezius', 28, 107, 0), -- RUCK_OVERHEAD_SQUAT: vas gmax / add es ad md ut
    ('gluteal', 28, 108, 1), ('quadriceps', 28, 108, 1), ('adductors', 28, 108, 0), ('lower-back', 28, 108, 0), -- RUCK_FRONT_SQUAT: vas gmax / add es
    ('gluteal', 28, 65535, 1), ('quadriceps', 28, 65535, 1), ('adductors', 28, 65535, 0); -- generic: vas gmax / add

-- TOTAL_BODY
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('chest', 29, 0, 1), ('quadriceps', 29, 0, 1), ('abs', 29, 0, 0), ('calves', 29, 0, 0), ('deltoids', 29, 0, 0), ('gluteal', 29, 0, 0), ('triceps', 29, 0, 0), -- BURPEE: vas pms / gmax gas tb ad ra
    ('chest', 29, 1, 1), ('quadriceps', 29, 1, 1), ('abs', 29, 1, 0), ('calves', 29, 1, 0), ('deltoids', 29, 1, 0), ('gluteal', 29, 1, 0), ('triceps', 29, 1, 0), -- WEIGHTED_BURPEE: vas pms / gmax gas tb ad ra
    ('chest', 29, 2, 1), ('quadriceps', 29, 2, 1), ('abs', 29, 2, 0), ('calves', 29, 2, 0), ('deltoids', 29, 2, 0), ('gluteal', 29, 2, 0), ('triceps', 29, 2, 0), -- BURPEE_BOX_JUMP: vas pms / gmax gas tb ad ra
    ('chest', 29, 3, 1), ('quadriceps', 29, 3, 1), ('abs', 29, 3, 0), ('calves', 29, 3, 0), ('deltoids', 29, 3, 0), ('gluteal', 29, 3, 0), ('triceps', 29, 3, 0), -- WEIGHTED_BURPEE_BOX_JUMP: vas pms / gmax gas tb ad ra
    ('chest', 29, 4, 1), ('deltoids', 29, 4, 1), ('quadriceps', 29, 4, 1), ('trapezius', 29, 4, 1), ('abs', 29, 4, 0), ('calves', 29, 4, 0), ('gluteal', 29, 4, 0), ('hamstring', 29, 4, 0), ('triceps', 29, 4, 0), -- HIGH_PULL_BURPEE: vas pms ut md / gmax gas tb ra ham
    ('chest', 29, 5, 1), ('deltoids', 29, 5, 1), ('gluteal', 29, 5, 1), ('quadriceps', 29, 5, 1), ('upper-back', 29, 5, 1), ('hamstring', 29, 5, 0), ('lower-back', 29, 5, 0), ('trapezius', 29, 5, 0), ('triceps', 29, 5, 0), -- MAN_MAKERS: vas gmax pms ld ad / tb mt rh ut es ham
    ('chest', 29, 6, 1), ('quadriceps', 29, 6, 1), ('abs', 29, 6, 0), ('calves', 29, 6, 0), ('deltoids', 29, 6, 0), ('gluteal', 29, 6, 0), ('triceps', 29, 6, 0), -- ONE_ARM_BURPEE: vas pms / gmax gas tb ad ra
    ('abs', 29, 7, 1), ('quadriceps', 29, 7, 1), ('calves', 29, 7, 0), ('deltoids', 29, 7, 0), ('gluteal', 29, 7, 0), -- SQUAT_THRUSTS: vas ra / gmax gas ad
    ('abs', 29, 8, 1), ('quadriceps', 29, 8, 1), ('calves', 29, 8, 0), ('deltoids', 29, 8, 0), ('gluteal', 29, 8, 0), -- WEIGHTED_SQUAT_THRUSTS: vas ra / gmax gas ad
    ('chest', 29, 9, 1), ('quadriceps', 29, 9, 1), ('abs', 29, 9, 0), ('deltoids', 29, 9, 0), ('gluteal', 29, 9, 0), ('triceps', 29, 9, 0), -- SQUAT_PLANK_PUSH_UP: pms vas / gmax tb ad ra
    ('chest', 29, 10, 1), ('quadriceps', 29, 10, 1), ('abs', 29, 10, 0), ('deltoids', 29, 10, 0), ('gluteal', 29, 10, 0), ('triceps', 29, 10, 0), -- WEIGHTED_SQUAT_PLANK_PUSH_UP: pms vas / gmax tb ad ra
    ('gluteal', 29, 11, 1), ('hamstring', 29, 11, 1), ('lower-back', 29, 11, 0), ('obliques', 29, 11, 0), -- STANDING_T_ROTATION_BALANCE: gmax ham / eo es
    ('gluteal', 29, 12, 1), ('hamstring', 29, 12, 1), ('lower-back', 29, 12, 0), ('obliques', 29, 12, 0), -- WEIGHTED_STANDING_T_ROTATION_BALANCE: gmax ham / eo es
    ('chest', 29, 13, 1), ('gluteal', 29, 13, 1), ('hamstring', 29, 13, 1), ('quadriceps', 29, 13, 1), ('deltoids', 29, 13, 0), ('forearm', 29, 13, 0), ('lower-back', 29, 13, 0), ('trapezius', 29, 13, 0), ('triceps', 29, 13, 0), -- BARBELL_BURPEE: vas gmax ham pms / es ut ad tb wf
    ('chest', 29, 16, 1), ('quadriceps', 29, 16, 1), ('abs', 29, 16, 0), ('calves', 29, 16, 0), ('deltoids', 29, 16, 0), ('gluteal', 29, 16, 0), ('triceps', 29, 16, 0), -- BURPEE_BOX_JUMP_STEP_UP_OVER: vas pms / gmax gas tb ad ra
    ('calves', 29, 17, 1), ('chest', 29, 17, 1), ('quadriceps', 29, 17, 1), ('abs', 29, 17, 0), ('adductors', 29, 17, 0), ('deltoids', 29, 17, 0), ('gluteal', 29, 17, 0), ('triceps', 29, 17, 0), -- LATERAL_BARBELL_BURPEE: vas gas pms / gmax add tb ad ra
    ('chest', 29, 18, 1), ('quadriceps', 29, 18, 1), ('abs', 29, 18, 0), ('calves', 29, 18, 0), ('deltoids', 29, 18, 0), ('gluteal', 29, 18, 0), ('triceps', 29, 18, 0), -- TOTAL_BODY_BURPEE_OVER_BAR: vas pms / gmax gas tb ad ra
    ('chest', 29, 19, 1), ('quadriceps', 29, 19, 1), ('abs', 29, 19, 0), ('calves', 29, 19, 0), ('deltoids', 29, 19, 0), ('gluteal', 29, 19, 0), ('triceps', 29, 19, 0), -- BURPEE_BOX_JUMP_OVER: vas pms / gmax gas tb ad ra
    ('calves', 29, 21, 1), ('chest', 29, 21, 1), ('gluteal', 29, 21, 1), ('quadriceps', 29, 21, 1), ('abs', 29, 21, 0), ('deltoids', 29, 21, 0), ('hamstring', 29, 21, 0), ('triceps', 29, 21, 0); -- BURPEE_BROAD_JUMP: vas gmax gas pms / ham tb ad ra

-- TRICEPS_EXTENSION
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('triceps', 30, 0, 1), ('chest', 30, 0, 0), ('deltoids', 30, 0, 0), -- BENCH_DIP: tb / pms ad
    ('triceps', 30, 1, 1), ('chest', 30, 1, 0), ('deltoids', 30, 1, 0), -- WEIGHTED_BENCH_DIP: tb / pms ad
    ('chest', 30, 2, 1), ('triceps', 30, 2, 1), ('deltoids', 30, 2, 0), -- BODY_WEIGHT_DIP: pms tb / ad
    ('triceps', 30, 3, 1), -- CABLE_KICKBACK: tb
    ('triceps', 30, 4, 1), -- CABLE_LYING_TRICEPS_EXTENSION: tb
    ('triceps', 30, 5, 1), -- CABLE_OVERHEAD_TRICEPS_EXTENSION: tb
    ('triceps', 30, 6, 1), -- DUMBBELL_KICKBACK: tb
    ('triceps', 30, 7, 1), -- DUMBBELL_LYING_TRICEPS_EXTENSION: tb
    ('triceps', 30, 8, 1), -- EZ_BAR_OVERHEAD_TRICEPS_EXTENSION: tb
    ('chest', 30, 9, 1), ('triceps', 30, 9, 1), ('deltoids', 30, 9, 0), -- INCLINE_DIP: pms tb / ad
    ('chest', 30, 10, 1), ('triceps', 30, 10, 1), ('deltoids', 30, 10, 0), -- WEIGHTED_INCLINE_DIP: pms tb / ad
    ('triceps', 30, 11, 1), -- INCLINE_EZ_BAR_LYING_TRICEPS_EXTENSION: tb
    ('triceps', 30, 12, 1), ('chest', 30, 12, 0), ('upper-back', 30, 12, 0), -- LYING_DUMBBELL_PULLOVER_TO_EXTENSION: tb / pms ld
    ('triceps', 30, 13, 1), -- LYING_EZ_BAR_TRICEPS_EXTENSION: tb
    ('triceps', 30, 14, 1), ('chest', 30, 14, 0), ('deltoids', 30, 14, 0), -- LYING_TRICEPS_EXTENSION_TO_CLOSE_GRIP_BENCH_PRESS: tb / pms ad
    ('triceps', 30, 15, 1), -- OVERHEAD_DUMBBELL_TRICEPS_EXTENSION: tb
    ('triceps', 30, 16, 1), -- RECLINING_TRICEPS_PRESS: tb
    ('triceps', 30, 17, 1), -- REVERSE_GRIP_PRESSDOWN: tb
    ('triceps', 30, 18, 1), -- REVERSE_GRIP_TRICEPS_PRESSDOWN: tb
    ('triceps', 30, 19, 1), -- ROPE_PRESSDOWN: tb
    ('triceps', 30, 20, 1), -- SEATED_BARBELL_OVERHEAD_TRICEPS_EXTENSION: tb
    ('triceps', 30, 21, 1), -- SEATED_DUMBBELL_OVERHEAD_TRICEPS_EXTENSION: tb
    ('triceps', 30, 22, 1), -- SEATED_EZ_BAR_OVERHEAD_TRICEPS_EXTENSION: tb
    ('triceps', 30, 23, 1), -- SEATED_SINGLE_ARM_OVERHEAD_DUMBBELL_EXTENSION: tb
    ('triceps', 30, 24, 1), -- SINGLE_ARM_DUMBBELL_OVERHEAD_TRICEPS_EXTENSION: tb
    ('triceps', 30, 25, 1), -- SINGLE_DUMBBELL_SEATED_OVERHEAD_TRICEPS_EXTENSION: tb
    ('triceps', 30, 26, 1), ('chest', 30, 26, 0), ('deltoids', 30, 26, 0), -- SINGLE_LEG_BENCH_DIP_AND_KICK: tb / pms ad
    ('triceps', 30, 27, 1), ('chest', 30, 27, 0), ('deltoids', 30, 27, 0), -- WEIGHTED_SINGLE_LEG_BENCH_DIP_AND_KICK: tb / pms ad
    ('triceps', 30, 28, 1), ('chest', 30, 28, 0), ('deltoids', 30, 28, 0), -- SINGLE_LEG_DIP: tb / pms ad
    ('triceps', 30, 29, 1), ('chest', 30, 29, 0), ('deltoids', 30, 29, 0), -- WEIGHTED_SINGLE_LEG_DIP: tb / pms ad
    ('triceps', 30, 30, 1), -- STATIC_LYING_TRICEPS_EXTENSION: tb
    ('chest', 30, 31, 1), ('triceps', 30, 31, 1), ('deltoids', 30, 31, 0), -- SUSPENDED_DIP: pms tb / ad
    ('chest', 30, 32, 1), ('triceps', 30, 32, 1), ('deltoids', 30, 32, 0), -- WEIGHTED_SUSPENDED_DIP: pms tb / ad
    ('triceps', 30, 33, 1), -- SWISS_BALL_DUMBBELL_LYING_TRICEPS_EXTENSION: tb
    ('triceps', 30, 34, 1), -- SWISS_BALL_EZ_BAR_LYING_TRICEPS_EXTENSION: tb
    ('triceps', 30, 35, 1), -- SWISS_BALL_EZ_BAR_OVERHEAD_TRICEPS_EXTENSION: tb
    ('triceps', 30, 36, 1), ('chest', 30, 36, 0), ('deltoids', 30, 36, 0), -- TABLETOP_DIP: tb / pms ad
    ('triceps', 30, 37, 1), ('chest', 30, 37, 0), ('deltoids', 30, 37, 0), -- WEIGHTED_TABLETOP_DIP: tb / pms ad
    ('triceps', 30, 38, 1), -- TRICEPS_EXTENSION_ON_FLOOR: tb
    ('triceps', 30, 39, 1), -- TRICEPS_PRESSDOWN: tb
    ('chest', 30, 40, 1), ('triceps', 30, 40, 1), ('deltoids', 30, 40, 0), -- WEIGHTED_DIP: pms tb / ad
    ('triceps', 30, 41, 1), -- ALTERNATING_DUMBBELL_LYING_TRICEPS_EXTENSION: tb
    ('triceps', 30, 42, 1), -- TRICEPS_PRESS: tb
    ('triceps', 30, 65535, 1); -- generic: tb

-- WARM_UP
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 31, 34, 1), ('adductors', 31, 34, 0), -- STRETCH_90_90: gmed gmax / add
    ('abs', 31, 35, 1), -- STRETCH_ABS: ra
    ('adductors', 31, 36, 1), -- STRETCH_BUTTERFLY: add
    ('calves', 31, 37, 1), -- STRETCH_CALF: gas sol
    ('abs', 31, 38, 1), ('lower-back', 31, 38, 1), -- STRETCH_CAT_COW: es ra
    ('lower-back', 31, 39, 1), ('upper-back', 31, 39, 1), ('gluteal', 31, 39, 0), -- STRETCH_CHILDS_POSE: es ld / gmax
    ('abs', 31, 40, 1), -- STRETCH_COBRA: ra
    ('forearm', 31, 41, 1), -- STRETCH_FOREARMS: wf we
    ('gluteal', 31, 42, 1), -- STRETCH_FORWARD_GLUTES: gmax
    ('hamstring', 31, 43, 1), ('quadriceps', 31, 43, 1), ('adductors', 31, 43, 0), ('gluteal', 31, 43, 0), -- STRETCH_FRONT_SPLIT: ham rf / gmax add
    ('hamstring', 31, 44, 1), ('calves', 31, 44, 0), -- STRETCH_HAMSTRING: ham / gas
    ('quadriceps', 31, 45, 1), -- STRETCH_HIP_FLEXOR_AND_QUAD: rf vas
    ('upper-back', 31, 46, 1), -- STRETCH_LAT: ld tm
    ('quadriceps', 31, 48, 1), ('lower-back', 31, 48, 0), ('obliques', 31, 48, 0), -- STRETCH_LUNGE_WITH_SPINAL_TWIST: rf / eo es
    ('quadriceps', 31, 49, 1), -- STRETCH_LUNGING_HIP_FLEXOR: rf
    ('gluteal', 31, 50, 1), -- STRETCH_LYING_ABDUCTION: gmed
    ('gluteal', 31, 51, 1), -- STRETCH_LYING_IT_BAND: gmed
    ('gluteal', 31, 52, 1), ('lower-back', 31, 52, 0), -- STRETCH_LYING_KNEE_TO_CHEST: gmax / es
    ('gluteal', 31, 53, 1), -- STRETCH_LYING_PIRIFORMIS: gmed gmax
    ('gluteal', 31, 54, 1), ('lower-back', 31, 54, 1), ('obliques', 31, 54, 0), -- STRETCH_LYING_SPINAL_TWIST: es gmed / eo
    ('obliques', 31, 56, 1), ('lower-back', 31, 56, 0), -- STRETCH_OBLIQUES: eo / ql
    ('deltoids', 31, 57, 1), ('triceps', 31, 57, 1), ('upper-back', 31, 57, 0), -- STRETCH_OVER_UNDER_SHOULDER: ad md tb / ld sub
    ('chest', 31, 58, 1), -- STRETCH_PECTORAL: pms pmc
    ('gluteal', 31, 59, 1), ('quadriceps', 31, 59, 0), -- STRETCH_PIGEON_POSE: gmax gmed / rf
    ('gluteal', 31, 60, 1), -- STRETCH_PIRIFORMIS: gmed gmax
    ('quadriceps', 31, 61, 1), -- STRETCH_QUAD: rf vas
    ('abs', 31, 62, 1), ('quadriceps', 31, 62, 1), ('chest', 31, 62, 0), ('obliques', 31, 62, 0), -- STRETCH_SCORPION: ra rf / eo pms
    ('deltoids', 31, 63, 1), ('trapezius', 31, 63, 0), -- STRETCH_SHOULDER: pd md / mt rh
    ('obliques', 31, 64, 1), ('lower-back', 31, 64, 0), ('upper-back', 31, 64, 0), -- STRETCH_SIDE: eo / ld ql
    ('adductors', 31, 65, 1), ('hamstring', 31, 65, 0), -- STRETCH_SIDE_LUNGE: add / ham
    ('adductors', 31, 66, 1), ('hamstring', 31, 66, 0), -- STRETCH_SIDE_SPLIT: add / ham
    ('gluteal', 31, 67, 1), -- STRETCH_STANDING_IT_BAND: gmed
    ('adductors', 31, 68, 1), ('hamstring', 31, 68, 1), -- STRETCH_STRADDLE: add ham
    ('triceps', 31, 69, 1), ('upper-back', 31, 69, 0), -- STRETCH_TRICEPS: tb / ld
    ('chest', 31, 70, 1), ('deltoids', 31, 70, 1); -- STRETCH_WALL_CHEST_AND_SHOULDER: pms ad

-- RUN
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('calves', 32, 0, 1), ('quadriceps', 32, 0, 1), ('gluteal', 32, 0, 0), ('hamstring', 32, 0, 0), ('tibialis', 32, 0, 0), -- RUN: gas sol vas / gmax ham ta
    ('calves', 32, 1, 1), ('gluteal', 32, 1, 0), ('hamstring', 32, 1, 0), ('quadriceps', 32, 1, 0), ('tibialis', 32, 1, 0), -- WALK: gas sol / gmax vas ham ta
    ('calves', 32, 2, 1), ('quadriceps', 32, 2, 1), ('gluteal', 32, 2, 0), ('hamstring', 32, 2, 0), ('tibialis', 32, 2, 0), -- JOG: gas sol vas / gmax ham ta
    ('gluteal', 32, 3, 1), ('hamstring', 32, 3, 1), ('quadriceps', 32, 3, 1), ('calves', 32, 3, 0), ('tibialis', 32, 3, 0), -- SPRINT: gmax ham vas / gas ta
    ('calves', 32, 4, 1), ('gluteal', 32, 4, 0), ('hamstring', 32, 4, 0), ('quadriceps', 32, 4, 0), ('tibialis', 32, 4, 0), -- RUN_OR_WALK: gas sol / gmax vas ham ta
    ('calves', 32, 65535, 1), ('quadriceps', 32, 65535, 1), ('gluteal', 32, 65535, 0), ('hamstring', 32, 65535, 0), ('tibialis', 32, 65535, 0); -- generic: gas sol vas / gmax ham ta

-- BANDED_EXERCISES
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('abs', 37, 1, 1), ('obliques', 37, 1, 1), -- AB_TWIST: eo ra
    ('lower-back', 37, 2, 1), ('gluteal', 37, 2, 0), ('hamstring', 37, 2, 0), -- BACK_EXTENSION: es / gmax ham
    ('abs', 37, 3, 1), ('obliques', 37, 3, 1), -- BICYCLE_CRUNCH: eo ra
    ('calves', 37, 4, 1), -- CALF_RAISES: gas sol
    ('gluteal', 37, 6, 1), -- CLAM_SHELLS: gmed
    ('biceps', 37, 7, 1), ('forearm', 37, 7, 0), -- CURL: bb br / brd
    ('abs', 37, 8, 1), ('obliques', 37, 8, 0), -- DEADBUG: ra / eo
    ('gluteal', 37, 9, 1), ('hamstring', 37, 9, 1), ('lower-back', 37, 9, 1), ('adductors', 37, 9, 0), ('forearm', 37, 9, 0), ('quadriceps', 37, 9, 0), ('trapezius', 37, 9, 0), -- DEADLIFT: es gmax ham / vas add ut mt rh wf
    ('gluteal', 37, 10, 1), ('hamstring', 37, 10, 0), -- DONKEY_KICK: gmax / ham
    ('upper-back', 37, 11, 1), ('deltoids', 37, 11, 0), -- EXTERNAL_ROTATION: inf tmi / pd
    ('upper-back', 37, 12, 1), ('deltoids', 37, 12, 0), ('trapezius', 37, 12, 0), -- EXTERNAL_ROTATION_AT_90_DEGREE_ABDUCTION: inf tmi / pd lt
    ('gluteal', 37, 14, 1), -- FIRE_HYDRANT: gmed
    ('chest', 37, 15, 1), ('deltoids', 37, 15, 0), -- FLY: pms / ad
    ('deltoids', 37, 16, 1), ('chest', 37, 16, 0), -- FRONT_RAISE: ad / pmc
    ('gluteal', 37, 17, 1), ('hamstring', 37, 17, 0), -- GLUTE_BRIDGE: gmax / ham
    ('hamstring', 37, 18, 1), -- HAMSTRING_CURLS: ham
    ('abs', 37, 19, 1), ('gluteal', 37, 19, 1), ('obliques', 37, 19, 1), ('hamstring', 37, 19, 0), -- HIGH_PLANK_LEG_LIFTS: gmax ra eo / ham
    ('gluteal', 37, 20, 1), ('hamstring', 37, 20, 0), -- HIP_EXTENSION: gmax / ham
    ('upper-back', 37, 21, 1), ('chest', 37, 21, 0), -- INTERNAL_ROTATION: sub / pms
    ('calves', 37, 22, 1), ('gluteal', 37, 22, 1), ('deltoids', 37, 22, 0), ('quadriceps', 37, 22, 0), -- JUMPING_JACK: gmed gas / vas md
    ('abs', 37, 23, 1), -- KNEELING_CRUNCH: ra
    ('gluteal', 37, 24, 1), -- LATERAL_BAND_WALKS: gmed
    ('deltoids', 37, 25, 1), ('trapezius', 37, 25, 0), -- LATERAL_RAISE: md ad / ut
    ('upper-back', 37, 26, 1), ('biceps', 37, 26, 0), ('deltoids', 37, 26, 0), ('trapezius', 37, 26, 0), -- LATPULL: ld tm / mt lt rh pd bb br
    ('gluteal', 37, 27, 1), -- LEG_ABDUCTION: gmed
    ('adductors', 37, 28, 1), -- LEG_ADDUCTION: add
    ('quadriceps', 37, 29, 1), -- LEG_EXTENSION: vas rf
    ('gluteal', 37, 30, 1), ('quadriceps', 37, 30, 1), ('adductors', 37, 30, 0), ('hamstring', 37, 30, 0), -- LUNGE: vas gmax / add ham
    ('abs', 37, 31, 1), ('obliques', 37, 31, 1), -- PLANK: ra eo
    ('deltoids', 37, 32, 1), ('trapezius', 37, 32, 1), ('upper-back', 37, 32, 0), -- PULL_APART: mt rh pd / inf ut
    ('chest', 37, 33, 1), ('deltoids', 37, 33, 0), ('triceps', 37, 33, 0), -- PUSH_UPS: pms pmc / ad tb
    ('abs', 37, 34, 1), ('obliques', 37, 34, 0), -- REVERSE_CRUNCH: ra / eo
    ('trapezius', 37, 35, 1), ('upper-back', 37, 35, 1), ('biceps', 37, 35, 0), ('deltoids', 37, 35, 0), -- ROW: ld tm mt rh / pd bb br
    ('deltoids', 37, 36, 1), ('trapezius', 37, 36, 0), -- SHOULDER_ABDUCTION: md ad / ut
    ('upper-back', 37, 37, 1), ('deltoids', 37, 37, 0), ('triceps', 37, 37, 0), -- SHOULDER_EXTENSION: ld tm / pd tb
    ('upper-back', 37, 38, 1), ('deltoids', 37, 38, 0), -- SHOULDER_EXTERNAL_ROTATION: inf tmi / pd
    ('deltoids', 37, 39, 1), ('chest', 37, 39, 0), -- SHOULDER_FLEXION_TO_90_DEGREES: ad / pmc
    ('gluteal', 37, 40, 1), ('obliques', 37, 40, 1), ('abs', 37, 40, 0), ('lower-back', 37, 40, 0), -- SIDE_PLANK_LEG_LIFTS: eo gmed / ra ql
    ('gluteal', 37, 42, 1), ('quadriceps', 37, 42, 1), ('adductors', 37, 42, 0), -- SQUAT: vas gmax / add
    ('deltoids', 37, 43, 1), ('gluteal', 37, 43, 1), ('quadriceps', 37, 43, 1), ('adductors', 37, 43, 0), ('trapezius', 37, 43, 0), ('triceps', 37, 43, 0), -- SQUAT_TO_PRESS: vas gmax ad md / add tb ut
    ('triceps', 37, 44, 1), -- TRICEP_EXTENSION: tb
    ('triceps', 37, 45, 1), -- TRICEP_KICKBACK: tb
    ('deltoids', 37, 46, 1), ('trapezius', 37, 46, 1), ('biceps', 37, 46, 0), -- UPRIGHT_ROW: md ut / pd bb
    ('trapezius', 37, 47, 1), ('upper-back', 37, 47, 1), ('deltoids', 37, 47, 0), ('obliques', 37, 47, 0); -- WALL_CRAWL_WITH_EXTERNAL_ROTATION: lt inf / sa md

-- BATTLE_ROPE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('deltoids', 38, 0, 1), ('obliques', 38, 0, 1), ('abs', 38, 0, 0), ('forearm', 38, 0, 0), ('trapezius', 38, 0, 0), -- ALTERNATING_FIGURE_EIGHT: ad md eo / ut wf ra
    ('calves', 38, 1, 1), ('deltoids', 38, 1, 1), ('quadriceps', 38, 1, 1), ('forearm', 38, 1, 0), ('gluteal', 38, 1, 0), ('lower-back', 38, 1, 0), ('obliques', 38, 1, 0), ('trapezius', 38, 1, 0), -- ALTERNATING_JUMP_WAVE: ad vas gas / gmax eo es ut wf
    ('deltoids', 38, 2, 1), ('gluteal', 38, 2, 1), ('quadriceps', 38, 2, 1), ('forearm', 38, 2, 0), ('lower-back', 38, 2, 0), ('obliques', 38, 2, 0), ('trapezius', 38, 2, 0), -- ALTERNATING_KNEELING_TO_STANDING_WAVE: ad vas gmax / eo es ut wf
    ('deltoids', 38, 3, 1), ('gluteal', 38, 3, 1), ('quadriceps', 38, 3, 1), ('forearm', 38, 3, 0), ('lower-back', 38, 3, 0), ('obliques', 38, 3, 0), ('trapezius', 38, 3, 0), -- ALTERNATING_LUNGE_WAVE: ad vas gmax / eo es ut wf
    ('deltoids', 38, 4, 1), ('gluteal', 38, 4, 1), ('quadriceps', 38, 4, 1), ('forearm', 38, 4, 0), ('lower-back', 38, 4, 0), ('obliques', 38, 4, 0), ('trapezius', 38, 4, 0), -- ALTERNATING_SQUAT_WAVE: ad vas gmax / eo es ut wf
    ('deltoids', 38, 5, 1), ('forearm', 38, 5, 0), ('lower-back', 38, 5, 0), ('obliques', 38, 5, 0), ('trapezius', 38, 5, 0), -- ALTERNATING_WAVE: ad / ut eo es wf
    ('deltoids', 38, 6, 1), ('gluteal', 38, 6, 1), ('quadriceps', 38, 6, 1), ('adductors', 38, 6, 0), ('calves', 38, 6, 0), ('forearm', 38, 6, 0), ('lower-back', 38, 6, 0), ('obliques', 38, 6, 0), ('trapezius', 38, 6, 0), -- ALTERNATING_WAVE_WITH_LATERAL_SHUFFLE: ad gmed vas / add gas eo es ut wf
    ('deltoids', 38, 7, 1), ('forearm', 38, 7, 0), ('lower-back', 38, 7, 0), ('obliques', 38, 7, 0), ('trapezius', 38, 7, 0), -- CLAP_WAVE: ad / ut es wf eo
    ('deltoids', 38, 8, 1), ('forearm', 38, 8, 0), ('obliques', 38, 8, 0), ('trapezius', 38, 8, 0), -- DOUBLE_ARM_FIGURE_EIGHT: ad md / eo ut wf
    ('deltoids', 38, 9, 1), ('forearm', 38, 9, 0), ('obliques', 38, 9, 0), ('trapezius', 38, 9, 0), -- DOUBLE_ARM_SIDE_TO_SIDE_SNAKE: ad md / eo ut wf
    ('deltoids', 38, 10, 1), ('forearm', 38, 10, 0), ('lower-back', 38, 10, 0), ('obliques', 38, 10, 0), ('trapezius', 38, 10, 0), -- DOUBLE_ARM_SIDE_WAVE: ad / ut es wf eo
    ('abs', 38, 11, 1), ('deltoids', 38, 11, 1), ('obliques', 38, 11, 1), ('forearm', 38, 11, 0), ('gluteal', 38, 11, 0), ('lower-back', 38, 11, 0), ('quadriceps', 38, 11, 0), ('trapezius', 38, 11, 0), ('upper-back', 38, 11, 0), -- DOUBLE_ARM_SLAM: ad ra eo / ld es ut wf gmax vas
    ('deltoids', 38, 12, 1), ('forearm', 38, 12, 0), ('lower-back', 38, 12, 0), ('obliques', 38, 12, 0), ('trapezius', 38, 12, 0), -- DOUBLE_ARM_WAVE: ad / ut es wf eo
    ('deltoids', 38, 13, 1), ('obliques', 38, 13, 1), ('abs', 38, 13, 0), ('forearm', 38, 13, 0), ('gluteal', 38, 13, 0), ('quadriceps', 38, 13, 0), ('trapezius', 38, 13, 0), -- GRAPPLER_TOSS: eo ad md / vas gmax ut wf ra
    ('deltoids', 38, 14, 1), ('obliques', 38, 14, 1), ('abs', 38, 14, 0), ('forearm', 38, 14, 0), ('gluteal', 38, 14, 0), ('quadriceps', 38, 14, 0), ('trapezius', 38, 14, 0), -- HIP_TOSS: eo ad md / vas gmax ut wf ra
    ('deltoids', 38, 15, 1), ('forearm', 38, 15, 0), ('lower-back', 38, 15, 0), ('obliques', 38, 15, 0), ('trapezius', 38, 15, 0), -- IN_AND_OUT_WAVE: ad / ut es wf eo
    ('deltoids', 38, 16, 1), ('chest', 38, 16, 0), ('forearm', 38, 16, 0), ('lower-back', 38, 16, 0), ('trapezius', 38, 16, 0), -- INSIDE_CIRCLE: ad md / pms ut es wf
    ('calves', 38, 17, 1), ('deltoids', 38, 17, 1), ('quadriceps', 38, 17, 1), ('adductors', 38, 17, 0), ('forearm', 38, 17, 0), ('gluteal', 38, 17, 0), ('trapezius', 38, 17, 0), -- JUMPING_JACKS: md gas vas / ut gmed add wf
    ('deltoids', 38, 18, 1), ('trapezius', 38, 18, 1), ('forearm', 38, 18, 0), ('gluteal', 38, 18, 0), ('lower-back', 38, 18, 0), ('obliques', 38, 18, 0), ('quadriceps', 38, 18, 0), -- OUTSIDE_CIRCLE: md ut / wf es eo gmax vas
    ('deltoids', 38, 19, 1), ('obliques', 38, 19, 1), ('abs', 38, 19, 0), ('forearm', 38, 19, 0), ('trapezius', 38, 19, 0), -- RAINBOW: eo ad md / ra ut wf
    ('deltoids', 38, 20, 1), ('gluteal', 38, 20, 1), ('obliques', 38, 20, 1), ('abs', 38, 20, 0), ('forearm', 38, 20, 0), ('lower-back', 38, 20, 0), -- SIDE_PLANK_WAVE: eo gmed ad md / ra ql wf
    ('deltoids', 38, 21, 1), ('obliques', 38, 21, 1), ('abs', 38, 21, 0), ('forearm', 38, 21, 0), ('trapezius', 38, 21, 0), -- SIDEWINDER: eo ad md / ra ut wf
    ('abs', 38, 22, 1), ('deltoids', 38, 22, 1), ('obliques', 38, 22, 1), ('forearm', 38, 22, 0), ('trapezius', 38, 22, 0), -- SITTING_RUSSIAN_TWIST: eo ra ad / wf ut
    ('deltoids', 38, 23, 1), ('forearm', 38, 23, 0), ('obliques', 38, 23, 0), ('trapezius', 38, 23, 0), -- SNAKE_WAVE: ad md / eo ut wf
    ('calves', 38, 24, 1), ('deltoids', 38, 24, 1), ('gluteal', 38, 24, 1), ('quadriceps', 38, 24, 1), ('forearm', 38, 24, 0), ('hamstring', 38, 24, 0), ('obliques', 38, 24, 0), ('trapezius', 38, 24, 0), -- SPLIT_JACK: ad vas gmax gas / ham eo ut wf
    ('biceps', 38, 25, 1), ('deltoids', 38, 25, 1), ('forearm', 38, 25, 0), ('obliques', 38, 25, 0), ('trapezius', 38, 25, 0), -- STAGE_COACH: ad bb / brd eo ut
    ('deltoids', 38, 26, 1), ('obliques', 38, 26, 1), ('abs', 38, 26, 0), ('forearm', 38, 26, 0), ('gluteal', 38, 26, 0), ('quadriceps', 38, 26, 0), ('trapezius', 38, 26, 0), -- ULTIMATE_WARRIOR: eo ad md / vas gmax ut wf ra
    ('biceps', 38, 27, 1), ('deltoids', 38, 27, 1), ('forearm', 38, 27, 0), ('obliques', 38, 27, 0), ('trapezius', 38, 27, 0), -- UPPER_CUTS: ad bb / brd eo ut
    ('deltoids', 38, 65535, 1), ('forearm', 38, 65535, 0), ('lower-back', 38, 65535, 0), ('obliques', 38, 65535, 0), ('trapezius', 38, 65535, 0); -- generic: ad md / ut eo es wf

-- ELLIPTICAL
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 39, 0, 1), ('quadriceps', 39, 0, 1), ('calves', 39, 0, 0), ('hamstring', 39, 0, 0), -- ELLIPTICAL: vas gmax / ham gas
    ('gluteal', 39, 65535, 1), ('quadriceps', 39, 65535, 1), ('calves', 39, 65535, 0), ('hamstring', 39, 65535, 0); -- generic: vas gmax / ham gas

-- FLOOR_CLIMB
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 40, 0, 1), ('quadriceps', 40, 0, 1), ('calves', 40, 0, 0), ('hamstring', 40, 0, 0), -- FLOOR_CLIMB: vas gmax / ham gas
    ('gluteal', 40, 65535, 1), ('quadriceps', 40, 65535, 1), ('calves', 40, 65535, 0), ('hamstring', 40, 65535, 0); -- generic: vas gmax / ham gas

-- INDOOR_BIKE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('quadriceps', 41, 0, 1), ('calves', 41, 0, 0), ('chest', 41, 0, 0), ('gluteal', 41, 0, 0), ('hamstring', 41, 0, 0), ('triceps', 41, 0, 0), ('upper-back', 41, 0, 0), -- AIR_BIKE: vas / gmax ham gas pms tb ld
    ('quadriceps', 41, 1, 1), ('calves', 41, 1, 0), ('chest', 41, 1, 0), ('gluteal', 41, 1, 0), ('hamstring', 41, 1, 0), ('triceps', 41, 1, 0), ('upper-back', 41, 1, 0), -- ASSAULT_BIKE: vas / gmax ham gas pms tb ld
    ('quadriceps', 41, 3, 1), ('calves', 41, 3, 0), ('gluteal', 41, 3, 0), ('hamstring', 41, 3, 0), -- STATIONARY_BIKE: vas / gmax ham gas
    ('quadriceps', 41, 65535, 1), ('calves', 41, 65535, 0), ('gluteal', 41, 65535, 0), ('hamstring', 41, 65535, 0); -- generic: vas / gmax ham gas

-- LADDER
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('calves', 43, 0, 1), ('quadriceps', 43, 0, 1), ('gluteal', 43, 0, 0), ('hamstring', 43, 0, 0), ('tibialis', 43, 0, 0), -- AGILITY: gas sol vas / gmax ham ta
    ('calves', 43, 1, 1), ('quadriceps', 43, 1, 1), ('gluteal', 43, 1, 0), ('hamstring', 43, 1, 0), ('tibialis', 43, 1, 0), -- SPEED: gas sol vas / gmax ham ta
    ('calves', 43, 65535, 1), ('gluteal', 43, 65535, 0), ('quadriceps', 43, 65535, 0), ('tibialis', 43, 65535, 0); -- generic: gas sol / gmax vas ta

-- SANDBAG
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('deltoids', 44, 0, 1), ('forearm', 44, 0, 0), ('obliques', 44, 0, 0), ('trapezius', 44, 0, 0), -- AROUND_THE_WORLD: md ad / ut eo wf
    ('gluteal', 44, 1, 1), ('quadriceps', 44, 1, 1), ('adductors', 44, 1, 0), ('lower-back', 44, 1, 0), -- BACK_SQUAT: vas gmax / add es
    ('abs', 44, 2, 1), ('obliques', 44, 2, 1), ('deltoids', 44, 2, 0), ('quadriceps', 44, 2, 0), ('upper-back', 44, 2, 0), -- BEAR_CRAWL_PULL_THROUGH: ra eo / ad vas ld
    ('gluteal', 44, 3, 1), ('quadriceps', 44, 3, 1), ('adductors', 44, 3, 0), ('biceps', 44, 3, 0), ('lower-back', 44, 3, 0), -- BEAR_HUG_SQUAT: vas gmax / add es bb
    ('gluteal', 44, 4, 1), ('quadriceps', 44, 4, 1), ('trapezius', 44, 4, 1), ('calves', 44, 4, 0), ('hamstring', 44, 4, 0), ('lower-back', 44, 4, 0), -- CLEAN: vas gmax ut / ham es gas
    ('deltoids', 44, 5, 1), ('gluteal', 44, 5, 1), ('quadriceps', 44, 5, 1), ('trapezius', 44, 5, 1), ('calves', 44, 5, 0), ('hamstring', 44, 5, 0), ('lower-back', 44, 5, 0), ('triceps', 44, 5, 0), -- CLEAN_AND_PRESS: vas gmax ut ad md / ham es gas tb
    ('biceps', 44, 6, 1), ('forearm', 44, 6, 0), -- CURL: bb br / brd
    ('abs', 44, 7, 1), ('biceps', 44, 7, 1), ('forearm', 44, 7, 1), ('lower-back', 44, 7, 0), ('trapezius', 44, 7, 0), -- FRONT_CARRY: bb wf ra / es ut
    ('gluteal', 44, 8, 1), ('quadriceps', 44, 8, 1), ('adductors', 44, 8, 0), ('biceps', 44, 8, 0), ('lower-back', 44, 8, 0), -- FRONT_SQUAT: vas gmax / add es bb
    ('gluteal', 44, 9, 1), ('quadriceps', 44, 9, 1), ('adductors', 44, 9, 0), ('hamstring', 44, 9, 0), -- LUNGE: vas gmax / add ham
    ('deltoids', 44, 10, 1), ('trapezius', 44, 10, 0), ('triceps', 44, 10, 0), -- OVERHEAD_PRESS: ad md / tb ut
    ('abs', 44, 11, 1), ('obliques', 44, 11, 1), ('deltoids', 44, 11, 0), ('upper-back', 44, 11, 0), -- PLANK_PULL_THROUGH: ra eo / ad ld
    ('gluteal', 44, 12, 1), ('quadriceps', 44, 12, 1), ('adductors', 44, 12, 0), ('hamstring', 44, 12, 0), ('obliques', 44, 12, 0), -- ROTATIONAL_LUNGE: vas gmax / add ham eo
    ('trapezius', 44, 13, 1), ('upper-back', 44, 13, 1), ('biceps', 44, 13, 0), ('deltoids', 44, 13, 0), ('lower-back', 44, 13, 0), -- ROW: ld tm mt rh / pd bb br es
    ('abs', 44, 14, 1), ('obliques', 44, 14, 1), -- RUSSIAN_TWIST: eo ra
    ('gluteal', 44, 15, 1), ('lower-back', 44, 15, 1), ('quadriceps', 44, 15, 1), ('abs', 44, 15, 0), ('biceps', 44, 15, 0), ('hamstring', 44, 15, 0), ('trapezius', 44, 15, 0), -- SHOULDERING: vas gmax es / ham ut bb ra
    ('gluteal', 44, 16, 1), ('hamstring', 44, 16, 1), ('obliques', 44, 16, 1), ('abs', 44, 16, 0), ('lower-back', 44, 16, 0), -- SHOVELING: gmax ham eo / es ra
    ('adductors', 44, 17, 1), ('gluteal', 44, 17, 1), ('quadriceps', 44, 17, 1), ('hamstring', 44, 17, 0), -- SIDE_LUNGE: vas gmax add / ham
    ('gluteal', 44, 18, 1), ('hamstring', 44, 18, 1), ('quadriceps', 44, 18, 1), ('calves', 44, 18, 0), ('tibialis', 44, 18, 0), -- SPRINT: gmax ham vas / gas ta
    ('gluteal', 44, 19, 1), ('quadriceps', 44, 19, 1), ('adductors', 44, 19, 0), ('biceps', 44, 19, 0), ('lower-back', 44, 19, 0); -- ZERCHER_SQUAT: vas gmax / add es bb

-- SLED
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('quadriceps', 45, 0, 1), ('calves', 45, 0, 0), ('gluteal', 45, 0, 0), -- BACKWARD_DRAG: vas / gas gmax
    ('chest', 45, 1, 1), ('deltoids', 45, 1, 0), ('triceps', 45, 1, 0), -- CHEST_PRESS: pms pmc / ad tb
    ('calves', 45, 2, 1), ('gluteal', 45, 2, 1), ('hamstring', 45, 2, 1), ('quadriceps', 45, 2, 0), -- FORWARD_DRAG: gmax ham gas / vas
    ('calves', 45, 3, 1), ('gluteal', 45, 3, 1), ('quadriceps', 45, 3, 1), ('hamstring', 45, 3, 0), -- LOW_PUSH: vas gmax gas / ham
    ('calves', 45, 4, 1), ('gluteal', 45, 4, 1), ('quadriceps', 45, 4, 1), ('hamstring', 45, 4, 0), -- PUSH: vas gmax gas / ham
    ('trapezius', 45, 5, 1), ('upper-back', 45, 5, 1), ('biceps', 45, 5, 0), ('deltoids', 45, 5, 0), -- ROW: ld tm mt rh / pd bb br
    ('forearm', 45, 6, 1), ('trapezius', 45, 6, 1), ('upper-back', 45, 6, 1), ('biceps', 45, 6, 0), ('deltoids', 45, 6, 0), ('gluteal', 45, 6, 0), ('hamstring', 45, 6, 0), ('lower-back', 45, 6, 0), ('quadriceps', 45, 6, 0), -- PULL: ld tm mt rh wf / pd bb br es vas gmax ham
    ('calves', 45, 65535, 1), ('gluteal', 45, 65535, 1), ('quadriceps', 45, 65535, 1), ('hamstring', 45, 65535, 0); -- generic: vas gmax gas / ham

-- SLEDGE_HAMMER
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('forearm', 46, 0, 1), ('obliques', 46, 0, 1), ('upper-back', 46, 0, 1), ('abs', 46, 0, 0), ('deltoids', 46, 0, 0), ('triceps', 46, 0, 0), -- LATERAL_SWING: eo ld wf / ra pd tb
    ('abs', 46, 1, 1), ('forearm', 46, 1, 1), ('upper-back', 46, 1, 1), ('deltoids', 46, 1, 0), ('obliques', 46, 1, 0), ('triceps', 46, 1, 0), -- HAMMER_SLAM: ld tm ra wf / eo pd tb
    ('abs', 46, 65535, 1), ('forearm', 46, 65535, 1), ('upper-back', 46, 65535, 1), ('deltoids', 46, 65535, 0), ('obliques', 46, 65535, 0), ('triceps', 46, 65535, 0); -- generic: ld tm ra wf / eo pd tb

-- STAIR_STEPPER
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 47, 0, 1), ('quadriceps', 47, 0, 1), ('calves', 47, 0, 0), ('hamstring', 47, 0, 0), -- STAIR_STEPPER: vas gmax / ham gas
    ('gluteal', 47, 65535, 1), ('quadriceps', 47, 65535, 1), ('calves', 47, 65535, 0), ('hamstring', 47, 65535, 0); -- generic: vas gmax / ham gas

-- SUSPENSION
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('chest', 49, 0, 1), ('abs', 49, 0, 0), ('deltoids', 49, 0, 0), -- CHEST_FLY: pms / ad ra
    ('chest', 49, 1, 1), ('abs', 49, 1, 0), ('deltoids', 49, 1, 0), ('triceps', 49, 1, 0), -- CHEST_PRESS: pms pmc / ad tb ra
    ('abs', 49, 2, 1), ('obliques', 49, 2, 0), ('quadriceps', 49, 2, 0), -- CRUNCH: ra / eo rf
    ('biceps', 49, 3, 1), ('forearm', 49, 3, 0), -- CURL: bb br / brd
    ('chest', 49, 4, 1), ('triceps', 49, 4, 1), ('deltoids', 49, 4, 0), -- DIP: pms tb / ad
    ('deltoids', 49, 5, 1), ('trapezius', 49, 5, 1), ('upper-back', 49, 5, 0), -- FACE_PULL: pd mt lt rh / inf tmi
    ('gluteal', 49, 6, 1), ('hamstring', 49, 6, 1), -- GLUTE_BRIDGE: ham gmax
    ('hamstring', 49, 7, 1), ('gluteal', 49, 7, 0), -- HAMSTRING_CURL: ham / gmax
    ('obliques', 49, 8, 1), ('upper-back', 49, 8, 1), ('abs', 49, 8, 0), -- HIP_DROP: eo ld / ra
    ('calves', 49, 10, 1), ('gluteal', 49, 10, 1), ('quadriceps', 49, 10, 1), ('hamstring', 49, 10, 0), -- KNEE_DRIVE_JUMP: vas gmax gas / ham rf
    ('abs', 49, 11, 1), ('obliques', 49, 11, 0), ('quadriceps', 49, 11, 0), -- KNEE_TO_CHEST: ra / eo rf
    ('upper-back', 49, 12, 1), ('abs', 49, 12, 0), ('triceps', 49, 12, 0), -- LAT_PULLOVER: ld tm / tb ra
    ('gluteal', 49, 13, 1), ('quadriceps', 49, 13, 1), ('adductors', 49, 13, 0), ('hamstring', 49, 13, 0), -- LUNGE: vas gmax / add ham
    ('abs', 49, 14, 1), ('obliques', 49, 14, 0), ('quadriceps', 49, 14, 0), -- MOUNTAIN_CLIMBER: ra / eo rf
    ('abs', 49, 15, 1), ('obliques', 49, 15, 1), ('quadriceps', 49, 15, 0), -- PENDULUM: eo ra / rf
    ('abs', 49, 16, 1), ('obliques', 49, 16, 1), -- PIKE: ra eo
    ('abs', 49, 17, 1), ('obliques', 49, 17, 1), -- PLANK: ra eo
    ('trapezius', 49, 18, 1), ('upper-back', 49, 18, 1), ('biceps', 49, 18, 0), ('deltoids', 49, 18, 0), ('obliques', 49, 18, 0), -- POWER_PULL: ld tm mt rh / pd bb br eo
    ('upper-back', 49, 19, 1), ('biceps', 49, 19, 0), ('deltoids', 49, 19, 0), ('trapezius', 49, 19, 0), -- PULL_UP: ld tm / mt lt rh pd bb br
    ('chest', 49, 20, 1), ('abs', 49, 20, 0), ('deltoids', 49, 20, 0), ('triceps', 49, 20, 0), -- PUSH_UP: pms pmc / ad tb ra
    ('gluteal', 49, 21, 1), ('hamstring', 49, 21, 1), ('abs', 49, 21, 0), ('quadriceps', 49, 21, 0), -- REVERSE_MOUNTAIN_CLIMBER: gmax ham / rf ra
    ('gluteal', 49, 22, 1), ('hamstring', 49, 22, 1), ('lower-back', 49, 22, 0), -- REVERSE_PLANK: gmax ham / es
    ('abs', 49, 23, 1), ('obliques', 49, 23, 0), ('upper-back', 49, 23, 0), -- ROLLOUT: ra / eo ld
    ('trapezius', 49, 24, 1), ('upper-back', 49, 24, 1), ('biceps', 49, 24, 0), ('deltoids', 49, 24, 0), -- ROW: ld tm mt rh / pd bb br
    ('adductors', 49, 25, 1), ('gluteal', 49, 25, 1), ('quadriceps', 49, 25, 1), ('hamstring', 49, 25, 0), -- SIDE_LUNGE: vas gmax add / ham
    ('gluteal', 49, 26, 1), ('obliques', 49, 26, 1), ('abs', 49, 26, 0), ('lower-back', 49, 26, 0), -- SIDE_PLANK: eo gmed / ra ql
    ('gluteal', 49, 27, 1), ('hamstring', 49, 27, 1), ('adductors', 49, 27, 0), ('lower-back', 49, 27, 0), -- SINGLE_LEG_DEADLIFT: ham gmax / es add
    ('gluteal', 49, 28, 1), ('quadriceps', 49, 28, 1), ('adductors', 49, 28, 0), ('hamstring', 49, 28, 0), -- SINGLE_LEG_SQUAT: vas gmax / add ham
    ('abs', 49, 29, 1), ('obliques', 49, 29, 0), ('quadriceps', 49, 29, 0), -- SIT_UP: ra / eo rf
    ('gluteal', 49, 31, 1), ('quadriceps', 49, 31, 1), ('adductors', 49, 31, 0), -- SQUAT: vas gmax / add
    ('calves', 49, 32, 1), ('gluteal', 49, 32, 1), ('quadriceps', 49, 32, 1), ('hamstring', 49, 32, 0), -- SQUAT_JUMP: vas gmax gas / ham
    ('triceps', 49, 33, 1), ('abs', 49, 33, 0), -- TRICEP_PRESS: tb / ra
    ('deltoids', 49, 34, 1), ('trapezius', 49, 34, 1), ('upper-back', 49, 34, 0); -- Y_FLY: lt mt md / inf

-- TIRE
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('gluteal', 50, 0, 1), ('hamstring', 50, 0, 1), ('lower-back', 50, 0, 1), ('quadriceps', 50, 0, 1), ('biceps', 50, 0, 0), ('calves', 50, 0, 0), ('chest', 50, 0, 0), ('deltoids', 50, 0, 0), ('forearm', 50, 0, 0), ('trapezius', 50, 0, 0), ('triceps', 50, 0, 0), ('upper-back', 50, 0, 0), -- FLIP: gmax ham vas es / ut bb ld pms ad tb wf gas
    ('gluteal', 50, 65535, 1), ('hamstring', 50, 65535, 1), ('lower-back', 50, 65535, 1), ('quadriceps', 50, 65535, 1), ('biceps', 50, 65535, 0), ('calves', 50, 65535, 0), ('chest', 50, 65535, 0), ('deltoids', 50, 65535, 0), ('forearm', 50, 65535, 0), ('trapezius', 50, 65535, 0), ('triceps', 50, 65535, 0), ('upper-back', 50, 65535, 0); -- generic: gmax ham vas es / ut bb ld pms ad tb wf gas

-- RUN_INDOOR
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('calves', 52, 0, 1), ('quadriceps', 52, 0, 1), ('gluteal', 52, 0, 0), ('hamstring', 52, 0, 0), ('tibialis', 52, 0, 0), -- INDOOR_TRACK_RUN: gas sol vas / gmax ham ta
    ('calves', 52, 1, 1), ('quadriceps', 52, 1, 1), ('gluteal', 52, 1, 0), ('hamstring', 52, 1, 0), ('tibialis', 52, 1, 0), -- TREADMILL: gas sol vas / gmax ham ta
    ('calves', 52, 65535, 1), ('quadriceps', 52, 65535, 1), ('gluteal', 52, 65535, 0), ('hamstring', 52, 65535, 0), ('tibialis', 52, 65535, 0); -- generic: gas sol vas / gmax ham ta

-- BIKE_OUTDOOR
INSERT INTO MUSCLE_EXERCISE (muscle, exercise_category, exercise_id, is_primary) VALUES
    ('quadriceps', 53, 0, 1), ('calves', 53, 0, 0), ('gluteal', 53, 0, 0), ('hamstring', 53, 0, 0), -- BIKE: vas / gmax ham gas
    ('quadriceps', 53, 65535, 1), ('calves', 53, 65535, 0), ('gluteal', 53, 65535, 0), ('hamstring', 53, 65535, 0); -- generic: vas / gmax ham gas
