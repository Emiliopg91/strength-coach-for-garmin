//! Events the backend sends to the frontend, one type each: `Event(payload).emit(app)`, with
//! `TsEvent` in scope. Each is named after its type in snake case and listed in the `ipc!` of
//! `lib.rs`, which generates its listener.

use tauri_rs_ts_ipc::TsEvent;

use crate::dto::{activities::ActivityLocation, devices::DeviceListItem, prompts::PromptRequest};

/// The Connect session changed: the logged user, `None` once logged out.
#[derive(TsEvent)]
pub struct ConnectLogged(pub Option<String>);

/// A device of the Connect account was added or changed.
#[derive(TsEvent)]
pub struct DeviceDiscovered(pub DeviceListItem);

/// A Garmin device was plugged in by USB.
#[derive(TsEvent)]
pub struct DeviceConnected(pub DeviceListItem);

/// A Garmin device plugged in by USB was unplugged.
#[derive(TsEvent)]
pub struct DeviceDisconnected(pub DeviceListItem);

/// A background sync started: the frontend shows the loading overlay.
#[derive(TsEvent)]
pub struct StartLoading;

/// The background sync started by the last `StartLoading` ended.
#[derive(TsEvent)]
pub struct FinishLoading;

/// A background sync imported new activities.
#[derive(TsEvent)]
pub struct ActivitiesAdded;

/// A background sync imported new body metrics.
#[derive(TsEvent)]
pub struct BodyMetricsAdded;

/// A sync downloaded daily health metrics.
#[derive(TsEvent)]
pub struct DailyHealthAdded;

/// The steps of these workouts were downloaded from a device.
#[derive(TsEvent)]
pub struct AddedWorkoutSteps(pub Vec<u16>);

/// Whether any exercise has a progression suggestion pending.
#[derive(TsEvent)]
pub struct ProgressionsAvailable(pub bool);

/// An activity was named after the place where it started.
#[derive(TsEvent)]
pub struct ActivityLocationUpdate(pub ActivityLocation);

/// The data of the user changed without them editing it, as an import or Connect filled it.
#[derive(TsEvent)]
pub struct UserChanged;

/// The data changed outside the UI, as through the MCP server: the views reload it.
#[derive(TsEvent)]
pub struct DataChanged;

/// The logic waits for the input described by the request (see `answer_prompt`).
#[derive(TsEvent)]
pub struct PromptRequested(pub PromptRequest);

/// More text of the reply the assistant is writing. If the provider retries with another model,
/// or the text led to a tool call (`AssistantActivity`), the final reply doesn't contain the text
/// sent before.
#[derive(TsEvent)]
pub struct AssistantDelta(pub String);

/// What the assistant is doing while it answers, such as the data it reads, in the language of the
/// user: replaces the text sent before, which only led to it. Sent when the model calls a tool,
/// then when a tool of the MCP server starts, whoever calls it.
#[derive(TsEvent)]
pub struct AssistantActivity(pub String);
