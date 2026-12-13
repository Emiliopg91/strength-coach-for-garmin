use std::{collections::HashMap, time::Instant};

use bytes::Bytes;
use mtp_rs::{MtpDevice, MtpDeviceInfo, NewObjectInfo, ObjectHandle, ObjectInfo, Storage};
use tauri_plugin_log::log::{debug, error, info};

use crate::{
    dao::device::Device,
    fit::FitFile,
    garmin::{
        DownloadedFiles,
        mtp::errors::{MtpError, Result},
    },
    utils::{constants, isolation::is_isolated},
};

#[cfg(debug_assertions)]
pub mod dump;
pub mod errors;

/// Access to the files of the watches plugged in by USB. Each operation opens the device and closes
/// it at the end, except between `hold` and `release`.
#[derive(Default)]
pub struct MtpClient {
    /// Serial of the device whose session is kept open from one operation to the next
    held: Option<String>,
    /// Session of the held device, once an operation opened it
    session: Option<Session>,
}

/// Vendor id mtp-rs reports for its virtual devices (feature `virtual-device`).
const VIRTUAL_VENDOR_ID: u16 = 0xFFFF;

/// Whether the app may reach the listed device `info`. Isolated runs, as tests, only reach the
/// virtual devices tests register, never the watches plugged in the machine.
fn is_reachable(info: &MtpDeviceInfo) -> bool {
    !is_isolated() || info.vendor_id == VIRTUAL_VENDOR_ID
}

/// Whether the listed device `info` is a Garmin one, judged without opening (claiming) it. In tests,
/// any virtual device: whether it reports itself as Garmin is checked once opened.
fn is_garmin(info: &MtpDeviceInfo) -> bool {
    if cfg!(test) {
        info.vendor_id == VIRTUAL_VENDOR_ID
    } else {
        info.vendor_id == constants::MTP_GARMIN_VENDOR_ID
    }
}

/// True for regular files with a `.fit` extension (case-insensitive); skips folders and anything else.
fn is_fit_file(obj: &ObjectInfo) -> bool {
    obj.is_file()
        && obj
            .filename
            .rsplit_once('.')
            .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("fit"))
}

/// Finds the connected device with serial number `serial` and opens it. The caller must `close()` it.
async fn open_device(serial: &str) -> Result<MtpDevice> {
    let devices_info = MtpDevice::list_devices().map_err(MtpError::ListDevices)?;
    let device_info = devices_info
        .iter()
        .find(|d| is_reachable(d) && d.serial_number.as_deref() == Some(serial))
        .ok_or_else(|| MtpError::MissingDevice(serial.to_string()))?;

    let device = MtpDevice::builder()
        .use_object_prop_list(false)
        .open_by_location(device_info.location_id)
        .await
        .map_err(|e| MtpError::OpenDevice(device_info.location_id, e))?;
    info!(
        "Found device {} {} with S/N {}",
        device.device_info().manufacturer,
        device.device_info().model,
        serial
    );

    Ok(device)
}

/// An open device with what is known of its `GARMIN` folder, so that each folder is only listed once:
/// that takes a request per file. Only the app changes the files meanwhile, as the device processes
/// those uploaded once unplugged.
struct Session {
    serial: String,
    device: MtpDevice,
    storage: Storage,
    /// Children of the `GARMIN` folder, once listed
    root: Option<Vec<ObjectInfo>>,
    /// Objects of each `GARMIN/<folder>` listed
    folders: HashMap<String, Vec<ObjectInfo>>,
    /// Whether some file failed: the session isn't reused, in case it was left in a bad state
    failed: bool,
}

impl Session {
    /// Opens the device with serial number `serial` on its first storage.
    async fn open(serial: &str) -> Result<Self> {
        let device = open_device(serial).await?;
        let storage = match device.storages().await {
            Ok(storages) => storages
                .into_iter()
                .next()
                .ok_or_else(|| MtpError::NoStorageDevice(serial.to_string())),
            Err(e) => Err(MtpError::Storage(e)),
        };
        match storage {
            Ok(storage) => Ok(Self {
                serial: serial.to_string(),
                device,
                storage,
                root: None,
                folders: HashMap::new(),
                failed: false,
            }),
            Err(e) => {
                let _ = device.close().await;
                Err(e)
            }
        }
    }

