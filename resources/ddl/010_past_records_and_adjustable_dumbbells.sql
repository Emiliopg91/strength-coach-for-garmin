-- Past personal records, intensity and performance of the sets, and weights of the adjustable dumbbells

-- Sets that were the personal record of their exercise at the time of their activity, even if beaten
-- later. The existing ones are computed by the update function of this version, in lib.rs.
ALTER TABLE ACTIVITY_STEP ADD COLUMN was_pr BOOLEAN NOT NULL DEFAULT FALSE;

-- Weight of the set as a percentage of the estimated 1RM of its exercise as of the activity, NULL
-- without one. Computed for the existing sets by the same update function.
ALTER TABLE ACTIVITY_STEP ADD COLUMN intensity INTEGER;

-- 1RM estimated from the weight and reps of the set as a percentage of the one of its exercise as of
-- the activity, NULL without one. Computed for the existing sets by the same update function.
ALTER TABLE ACTIVITY_STEP ADD COLUMN performance INTEGER;

-- Weights that can be selected on the adjustable dumbbells, in hundredths of a kg. The weight of
-- their EQUIPMENT is the heaviest of them.
CREATE TABLE EQUIPMENT_WEIGHT(
    equipment INTEGER NOT NULL REFERENCES EQUIPMENT(id) ON DELETE CASCADE,
    weight INTEGER NOT NULL CHECK (weight > 0),
    PRIMARY KEY (equipment, weight)
);
