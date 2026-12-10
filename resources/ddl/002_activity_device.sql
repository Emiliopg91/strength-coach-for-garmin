-- Queue of activity edits to send to Connect and to the device that recorded each activity.

CREATE TABLE ACTIVITY_DEVICE (
    activity INTEGER NOT NULL,
    device   TEXT NOT NULL,
    pending  BOOLEAN NOT NULL DEFAULT TRUE,

    PRIMARY KEY (activity, device),
    FOREIGN KEY (activity) REFERENCES ACTIVITY(date) ON DELETE CASCADE,
    FOREIGN KEY (device) REFERENCES DEVICE(serial)
);

CREATE INDEX ACTIVITY_DEVICE_DEVICE ON ACTIVITY_DEVICE(device);
