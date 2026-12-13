use crate::fit::FitFile;

pub mod connect;
pub mod mtp;

/// Outcome of downloading activities from a watch or from Connect.
#[derive(Default)]
pub struct DownloadedFiles {
    pub files: Vec<FitFile>,
    /// What could not be downloaded: names of files of the watch or ids of Connect activities.
    pub failed: Vec<String>,
}