    async fn close(self) {
        let _ = self.device.close().await;
    }

    /// Looks up the `GARMIN/<folder>` folder.
    async fn find_folder(&mut self, folder: &str) -> Result<ObjectHandle> {
        if self.root.is_none() {
            debug!("Entering into GARMIN folder...");
            let objs = list_objects(&self.storage, None).await?;
            let root = find_named(&objs, constants::MTP_GARMIN_ROOT_FOLDER, &self.serial)?;
            self.root = Some(list_objects(&self.storage, Some(root)).await?);
        }

        debug!("Entering into GARMIN/{} folder...", folder);
        find_named(
            self.root.as_deref().unwrap_or_default(),
            folder,
            &self.serial,
        )
    }

    /// Objects inside `GARMIN/<folder>`.
    async fn list_folder(&mut self, folder: &str) -> Result<&mut Vec<ObjectInfo>> {
        if !self.folders.contains_key(folder) {
            let handle = self.find_folder(folder).await?;
            let objs = list_objects(&self.storage, Some(handle)).await?;
            self.folders.insert(folder.to_string(), objs);
        }
        Ok(self.folders.get_mut(folder).expect("just listed"))
    }

    /// Downloads into memory the `.FIT` files of `GARMIN/<folder>` for which `keep` holds.
    async fn download_fit_files(
        &mut self,
        folder: &str,
        keep: impl Fn(&ObjectInfo) -> bool,
    ) -> Result<DownloadedFiles> {
        info!("Listing files...");
        let mut objs = self.list_folder(folder).await?.clone();

        objs.retain(is_fit_file);
        info!("Found {} files", objs.len());
        objs.retain(keep);

        if objs.is_empty() {
            info!("No pending files to download");
            return Ok(DownloadedFiles::default());
        }

        info!("Pending {} files", objs.len());
        let downloaded = download_files(&self.storage, objs).await;
        self.failed |= !downloaded.failed.is_empty();
        Ok(downloaded)
    }
}

/// Lists the objects directly under `parent` (`None` is the storage root).
async fn list_objects(storage: &Storage, parent: Option<ObjectHandle>) -> Result<Vec<ObjectInfo>> {
    storage
        .list_objects(parent)
        .await
        .map_err(MtpError::ListFiles)
}

/// Handle of the object named `name` among `objs`, of the device `serial`.
fn find_named(objs: &[ObjectInfo], name: &str, serial: &str) -> Result<ObjectHandle> {
    objs.iter()
        .find(|oi| oi.filename == name)
        .map(|oi| oi.handle)
        .ok_or_else(|| MtpError::NoStorageDevice(serial.to_string()))
}

/// Downloads `objs` into memory. A file that fails to download is logged and left out.
async fn download_files(storage: &Storage, objs: Vec<ObjectInfo>) -> DownloadedFiles {
    info!("Downloading files...");
    let t0 = Instant::now();
    let mut size = 0_f64;
    let mut files = Vec::new();
    let mut failed = Vec::new();
    for obj in objs {
        match storage.download_to_vec(obj.handle).await {
            Ok(bytes) => {
                size += bytes.len() as f64;
                files.push(FitFile::new(obj.filename, bytes));
            }
            Err(e) => {
                error!("Error downloading file {}: {}", obj.filename, e);
                failed.push(obj.filename);
            }
        }
    }

    let elapsed_secs = t0.elapsed().as_secs_f64();
    info!(
        "{} files downloaded in {:.3}s ({:.2} MB/s)",
        files.len(),
        elapsed_secs,
        (size / (1024 * 1024) as f64) / elapsed_secs
    );

    DownloadedFiles { files, failed }
}

/// Deletes a file from MTP storage.
async fn delete_file(storage: &Storage, obj: ObjectInfo) -> Result<()> {
    info!("Deleting file {}...", obj.filename);
    let t0 = Instant::now();
    match storage.delete(obj.handle).await {
        Ok(()) => {
            let elapsed_secs = t0.elapsed().as_secs_f64();
            info!("File deleted in {:.3}s", elapsed_secs,);
            Ok(())
        }
        Err(e) => {
            error!("Error deleting file {}: {}", obj.filename, e);
            Err(MtpError::DeleteFile(obj.filename, e))
        }
    }
}

