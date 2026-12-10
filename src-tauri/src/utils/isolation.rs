//! Runs that must never reach the world of the user: tests, and the PGO workload the release binary
//! runs. They don't read nor write the Garmin Connect credentials, so they never log in, don't show
//! notifications and only reach the virtual MTP devices tests register, never a plugged watch.

use std::sync::atomic::{AtomicBool, Ordering};

static ISOLATED: AtomicBool = AtomicBool::new(false);

/// Isolates this process. Called before anything that could reach the world is created.
pub fn isolate() {
    ISOLATED.store(true, Ordering::Relaxed);
}

pub fn is_isolated() -> bool {
    cfg!(test) || ISOLATED.load(Ordering::Relaxed)
}
