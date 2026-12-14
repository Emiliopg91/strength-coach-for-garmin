use std::{
    fs::{self, File, OpenOptions},
    sync::OnceLock,
    thread,
    time::{Duration, Instant},
};

use crate::utils::constants;

const KILL_GRACE_PERIOD: Duration = Duration::from_secs(3);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

static LOCK_FILE_HANDLE: OnceLock<File> = OnceLock::new();

pub struct SingleInstance {}

impl SingleInstance {
    fn is_app_running() -> (bool, File) {
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(&*constants::LOCK_FILE)
            .expect("Could not open lock file");

        let locked = file.try_lock().is_ok();

        (!locked, file)
    }

    pub fn acquire() {
        let (running, file) = SingleInstance::is_app_running();
        if running {
            let previous_pid = fs::read_to_string(&*constants::PID_FILE)
                .ok()
                .and_then(|content| content.trim().parse::<u32>().ok());

            if let Some(pid) = previous_pid {
                println!("Stopping previous running instance with PID {}", pid);
                process::request_stop(pid);
            }

            let deadline = Instant::now() + KILL_GRACE_PERIOD;
            let mut acquired = false;
            while Instant::now() < deadline {
                if file.try_lock().is_ok() {
                    acquired = true;
                    break;
                }
                thread::sleep(POLL_INTERVAL);
            }

            if !acquired {
                if let Some(pid) = previous_pid {
                    process::kill(pid);
                }
                let _ = file.lock();
            }
        }

        let _ = fs::write(&*constants::PID_FILE, constants::PID.to_string());

        // Keep the file open for the process lifetime: dropping it would release the lock.
        let _ = LOCK_FILE_HANDLE.set(file);

        #[cfg(windows)]
        process::accept_stop_requests();
    }
}

#[cfg(windows)]
pub use process::wait_for_stop_request;

#[cfg(target_os = "linux")]
mod process {
    /// Asks the process `pid` to end.
    pub fn request_stop(pid: u32) {
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    }

    pub fn kill(pid: u32) {
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    }
}

/// Windows has no signals: the running instance waits on a named event that a new one sets.
#[cfg(windows)]
mod process {
    use std::{
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        sync::OnceLock,
    };

    use windows::{
        Win32::{
            Foundation::{HANDLE, WAIT_OBJECT_0},
            System::Threading::{
                CreateEventW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, OpenProcess,
                PROCESS_TERMINATE, ResetEvent, SetEvent, TerminateProcess, WaitForSingleObject,
            },
        },
        core::{Owned, PCWSTR, w},
    };

    /// Only seen by the programs of the session of the user.
    const STOP_EVENT: PCWSTR = w!("Local\\strength-coach-for-garmin-stop");

    static STOP_EVENT_HANDLE: OnceLock<OwnedHandle> = OnceLock::new();

    /// Asks the running instance to end, whichever its PID is.
    pub fn request_stop(_pid: u32) {
        // Missing if the instance is still starting: it is killed after the grace period
        if let Ok(event) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, STOP_EVENT) } {
            let event = unsafe { Owned::new(event) };
            let _ = unsafe { SetEvent(*event) };
        }
    }

    pub fn kill(pid: u32) {
        if let Ok(process) = unsafe { OpenProcess(PROCESS_TERMINATE, false, pid) } {
            let process = unsafe { Owned::new(process) };
            let _ = unsafe { TerminateProcess(*process, 1) };
        }
    }

    /// Creates the event the next instance sets to take over from this one.
    pub fn accept_stop_requests() {
        if let Ok(event) = unsafe { CreateEventW(None, false, false, STOP_EVENT) } {
            // It may still be the event of the previous instance, set to stop that one
            let _ = unsafe { ResetEvent(event) };
            let _ = STOP_EVENT_HANDLE.set(unsafe { OwnedHandle::from_raw_handle(event.0) });
        }
    }

    /// Blocks until another instance asks this one to end. Returns whether it did: `false` if it
    /// can't be waited for.
    pub fn wait_for_stop_request() -> bool {
        STOP_EVENT_HANDLE.get().is_some_and(|event| unsafe {
            WaitForSingleObject(HANDLE(event.as_raw_handle()), INFINITE) == WAIT_OBJECT_0
        })
    }
}
