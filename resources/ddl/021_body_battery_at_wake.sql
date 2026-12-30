-- The Body Battery on waking up is no longer kept, only the latest level of each day.

ALTER TABLE HEALTH DROP COLUMN body_battery_at_wake;