/// Uploads `data` as the file `filename` into the folder `parent` on `storage` and returns the new
/// handle. MTP cannot overwrite, so any file with the same name among `existing`, the objects of
/// `parent`, is deleted first.
async fn upload_file(
    storage: &Storage,
    parent: ObjectHandle,
    existing: &[ObjectInfo],
    filename: &str,
    data: Vec<u8>,
) -> Result<ObjectHandle> {
    for obj in existing
        .iter()
        .filter(|o| o.is_file() && o.filename == filename)
    {
        info!("Replacing existing file {}", filename);
        storage
            .delete(obj.handle)
            .await
            .map_err(|e| MtpError::DeleteFile(filename.to_string(), e))?;
    }

    info!("Uploading file {} ({} bytes)...", filename, data.len());
    let t0 = Instant::now();
    let new_info = NewObjectInfo::file(filename.to_string(), data.len() as u64);
    let stream = futures_util::stream::iter([Ok(Bytes::from(data))]);
    match storage.upload(Some(parent), new_info, stream).await {
        Ok(handle) => {
            info!(
                "File {} uploaded in {:.3}s",
                filename,
                t0.elapsed().as_secs_f64()
            );
            Ok(handle)
        }
        Err(e) => {
            // Don't leave a truncated file behind for the device to choke on.
            if let Some(partial) = e.partial {
                let _ = storage.delete(partial).await;
            }
            Err(MtpError::UploadFile(filename.to_string(), e))
        }
    }
}

impl MtpClient {
    /// Keeps the device `serial` open from its next operation until `release`, to run several in a
    /// row without opening it and listing its folders for each one.
    pub async fn hold(&mut self, serial: &str) {
        self.release().await;
        self.held = Some(serial.to_string());
    }

    /// Closes the device kept open by `hold`, if any.
    pub async fn release(&mut self) {
        self.held = None;
        if let Some(session) = self.session.take() {
            session.close().await;
        }
    }

    /// Runs `f` on the device with serial number `serial`, then closes it, however `f` ends, unless
    /// it is held. A held device is also closed on failure, for the next operation to start afresh.
    async fn with_session<T>(
        &mut self,
        serial: &str,
        f: impl AsyncFnOnce(&mut Session) -> Result<T>,
    ) -> Result<T> {
        let held = self.held.as_deref() == Some(serial);
        let open = if held { self.session.take() } else { None };
        let mut session = match open {
            Some(session) => session,
            None => Session::open(serial).await?,
        };

        let result = f(&mut session).await;

        if held && result.is_ok() && !session.failed {
            self.session = Some(session);
        } else {
            session.close().await;
        }
        result
    }

    /// Lists MTP devices currently connected over USB, filtered to Garmin ones. A device that can't
    /// be opened is logged and left out.
    pub async fn get_connected_devices(&self) -> Result<Vec<Device>> {
        let mut res = Vec::new();

        let devices = MtpDevice::list_devices().map_err(MtpError::ListDevices)?;

        for device_info in devices {
            // Skip non-Garmin devices without opening (claiming) them.
            if !is_garmin(&device_info) {
                continue;
            }

            // One that can't be opened (busy, or unplugged meanwhile) is left out, not the others
            let device = match MtpDevice::open_by_location(device_info.location_id).await {
                Ok(device) => device,
                Err(e) => {
                    error!("{}", MtpError::OpenDevice(device_info.location_id, e));
                    continue;
                }
            };

            let info = device.device_info();
            if let Ok(device) = Device::try_from(info) {
                res.push(device)
            }

            let _ = device.close().await;
        }

        Ok(res)
    }

    /// True if a device with serial number `serial` is currently connected over USB. Does not
    /// open (claim) the device.
    pub async fn is_device_connected(&self, serial: &str) -> Result<bool> {
        let devices = MtpDevice::list_devices().map_err(MtpError::ListDevices)?;

        Ok(devices
            .iter()
            .any(|d| is_reachable(d) && d.serial_number.as_deref() == Some(serial)))
    }

