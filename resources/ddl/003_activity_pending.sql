-- Activities whose download failed, to ask for them again on the next import from the same origin.

CREATE TABLE ACTIVITY_PENDING (
    device   TEXT NOT NULL, -- Origin: the watch plugged in by USB, or the Connect pseudo-device
    activity TEXT NOT NULL, -- File name on the watch, or activity id on Connect

    PRIMARY KEY (device, activity),
    FOREIGN KEY (device) REFERENCES DEVICE(serial)
);
