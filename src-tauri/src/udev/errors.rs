use std::process::ExitStatus;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum UdevError {
    #[error("Error running the udev rules installation: {0}")]
    Run(#[from] std::io::Error),
    #[error("The udev rules installation failed: {0}")]
    Failed(ExitStatus),
    #[error("Incorrect password")]
    WrongPassword,
}

pub type Result<T> = std::result::Result<T, UdevError>;