    /// Downloads into memory the `.FIT` activity files newer than `date` or named in `pending` from
    /// the device's `GARMIN/Activity` folder.
    pub async fn download_activities_since(
        &mut self,
        serial: &str,
        date: String,
        pending: &[String],
    ) -> Result<DownloadedFiles> {
        self.with_session(serial, async |session| {
            session
                .download_fit_files(constants::MTP_GARMIN_ACTIVITY_FOLDER, |f| {
                    f.filename.split('.').next().unwrap() > date.as_str()
                        || pending.contains(&f.filename)
                })
                .await
        })
        .await
    }

    /// Downloads into memory the `.FIT` workout files, without those that could not be read.
    pub async fn download_workouts(&mut self, serial: &str) -> Result<Vec<FitFile>> {
        self.with_session(serial, async |session| {
            session
                .download_fit_files(constants::MTP_GARMIN_WORKOUTS_FOLDER, |_| true)
                .await
                .map(|downloaded| downloaded.files)
        })
        .await
    }

    /// Deletes each of the workout files `file_names`, looked up first in `Workouts` and then in
    /// `NewFiles`. The device is opened and each folder listed once for all of them. Fails as a
    /// whole, with nothing deleted, if a folder can't be listed; otherwise returns, in order,
    /// whether each file was there.
    pub async fn delete_workouts(
        &mut self,
        serial: &str,
        file_names: &[String],
    ) -> Result<Vec<Result<bool>>> {
        const FOLDERS: [&str; 2] = [
            constants::MTP_GARMIN_WORKOUTS_FOLDER,
            constants::MTP_GARMIN_NEW_FILES_FOLDER,
        ];
        self.with_session(serial, async |session| {
            let is_named =
                |o: &ObjectInfo, name: &str| o.is_file() && o.filename.eq_ignore_ascii_case(name);

            let workouts = session.list_folder(FOLDERS[0]).await?;
            if file_names
                .iter()
                .any(|name| !workouts.iter().any(|o| is_named(o, name)))
            {
                session.list_folder(FOLDERS[1]).await?;
            }

            let mut outcomes = Vec::with_capacity(file_names.len());
            for name in file_names {
                // Taken out of the listing, in case another workout shares the file name
                let found = FOLDERS.iter().find_map(|folder| {
                    let objs = session.folders.get_mut(*folder)?;
                    let i = objs.iter().position(|o| is_named(o, name))?;
                    Some(objs.remove(i))
                });
                outcomes.push(match found {
                    Some(obj) => delete_file(&session.storage, obj).await.map(|()| true),
                    None => {
                        info!("Not found .fit file '{}'", name);
                        Ok(false)
                    }
                });
            }
            session.failed |= outcomes.iter().any(Result::is_err);
            Ok(outcomes)
        })
        .await
    }

    /// Uploads `data` as the file `filename` into the device's `GARMIN/<folder>` folder, replacing
    /// any file with the same name.
    pub async fn upload_file(
        &mut self,
        serial: &str,
        folder: &str,
        filename: &str,
        data: Vec<u8>,
    ) -> Result<()> {
        self.upload_files(serial, folder, vec![(filename.to_string(), data)])
            .await?
            .pop()
            .expect("one outcome per uploaded file")
    }

    /// Uploads each `(filename, data)` of `files` into the device's `GARMIN/<folder>` folder,
    /// replacing any file with the same name. The device is opened and the folder listed once for
    /// all of them. Fails as a whole if the folder can't be reached; otherwise returns the outcome
    /// of each upload, in order.
    pub async fn upload_files(
        &mut self,
        serial: &str,
        folder: &str,
        files: Vec<(String, Vec<u8>)>,
    ) -> Result<Vec<Result<()>>> {
        self.with_session(serial, async |session| {
            let target = session.find_folder(folder).await?;
            session.list_folder(folder).await?;
            // Taken out: the listing is outdated once something is uploaded
            let existing = session.folders.remove(folder).unwrap_or_default();

            let mut outcomes = Vec::with_capacity(files.len());
            for (filename, data) in files {
                let outcome =
                    upload_file(&session.storage, target, &existing, &filename, data).await;
                outcomes.push(outcome.map(|_| ()));
            }
            session.failed |= outcomes.iter().any(Result::is_err);
            Ok(outcomes)
        })
        .await
    }
}
