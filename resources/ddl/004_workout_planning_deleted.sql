-- Schedules of deleted plans, to remove them from Connect once it can be reached.

CREATE TABLE WORKOUT_PLANNING_DELETED (
    connect_id TEXT PRIMARY KEY NOT NULL -- Connect schedule id the plan had
);
