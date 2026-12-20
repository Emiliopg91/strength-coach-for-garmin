-- Sets that were the personal record of their exercise at the time of their activity, even if beaten
-- later. The existing ones are computed by the update function of this version, in lib.rs.

ALTER TABLE ACTIVITY_STEP ADD COLUMN was_pr BOOLEAN NOT NULL DEFAULT FALSE;
