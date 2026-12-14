-- Dumbbells held at once in the exercises that don't follow the rule: one if unilateral, else two.

ALTER TABLE EXERCISE_EQUIPMENT ADD COLUMN dumbbells INTEGER CHECK (dumbbells IN (1, 2)); -- NULL to follow it
