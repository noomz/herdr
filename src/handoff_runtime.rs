#[cfg(unix)]
use serde::{Deserialize, Serialize};

/// Long-lived pane runtime transferred during server replacement.
///
/// Handoff preserves server-owned session state such as PTYs, processes, agent
/// identity, and durable plugin/session metadata. It intentionally does not
/// preserve transient coordination such as in-flight requests, waits,
/// subscriptions, client sockets, or pane-to-pane messages; clients reconnect
/// and retry those operations after replacement.
#[cfg(unix)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct HandoffRuntimeState {
    pub pane_id: u32,
    /// Absent from manifests written before terminal ids survived handoff; the
    /// importer then mints a fresh one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_id: Option<crate::terminal::TerminalId>,
    pub child_pid: u32,
    pub rows: u16,
    pub cols: u16,
    pub cell_width_px: u32,
    pub cell_height_px: u32,
    #[serde(default)]
    pub keyboard_protocol_flags: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyboard_protocol_ansi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_state: Option<crate::pane::InputState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial_history_ansi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_state: Option<crate::terminal::state::HandoffAgentState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program_status: Option<HandoffProgramStatus>,
}

#[cfg(unix)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct HandoffProgramStatus {
    pub state: crate::detect::AgentState,
    pub agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_agent_label: Option<String>,
}

#[cfg(unix)]
impl HandoffRuntimeState {
    pub fn with_pane_id(mut self, pane_id: crate::layout::PaneId) -> Self {
        self.pane_id = pane_id.raw();
        self
    }
}

#[derive(Debug)]
pub(crate) struct ImportedHandoffRuntime {
    #[cfg(unix)]
    pub master_fd: std::os::fd::RawFd,
    #[cfg(unix)]
    pub state: HandoffRuntimeState,
}

/// A floating terminal transferred during server replacement. Its master fd travels after
/// every pane fd, in separate messages, so an importer that predates floats ignores it.
#[cfg(unix)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct HandoffFloat {
    /// Absent from manifests written before floats had stable ids.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<crate::protocol::floats::FloatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin_binding: Option<crate::app::floats::FloatPluginBinding>,
    pub runtime: HandoffRuntimeState,
    pub cwd: std::path::PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_argv: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<crate::popup_size::PopupSize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<crate::popup_size::PopupSize>,
    /// Outer position; absent while centered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<(u16, u16)>,
    #[serde(default)]
    pub hidden: bool,
    /// Raw id of the source server's pane that hides this float while focused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_while_focused: Option<u32>,
    #[serde(default)]
    pub hide_on_blur: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
}

/// Every float a live handoff carries, plus the id the source would have minted next, so the
/// importer never hands out the id of a float the source already closed.
#[cfg(unix)]
#[derive(Debug, Clone, Default)]
pub(crate) struct HandoffFloats {
    pub floats: Vec<HandoffFloat>,
    pub next_float_id: Option<crate::protocol::floats::FloatId>,
}
