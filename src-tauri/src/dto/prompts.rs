/// Input the backend asks the user for through a frontend dialog.
#[tauri_rs_ts_ipc::model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptKind {
    /// Garmin Connect email and password. Answered with `[email, password]`.
    ConnectCredentials,
    /// Garmin Connect MFA verification code. Answered with `[code]`.
    ConnectMfa,
    /// Password to run the udev rules installation through sudo, on Linux. Answered with
    /// `[password]`.
    #[cfg_attr(windows, allow(dead_code))]
    SudoPassword,
    /// Approval of a change to the data asked from outside the UI, such as by the assistant, with
    /// the change described in `detail`. Answered with `[]`, or with `[CONFIRM_ALL]` to approve
    /// as well the rest of the changes the assistant asks for while answering the same question,
    /// or `[DECLINE_ALL]` to decline it and the rest of them.
    Confirm,
    /// Permission for the assistant to go out to the web, as much as it needs to answer the
    /// current question, as `detail` tells. Answered with `[]`.
    ConfirmWeb,
}

/// Answer of a [`PromptKind::Confirm`] that approves every change until the question ends.
pub const CONFIRM_ALL: &str = "all";

/// Answer of a [`PromptKind::Confirm`] that declines every change until the question ends.
pub const DECLINE_ALL: &str = "none";

/// Payload of the `prompt_requested` event. The frontend answers it through `answer_prompt` with
/// the same `id`.
#[tauri_rs_ts_ipc::model(serialize)]
#[derive(Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PromptRequest {
    pub id: u32,
    pub kind: PromptKind,
    /// Value to prefill the first field with (e.g. the last used email).
    pub prefill: Option<String>,
    /// Kind-specific detail: the error of the previous attempt for `ConnectCredentials` and
    /// `SudoPassword`, the MFA method for `ConnectMfa`, what to approve for
    /// `Confirm` and `ConfirmWeb`.
    pub detail: Option<String>,
    /// For `Confirm` and `ConfirmWeb`, the conversation of the assistant that asks, if known: what is
    /// answered for the rest of its changes doesn't reach other conversations.
    pub conversation: Option<u32>,
    /// For `Confirm`, whether more changes follow this one while the assistant answers the same
    /// question, so they can be answered together.
    pub more_changes: bool,
}
