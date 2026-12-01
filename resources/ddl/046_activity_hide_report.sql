-- Activities kept and viewable, but left out of the progression report

ALTER TABLE ACTIVITY ADD COLUMN hide_report BOOLEAN NOT NULL DEFAULT FALSE;
