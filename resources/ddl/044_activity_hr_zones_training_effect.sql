-- Heart rate zones of the whole activity as the device computed them, and its Training Effect

ALTER TABLE ACTIVITY_DATA ADD COLUMN hr_zones BLOB;

ALTER TABLE ACTIVITY ADD COLUMN aerobic_effect REAL;
ALTER TABLE ACTIVITY ADD COLUMN anaerobic_effect REAL;

-- The zones carry it as the upper boundary of the last one
ALTER TABLE ACTIVITY DROP COLUMN max_hr;
