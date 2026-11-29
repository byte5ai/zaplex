//! SSH manager main panel — the left Tool Panel content: tree list + toolbar + context menu
//! + inline folder rename.
//!
//! UX rules:
//! - **Click a server**: select it. The trailing plug connects/disconnects; double-click still connects.
//! - **Click a folder**: select only (highlight); rename via the right-click "Rename" or by typing right after creating it.
//! - **Enter rename mode immediately after creating a folder** (Drive-style).
//! - Right-click a server: Edit / Connect / Delete
//! - Right-click a folder: New folder / New server / Rename / Delete
//! - Right-click empty space: New folder / New server
//!
//! Visual polish follows the spacing rhythm in `app/src/drive/index.rs` (16 px indentation and
//! compact row padding).

use std::collections::{HashMap, HashSet};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use diesel::{sqlite::SqliteConnection, Connection};
use pathfinder_geometry::vector::{vec2f, Vector2F};
use warp_core::ui::color::coloru_with_opacity;
use warp_core::ui::theme::color::internal_colors;
use warp_util::path::user_friendly_path;
use warpui::elements::{
    AcceptedByDropTarget, Align, Border, ChildAnchor, ChildView, ClippedScrollStateHandle,
    ClippedScrollable, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment, Dismiss,
    Draggable, DraggableState, DropShadow, DropTarget, DropTargetData, Element, Empty, Expanded,
    Fill as ElementFill, Flex, Hoverable, MainAxisAlignment, MainAxisSize, MouseStateHandle,
    OffsetPositioning, ParentAnchor, ParentElement, ParentOffsetBounds, PositionedElementAnchor,
    PositionedElementOffsetBounds, Radius, SavePosition, ScrollTarget, ScrollToPositionMode,
    ScrollbarWidth, Shrinkable, Stack, Text,
};
use warpui::fonts::{Properties, Weight};
use warpui::keymap::FixedBinding;
use warpui::platform::Cursor;
use warpui::r#async::FutureExt;
use warpui::text_layout::ClipConfig;
use warpui::ui_components::components::{Coords, UiComponent, UiComponentStyles};
use warpui::units::Pixels;
use warpui::{
    AppContext, BlurContext, Entity, EntityId, FocusContext, ModelHandle, SingletonEntity,
    TypedActionView, View, ViewContext, ViewHandle, WeakModelHandle, WindowId,
};

use warp_ssh_manager::{
    clone_server_with_secrets, delete_node_and_secrets, prepare_delete_node, validate_ssh_endpoint,
    AuthType, CredentialOperationError, DefaultWorkspaceCommandFactory, DeleteHostExpectation,
    DeleteNodeExpectation, EndpointUse, KeychainSecretStore, MultiplexerAttachMode, NodeKind,
    SecretKind, SessionResilience, SshConfigCandidate, SshEndpointValidationError, SshNode,
    SshRepository, SshServerInfo, ValidatedSshEndpoint, WorkspaceCommandFactory,
};

use remote_server::proto::{
    MultiplexerKind, MultiplexerSessionInfo, SessionInfo, SessionKeepReason, SessionRetention,
};
use warp_core::ui::theme::AnsiColorIdentifier;
use warp_core::HostId;

use settings::Setting;
use zaplex_cockpit::{Favorite, FavoriteKind};

use crate::app_state::{daemon_pty_claim, DaemonPtyIdentity};
use crate::cockpit::favorites::FavoritesStore;
use crate::cockpit::tailscale::TailscaleHost;
use crate::editor::{
    EditorView, Event as EditorEvent, SingleLineEditorOptions, TextColors, TextOptions,
};
use crate::pane_group::{PaneConfiguration, PaneConfigurationEvent};
use crate::remote_server::manager::{RemoteServerManager, RemoteServerManagerEvent};
use crate::remote_server::session_inventory::RoutedDaemonSession;
use crate::settings::SshSettings;
use crate::ssh_manager::candidates::{CandidateRow, CandidatesViewModel};
use crate::ssh_manager::{
    credential_operation_message, endpoint_validation_message, SshTreeChangedEvent,
    SshTreeChangedNotifier,
};
use crate::terminal::view::{terminal_identity, TerminalIdentity};
use crate::ui_components::compact_row_action::CompactRowAction;
use crate::ui_components::icons::Icon;
use crate::ui_components::item_highlight::ItemHighlightState;
use crate::ui_components::modal_frame::{self, ConfirmKind};
use crate::view_components::action_button::{ActionButton, SecondaryTheme};
use crate::view_components::DismissibleToast;
use crate::workspace::ToastStack;

// ---- visual constants (see Drive) ----
const TOOLBAR_BUTTON_SIZE: f32 = 26.0;
const ITEM_PADDING_VERTICAL: f32 = 5.0;
const ITEM_PADDING_HORIZONTAL: f32 = 8.0;
const ITEM_ICON_TEXT_SPACING: f32 = 8.0;
const ITEM_MARGIN_BOTTOM: f32 = 2.0;
const ITEM_ICON_SIZE: f32 = 14.0;
const ROW_ACTION_SIZE: f32 = 20.0;
const FOLDER_DEPTH_INDENT: f32 = 16.0;
const PANEL_HORIZONTAL_PADDING: f32 = 8.0;

const CONTEXT_MENU_WIDTH: f32 = 200.0;
const CONTEXT_MENU_ITEM_PADDING_V: f32 = 7.0;
const CONTEXT_MENU_ITEM_PADDING_H: f32 = 12.0;
const MAX_CONTEXT_MENU_ITEMS: usize = 7;
const SSH_PANEL_POSITION_ID: &str = "ssh_manager_panel_root";
const ADD_HOST_BUTTON_POSITION_ID: &str = "ssh_manager_add_host_button";
/// Fixed size of the "Add a host" popover: it floats over the saved tree and
/// never pushes it down.
const ADD_POPOVER_WIDTH: f32 = 340.0;
const ADD_POPOVER_LIST_MAX_HEIGHT: f32 = 300.0;
const ADD_CHECKBOX_SIZE: f32 = 14.0;
const DELETE_CONFIRM_BODY_MAX_HEIGHT: f32 = 320.0;
const TAILSCALE_DISCOVERY_TIMEOUT: Duration = Duration::from_secs(10);

fn tree_row_leading_icon(kind: NodeKind) -> Option<crate::ui_components::icons::Icon> {
    match kind {
        NodeKind::Folder => Some(crate::ui_components::icons::Icon::Folder),
        NodeKind::Server => None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ConnectionRowCapabilities {
    favorite: bool,
    connect: bool,
    disconnect: bool,
    management: bool,
}

fn connection_row_capabilities(
    kind: NodeKind,
    is_renaming: bool,
    is_connected: bool,
) -> ConnectionRowCapabilities {
    let is_server = match kind {
        NodeKind::Folder => false,
        NodeKind::Server => true,
    };
    let interactive_server = is_server && !is_renaming;
    ConnectionRowCapabilities {
        favorite: interactive_server,
        connect: interactive_server && !is_connected,
        disconnect: interactive_server && is_connected,
        management: !is_renaming,
    }
}

fn compose_connection_row_targets(
    primary_target: Box<dyn Element>,
    favorite_action: Option<Box<dyn Element>>,
    connection_action: Option<Box<dyn Element>>,
    refresh_action: Option<Box<dyn Element>>,
    disclosure: Option<Box<dyn Element>>,
) -> Box<dyn Element> {
    if favorite_action.is_none()
        && connection_action.is_none()
        && refresh_action.is_none()
        && disclosure.is_none()
    {
        return primary_target;
    }

    let mut actions = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_size(MainAxisSize::Min);
    if let Some(action) = refresh_action {
        actions = actions.with_child(action);
    }
    if let Some(action) = favorite_action {
        actions = actions.with_child(action);
    }
    if let Some(action) = connection_action {
        actions = actions.with_child(action);
    }

    let mut row = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_size(MainAxisSize::Max);
    if let Some(disclosure) = disclosure {
        row = row.with_child(disclosure);
    }
    row.with_child(Shrinkable::new(1.0, primary_target).finish())
        .with_child(
            Container::new(actions.finish())
                .with_padding_right(ITEM_PADDING_HORIZONTAL)
                .finish(),
        )
        .finish()
}

fn compose_session_row_targets(
    primary: Box<dyn Element>,
    open: Option<Box<dyn Element>>,
    end: Option<Box<dyn Element>>,
) -> Box<dyn Element> {
    // ui-contract: compact-row-actions:start
    let mut row = Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(ITEM_ICON_TEXT_SPACING)
        .with_child(Shrinkable::new(1.0, primary).finish());
    if let Some(open) = open {
        row = row.with_child(open);
    }
    if let Some(end) = end {
        row = row.with_child(end);
    }
    row.finish()
    // ui-contract: compact-row-actions:end
}

fn session_row_key(
    node_id: &str,
    session: &SessionInfo,
    route: Option<&remote_server::transport::DaemonRuntimeRoute>,
) -> String {
    let runtime = route
        .map(|route| route.runtime_filename())
        .unwrap_or("current");
    format!(
        "{node_id}:{runtime}:{}:{}",
        session.session_id, session.generation
    )
}

fn sync_session_row_states(
    states: &mut HashMap<String, MouseStateHandle>,
    node_id: &str,
    sessions: &[RoutedDaemonSession],
    multiplexers: &[MultiplexerSessionInfo],
) {
    let prefix = format!("{node_id}:");
    let active: std::collections::HashSet<String> = sessions
        .iter()
        .map(|session| session_row_key(node_id, &session.session, session.route.as_ref()))
        .chain(
            multiplexers
                .iter()
                .map(|session| multiplexer_row_key(node_id, session)),
        )
        .collect();
    states.retain(|key, _| !key.starts_with(&prefix) || active.contains(key));
    for key in active {
        states.entry(key).or_default();
    }
}

fn connected_hosts_by_registry_node(
    hosts: impl IntoIterator<Item = (String, HostId)>,
) -> HashMap<String, Vec<String>> {
    let mut grouped: HashMap<String, Vec<String>> = HashMap::new();
    for (node_id, host_id) in hosts {
        grouped
            .entry(node_id)
            .or_default()
            .push(host_id.as_str().to_string());
    }
    grouped
}

/// The session's current directory: the daemon's live reading when it has
/// one, otherwise the directory the session was opened in.
fn session_directory(session: &SessionInfo) -> &str {
    session
        .live
        .as_ref()
        .map(|live| live.cwd.trim())
        .filter(|cwd| !cwd.is_empty())
        .unwrap_or(session.cwd.as_str())
}

/// Identity of a daemon session that is not open in this window. The visible
/// title never shows the raw session id: without daemon metadata the row uses
/// the host/Terminal fallback of a pane without a known directory, and the
/// full id stays in the tooltip.
fn daemon_session_identity(host: &str, session: &SessionInfo) -> TerminalIdentity {
    let fallback = crate::t!("workspace-new-session-terminal");
    let cwd = session_directory(session);
    let mut identity = terminal_identity(host, Some(cwd), &fallback);
    if !session.title.trim().is_empty() {
        identity.full = if cwd.trim().is_empty() {
            session.title.clone()
        } else {
            format!("{}\n{}", session.title, identity.full)
        };
        identity.short = session.title.clone();
    } else if cwd.trim().is_empty() {
        identity.full = format!(
            "{}\n{}",
            identity.full,
            crate::t!(
                "workspace-left-panel-ssh-manager-session-id",
                id = session.session_id.clone()
            )
        );
    }
    identity
}

/// Pane identity of a daemon session that is open in this window, read from
/// the pane holding the session's PTY claim. The row therefore shows exactly
/// the title of that pane and of its tab.
#[derive(Clone, Debug, PartialEq, Eq)]
struct LocalSessionPane {
    title: String,
    tooltip: String,
}

/// Presentation of one native session row.
#[derive(Clone, Debug, PartialEq, Eq)]
struct DaemonSessionRow {
    identity: TerminalIdentity,
    metadata: Option<String>,
    open_here: bool,
}

fn daemon_session_row(
    host: &str,
    session: &SessionInfo,
    local: Option<&LocalSessionPane>,
    now_epoch_millis: u64,
) -> DaemonSessionRow {
    match local {
        Some(pane) => {
            // A pane without a title yet keeps the daemon identity.
            let identity = if pane.title.trim().is_empty() {
                daemon_session_identity(host, session)
            } else {
                TerminalIdentity {
                    short: pane.title.clone(),
                    full: pane.tooltip.clone(),
                }
            };
            DaemonSessionRow {
                identity: TerminalIdentity {
                    full: format!(
                        "{}\n{}",
                        identity.full,
                        crate::t!("workspace-left-panel-ssh-manager-session-open-here")
                    ),
                    ..identity
                },
                metadata: None,
                open_here: true,
            }
        }
        None => DaemonSessionRow {
            identity: daemon_session_identity(host, session),
            metadata: session_metadata(session, now_epoch_millis),
            open_here: false,
        },
    }
}

/// The fixed metadata line of a session not open here: the daemon-reported
/// foreground command, then since when it has had no client and when it ends
/// (#508), or else its last attach. An agent title already names the
/// foreground program, so the command is not repeated next to it.
fn session_metadata(session: &SessionInfo, now_epoch_millis: u64) -> Option<String> {
    let command = session
        .live
        .as_ref()
        .map(|live| live.foreground_command.trim())
        .filter(|command| !command.is_empty() && session.title.trim().is_empty());
    let opened = match session.retention.as_ref() {
        Some(retention) if retention.detached_since_epoch_millis > 0 => Some(crate::t!(
            "workspace-left-panel-ssh-manager-session-detached-metadata",
            detached = detached_label(retention.detached_since_epoch_millis, now_epoch_millis),
            retention = retention_label(retention, now_epoch_millis)
        )),
        Some(_) => last_opened_label(session.last_attached_epoch_millis, now_epoch_millis),
        None => legacy_opened_label(session, now_epoch_millis),
    };
    match (command, opened) {
        (Some(command), Some(opened)) => Some(crate::t!(
            "workspace-left-panel-ssh-manager-session-metadata",
            command = command.to_string(),
            opened = opened
        )),
        (Some(command), None) => Some(command.to_string()),
        (None, opened) => opened,
    }
}

/// The daemon's last-attach time is the only activity signal it reports. It
/// is neither the detach time nor an expiry (#508), so it is named as what it
/// is.
fn last_opened_label(last_attached_epoch_millis: u64, now_epoch_millis: u64) -> Option<String> {
    if last_attached_epoch_millis == 0 {
        return None;
    }
    let minutes = now_epoch_millis.saturating_sub(last_attached_epoch_millis) / 60_000;
    let hours = minutes / 60;
    let days = hours / 24;
    Some(if minutes == 0 {
        crate::t!("workspace-left-panel-ssh-manager-session-last-opened-now")
    } else if hours == 0 {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-last-opened-minutes",
            count = minutes
        )
    } else if days == 0 {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-last-opened-hours",
            count = hours
        )
    } else {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-last-opened-days",
            count = days
        )
    })
}

/// The age limit of daemons that predate `session-detach-retention-v1`,
/// counted from the last attach; it was 24 h in every such release.
const LEGACY_DETACHED_SESSION_AGE_MILLIS: u64 = 24 * 60 * 60 * 1000;

/// An older daemon reports no detach time and ends an unmanaged session 24 h
/// after its last attach once no client is attached (#510). Whether one still
/// is cannot be told from its inventory, so the line names that condition.
fn legacy_opened_label(session: &SessionInfo, now_epoch_millis: u64) -> Option<String> {
    let opened = last_opened_label(session.last_attached_epoch_millis, now_epoch_millis)?;
    if session.managed.is_some() {
        return Some(opened);
    }
    let expires_at = session
        .last_attached_epoch_millis
        .saturating_add(LEGACY_DETACHED_SESSION_AGE_MILLIS);
    let minutes = expires_at.saturating_sub(now_epoch_millis) / 60_000;
    let hours = minutes / 60;
    let expires = if minutes == 0 {
        crate::t!("workspace-left-panel-ssh-manager-session-legacy-expires-soon")
    } else if hours == 0 {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-legacy-expires-minutes",
            count = minutes
        )
    } else {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-legacy-expires-hours",
            count = hours
        )
    };
    Some(crate::t!(
        "workspace-left-panel-ssh-manager-session-legacy-metadata",
        opened = opened,
        expires = expires
    ))
}

/// Whether an agent holds the session's foreground, as far as the list
/// knows: the daemon keeps it for that reason, or its title names the agent.
fn session_runs_agent(session: &SessionInfo) -> bool {
    !session.title.trim().is_empty()
        || session.retention.as_ref().is_some_and(|retention| {
            retention.keep_reason == SessionKeepReason::AgentRunning as i32
        })
}

/// Whether the list may offer to end a session: its daemon must be known
/// exactly (handshake host id), and managed sessions end only through their
/// lifecycle request, which refuses a generic close.
fn session_can_be_ended(routed: &RoutedDaemonSession) -> bool {
    routed.session.managed.is_none()
        && routed
            .host_id
            .as_deref()
            .is_some_and(|host_id| !host_id.is_empty())
}

/// Since when a session has had no client, in the same coarse steps.
fn detached_label(detached_since_epoch_millis: u64, now_epoch_millis: u64) -> String {
    let minutes = now_epoch_millis.saturating_sub(detached_since_epoch_millis) / 60_000;
    let hours = minutes / 60;
    let days = hours / 24;
    if minutes == 0 {
        crate::t!("workspace-left-panel-ssh-manager-session-detached-now")
    } else if hours == 0 {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-detached-minutes",
            count = minutes
        )
    } else if days == 0 {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-detached-hours",
            count = hours
        )
    } else {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-detached-days",
            count = days
        )
    }
}

/// What the daemon's GC will do with a detached session: end it after the
/// remaining time, rounded down, or keep it and why.
fn retention_label(retention: &SessionRetention, now_epoch_millis: u64) -> String {
    if retention.expires_at_epoch_millis > 0 {
        return expires_label(retention.expires_at_epoch_millis, now_epoch_millis);
    }
    match SessionKeepReason::try_from(retention.keep_reason) {
        Ok(SessionKeepReason::AgentRunning) => {
            crate::t!("workspace-left-panel-ssh-manager-session-kept-agent")
        }
        Ok(SessionKeepReason::ForegroundUnknown) => {
            crate::t!("workspace-left-panel-ssh-manager-session-kept-unknown")
        }
        Ok(SessionKeepReason::Managed | SessionKeepReason::Unspecified) | Err(_) => {
            crate::t!("workspace-left-panel-ssh-manager-session-kept")
        }
    }
}

/// The time left until the GC sweep ends a session. Past the deadline the
/// next sweep, a few minutes at most, ends it.
fn expires_label(expires_at_epoch_millis: u64, now_epoch_millis: u64) -> String {
    let minutes = expires_at_epoch_millis.saturating_sub(now_epoch_millis) / 60_000;
    let hours = minutes / 60;
    if minutes == 0 {
        crate::t!("workspace-left-panel-ssh-manager-session-expires-soon")
    } else if hours == 0 {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-expires-minutes",
            count = minutes
        )
    } else {
        crate::t!(
            "workspace-left-panel-ssh-manager-session-expires-hours",
            count = hours
        )
    }
}

/// Display and keyboard order of one host's native sessions. The daemon lists
/// them in no stable order. Sessions open in this window come first, by pane
/// title; the others follow by their most recent attach.
fn ordered_daemon_sessions<'a>(
    node_id: &str,
    sessions: &'a [RoutedDaemonSession],
    local: &HashMap<String, LocalSessionPane>,
) -> Vec<(String, &'a RoutedDaemonSession)> {
    let mut rows: Vec<_> = sessions
        .iter()
        .map(|routed| {
            (
                session_row_key(node_id, &routed.session, routed.route.as_ref()),
                routed,
            )
        })
        .collect();
    rows.sort_by(|(left_key, left), (right_key, right)| {
        match (local.get(left_key), local.get(right_key)) {
            (Some(left_pane), Some(right_pane)) => left_pane
                .title
                .to_lowercase()
                .cmp(&right_pane.title.to_lowercase()),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => right
                .session
                .last_attached_epoch_millis
                .cmp(&left.session.last_attached_epoch_millis),
        }
        .then_with(|| left_key.cmp(right_key))
    });
    rows
}

/// The exact claim identity of an inventory row: the authenticated daemon host
/// id and runtime plus PTY id and generation, as recorded by the daemon
/// terminal that claims the PTY.
fn daemon_pty_identity(routed: &RoutedDaemonSession) -> Option<DaemonPtyIdentity> {
    let host_id = routed.host_id.as_deref().filter(|id| !id.is_empty())?;
    let runtime = routed.daemon_runtime.as_ref()?;
    Some(DaemonPtyIdentity {
        daemon_host_id: host_id.to_string(),
        runtime_filename: runtime.runtime_filename().to_string(),
        server_version: runtime.server_version().to_string(),
        pty_session_id: routed.session.session_id.clone(),
        pty_generation: routed.session.generation,
    })
}

/// The pane configuration of the terminal in `window_id` that holds the claim
/// for `identity`. A provisional claim without a bound terminal, or a terminal
/// in another window, does not make the session open here.
fn local_session_pane_configuration(
    identity: &DaemonPtyIdentity,
    window_id: WindowId,
    app: &AppContext,
) -> Option<ModelHandle<PaneConfiguration>> {
    let owner = daemon_pty_claim(identity, app)?;
    let terminal_view = owner.terminal_view.as_ref()?.upgrade(app)?;
    (terminal_view.window_id(app) == window_id)
        .then(|| terminal_view.as_ref(app).pane_configuration().clone())
}

fn session_row_details(
    title: String,
    metadata: Option<String>,
    key: &str,
    appearance: &warp_core::ui::appearance::Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    // Stretch passes the finite row width through to both text elements. An
    // unconstrained nested row would measure the title at its natural width.
    let mut details = Flex::column()
        .with_main_axis_size(MainAxisSize::Min)
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(2.0)
        .with_child(
            SavePosition::new(
                Text::new_inline(
                    title,
                    appearance.ui_font_family(),
                    appearance.ui_font_body(),
                )
                .with_color(theme.main_text_color(theme.surface_2()).into())
                .with_clip(ClipConfig::ellipsis())
                .finish(),
                &format!("ssh-manager-session:{key}:title"),
            )
            .for_single_frame()
            .finish(),
        );
    if let Some(metadata) = metadata {
        details = details.with_child(
            SavePosition::new(
                Text::new(
                    metadata,
                    appearance.ui_font_family(),
                    appearance.ui_font_footnote(),
                )
                .with_color(theme.sub_text_color(theme.surface_2()).into())
                .finish(),
                &format!("ssh-manager-session:{key}:metadata"),
            )
            .for_single_frame()
            .finish(),
        );
    }
    details.finish()
}

async fn tailscale_status_output(
    command_factory: Arc<dyn WorkspaceCommandFactory>,
) -> Result<std::process::Output, String> {
    let mut command = command_factory.async_command("tailscale");
    let child = command
        .args(["status", "--json"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| {
            crate::t!(
                "workspace-left-panel-ssh-manager-tailscale-start-failed",
                error = error.to_string()
            )
        })?;
    child
        .output()
        .with_timeout(TAILSCALE_DISCOVERY_TIMEOUT)
        .await
        .map_err(|_| crate::t!("workspace-left-panel-ssh-manager-tailscale-timed-out"))?
        .map_err(|error| {
            crate::t!(
                "workspace-left-panel-ssh-manager-tailscale-read-failed",
                error = error.to_string()
            )
        })
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum FocusedRow {
    Node(String),
    Session(String),
}

impl FocusedRow {
    fn position_id(&self) -> String {
        match self {
            Self::Node(id) => format!("ssh-manager-node:{id}"),
            Self::Session(key) => format!("ssh-manager-session:{key}:row"),
        }
    }
}

pub fn init(app: &mut AppContext) {
    use warpui::keymap::macros::*;

    app.register_fixed_bindings(vec![
        FixedBinding::new(
            "up",
            SshManagerPanelAction::FocusPrevious,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "down",
            SshManagerPanelAction::FocusNext,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "enter",
            SshManagerPanelAction::ActivateFocused,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "left",
            SshManagerPanelAction::CollapseFocused,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "right",
            SshManagerPanelAction::ExpandFocused,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "cmdorctrl-r",
            SshManagerPanelAction::RefreshFocused,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "escape",
            SshManagerPanelAction::CloseAddPopover,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "f2",
            SshManagerPanelAction::EditFocused,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "delete",
            SshManagerPanelAction::DeleteFocused,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "cmdorctrl-backspace",
            SshManagerPanelAction::DeleteFocused,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "shift-f10",
            SshManagerPanelAction::OpenFocusedContextMenu,
            id!("SshManagerPanelNavigation"),
        ),
        FixedBinding::new(
            "up",
            SshManagerPanelAction::ContextMenuHighlightPrevious,
            id!("SshManagerPanelContextMenu"),
        ),
        FixedBinding::new(
            "down",
            SshManagerPanelAction::ContextMenuHighlightNext,
            id!("SshManagerPanelContextMenu"),
        ),
        FixedBinding::new(
            "enter",
            SshManagerPanelAction::ContextMenuActivateHighlighted,
            id!("SshManagerPanelContextMenu"),
        ),
        FixedBinding::new(
            "escape",
            SshManagerPanelAction::DismissContextMenu,
            id!("SshManagerPanelContextMenu"),
        ),
    ]);
    app.register_fixed_bindings(modal_frame::confirmation_bindings(
        SshManagerPanelAction::CancelDelete,
        SshManagerPanelAction::ConfirmDelete,
        id!("SshManagerDeleteConfirm"),
    ));
    app.register_fixed_bindings(modal_frame::confirmation_bindings(
        SshManagerPanelAction::CancelEndSession,
        SshManagerPanelAction::ConfirmEndSession,
        id!("SshManagerEndSessionConfirm"),
    ));
}

#[derive(Clone, Debug)]
pub enum SshManagerPanelAction {
    /// Resolve a stable row identity against the latest visible inventory.
    OpenSessionRow(String),
    /// Ask to end a listed session that is not open here.
    EndSessionRow(String),
    /// End the session the confirmation names, for good.
    ConfirmEndSession,
    /// Dismiss the end-session confirmation.
    CancelEndSession,
    FocusPrevious,
    FocusNext,
    ActivateFocused,
    CollapseFocused,
    ExpandFocused,
    RefreshFocused,
    /// F2: rename the focused folder or open the focused server's editor.
    EditFocused,
    /// Delete: confirm deleting the focused host or folder, or ending the
    /// focused session.
    DeleteFocused,
    /// Shift-F10: open the focused row's context menu from the keyboard.
    OpenFocusedContextMenu,
    ContextMenuHighlightPrevious,
    ContextMenuHighlightNext,
    ContextMenuActivateHighlighted,
    /// Toolbar button: always creates a folder at the root level.
    AddRootFolder,
    /// Context menu: the parent is determined by context.
    AddFolder,
    AddServer,
    /// Add-block button: discover Tailscale peers (`tailscale status --json`) and
    /// add the online ones as SSH servers (skipping hosts already saved).
    DiscoverTailscale,
    /// Context menu "Delete": opens the shared confirmation modal (does not delete).
    DeleteSelected,
    /// Confirm the pending host/folder deletion (the actual, irreversible delete).
    ConfirmDelete,
    /// Dismiss the shared delete confirmation without deleting.
    CancelDelete,
    Connect,
    Edit,
    CloneServer(String),
    /// Toggle a registered server in the favorite-host projection used by the
    /// tab dropdown. The registry row remains the single connection source.
    ToggleFavorite(String),
    /// Connect a registered host, or disconnect every open Zaplex session for
    /// that host when its trailing plug is currently connected.
    ToggleConnection(String),
    /// Context menu on a server: toggle the inline list of its running daemon
    /// sessions (fetched via connect-to-list on first expand).
    ToggleSessions(String),
    /// Re-fetch the expanded inline Zaplex-session inventory for one server.
    RefreshSessions(String),
    ConnectForSessions(String),
    /// Click a listed daemon session: adopt it (attach + replay) in a new tab.
    AdoptSession {
        node_id: String,
        pty_session_id: String,
        pty_generation: u64,
        daemon_route: Option<remote_server::transport::DaemonRuntimeRoute>,
    },
    /// Open one exact existing tmux/byobu session in a new classic SSH tab.
    OpenMultiplexerSession {
        node_id: String,
        session: MultiplexerSessionInfo,
    },
    /// Click a row; the handling depends on the node kind:
    /// - server: select only (the trailing plug owns connect/disconnect)
    /// - folder: select only
    Click(String),
    StartRename(String),
    CommitRename,
    CancelRename,
    OpenContextMenu {
        target: Option<String>,
        position: Vector2F,
    },
    DismissContextMenu,
    /// Drag completed → move `node_id` under `new_parent_id` (None = root).
    MoveNode {
        node_id: String,
        new_parent_id: Option<String>,
    },
    /// Collapse/expand a single folder. Server nodes are ignored.
    ToggleNodeCollapsed(String),
    /// Top button: smart toggle — if any folder is still expanded → collapse all; otherwise expand all.
    ToggleAllFolders,
    /// Double-click a server row = connect (open a new tab). Double-clicking a folder = two toggles cancel out, a no-op.
    DoubleClick(String),
    /// Right-click a server → "File management": open the SFTP file browser pane.
    OpenSftp,
    /// Toolbar "+": open the "Add a host" popover (blank server, Tailscale and
    /// on-demand `~/.ssh/config` suggestions). The saved list stays untouched
    /// until the user explicitly creates or imports.
    OpenAddPopover,
    /// Close the "Add a host" popover without adding anything.
    CloseAddPopover,
    /// Tick or untick one `~/.ssh/config` candidate for the bulk import.
    ToggleCandidateSelection {
        alias: String,
    },
    /// Copy every ticked candidate from `~/.ssh/config` into the saved tree.
    ImportSelectedCandidates,
    /// Show or hide the candidates that are already in the saved tree.
    ToggleExistingCandidates,
    /// Tick or untick one Tailscale peer (by connect host) for the bulk import.
    ToggleTailscaleSelection {
        host: String,
    },
    /// Create a host from the `user@host[:port]` typed into the popover search.
    CreateTypedHost,
    /// Re-read `~/.ssh/config` (after the user edits the config and clicks the Refresh button).
    RefreshCandidates,
}

#[derive(Clone, Debug)]
pub enum SshManagerPanelEvent {
    /// The user right-clicked "Edit" on a server; the central pane should open/focus that server's editor
    /// (`Workspace::open_ssh_server`).
    OpenServerEditor {
        node_id: String,
    },
    /// The user clicked a server or right-clicked "Connect", requesting a terminal pane running ssh +
    /// SecretInjector.
    OpenSshTerminal {
        node_id: String,
        server: SshServerInfo,
    },
    /// The user right-clicked "SFTP browse", requesting the SFTP file browser pane.
    OpenSftpPane {
        node_id: String,
        server: SshServerInfo,
    },
    /// The user clicked a listed (running) daemon session under a host, asking to
    /// adopt it in a new tab (attach + replay). The list comes from the
    /// multi-session sidebar (`headless_connect::list_daemon_sessions`).
    AdoptDaemonSession {
        server: SshServerInfo,
        pty_session_id: String,
        pty_generation: u64,
        daemon_route: Option<remote_server::transport::DaemonRuntimeRoute>,
        expected_host_id: Option<String>,
        expected_daemon_runtime: Option<remote_server::transport::DaemonRuntimeRoute>,
    },
    OpenMultiplexerSession {
        node_id: String,
        server: SshServerInfo,
        mode: MultiplexerAttachMode,
        target: String,
        session_name: String,
        window_count: u32,
    },
    PersistenceError(String),
}

struct RenameState {
    node_id: String,
    editor: ViewHandle<EditorView>,
    /// Whether the rename was auto-triggered by creating a new folder.
    is_newly_created: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DeleteCredentialImpact {
    host_name: String,
    credential_label: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DeleteImpact {
    node_id: String,
    node_name: String,
    node_kind: NodeKind,
    host_names: Vec<String>,
    credential_impacts: Vec<DeleteCredentialImpact>,
}

struct PendingDelete {
    impact: DeleteImpact,
    expectation: DeleteNodeExpectation,
}

/// The exact listed session a confirmed "End session" targets.
struct PendingEndSession {
    node_id: String,
    host_name: String,
    title: String,
    pty_session_id: String,
    pty_generation: u64,
    route: Option<remote_server::transport::DaemonRuntimeRoute>,
    host_id: String,
    agent_running: bool,
}

/// Content fields for a single candidate row — bundles the few Options that rendering cares about into one struct,
/// to keep `render_candidate_row`'s argument list from getting too long (clippy::too_many_arguments).
struct CandidateRowFields<'a> {
    alias: &'a str,
    hostname: Option<&'a str>,
    user: Option<&'a str>,
    port: Option<u16>,
    added: bool,
}

/// The Tailscale section of the add popover, loaded when the user asks for it.
enum TailscalePreview {
    Loading,
    Loaded {
        peers: Vec<TailscaleHost>,
        /// Hosts already in the saved tree, matched against each peer's connect host.
        saved_hosts: HashSet<String>,
    },
    Failed(String),
}

/// A host typed into the add popover's search field as `user@host[:port]`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TypedEndpoint {
    user: String,
    host: String,
    port: Option<u16>,
}

fn parse_typed_endpoint(text: &str) -> Option<TypedEndpoint> {
    let text = text.trim();
    if text.chars().any(char::is_whitespace) {
        return None;
    }
    let (user, rest) = text.split_once('@')?;
    let (host, port) = match rest.rsplit_once(':') {
        Some((host, port)) => (host, Some(port.parse::<u16>().ok().filter(|p| *p > 0)?)),
        None => (rest, None),
    };
    if user.is_empty() || host.is_empty() || host.contains(['@', ':']) {
        return None;
    }
    Some(TypedEndpoint {
        user: user.to_string(),
        host: host.to_string(),
        port,
    })
}

/// Case-insensitive substring match of the popover search over a row's fields;
/// an empty query matches everything.
fn matches_add_search(query: &str, fields: &[Option<&str>]) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || fields
            .iter()
            .flatten()
            .any(|field| field.to_lowercase().contains(&query))
}

/// Hosts that serve git over SSH rather than giving a shell. They come from
/// `~/.ssh/config` like servers, so the add popover marks them and they are
/// never ticked by accident.
const GIT_SERVICE_HOSTS: &[&str] = &[
    "github.com",
    "gitlab.com",
    "bitbucket.org",
    "codeberg.org",
    "ssh.dev.azure.com",
];

/// Section header inside the add popover: a small caps-style title and an
/// optional element pinned to the right.
fn render_add_section_header(
    title: String,
    trailing: Option<Box<dyn Element>>,
    appearance: &warp_core::ui::appearance::Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let mut row = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_size(MainAxisSize::Max)
        .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .with_spacing(ITEM_ICON_TEXT_SPACING)
        .with_child(
            Text::new_inline(
                title,
                appearance.ui_font_family(),
                appearance.ui_font_footnote(),
            )
            .with_color(theme.sub_text_color(theme.surface_2()).into())
            .with_style(Properties::default().weight(Weight::Semibold))
            .finish(),
        );
    if let Some(trailing) = trailing {
        row.add_child(Shrinkable::new(1.0, trailing).finish());
    }
    Container::new(row.finish())
        .with_padding_top(10.0)
        .with_padding_bottom(4.0)
        .with_horizontal_padding(ITEM_PADDING_HORIZONTAL)
        .finish()
}

/// Checkbox of a selectable row in the add popover.
fn render_add_checkbox(
    selected: bool,
    appearance: &warp_core::ui::appearance::Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let accent = theme.accent().into_solid();
    let mark = if selected {
        Icon::Check.to_warpui_icon(theme.background()).finish()
    } else {
        Empty::new().finish()
    };
    let boxed = Container::new(
        ConstrainedBox::new(mark)
            .with_width(ADD_CHECKBOX_SIZE - 4.0)
            .with_height(ADD_CHECKBOX_SIZE - 4.0)
            .finish(),
    )
    .with_uniform_padding(1.0)
    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)));
    if selected {
        boxed
            .with_background_color(accent)
            .with_border(Border::all(1.0).with_border_color(accent))
            .finish()
    } else {
        boxed
            .with_border(
                Border::all(1.0).with_border_color(theme.sub_text_color(theme.surface_2()).into()),
            )
            .finish()
    }
}

fn is_git_service_endpoint(user: Option<&str>, hostname: Option<&str>) -> bool {
    user == Some("git")
        || hostname.is_some_and(|host| {
            let host = host.to_ascii_lowercase();
            GIT_SERVICE_HOSTS
                .iter()
                .any(|service| host == *service || host.ends_with(&format!(".{service}")))
        })
}

/// `user@host:port` for a candidate, each part only when the config sets it.
fn candidate_endpoint_label(
    user: Option<&str>,
    hostname: Option<&str>,
    port: Option<u16>,
) -> Option<String> {
    let mut label = match (user, hostname) {
        (Some(user), Some(host)) => format!("{user}@{host}"),
        (Some(user), None) => user.to_string(),
        (None, Some(host)) => host.to_string(),
        (None, None) => String::new(),
    };
    if let Some(port) = port {
        label.push_str(&format!(":{port}"));
    }
    (!label.is_empty()).then_some(label)
}

/// Theme color pair — imported rows use muted, normal rows use main.
#[derive(Copy, Clone)]
struct CandidateRowColors {
    main: warp_core::ui::theme::Fill,
    muted: warp_core::ui::theme::Fill,
}

/// Drop-target metadata. `parent_id = None` means dropping onto empty panel space (back to root);
/// `Some(folder_id)` means dropping into that folder; **dropping directly onto a server is not allowed** (a server
/// cannot have children) — in that case drop_data is interpreted as "drop at the server's sibling position", i.e.
/// `parent_id = server.parent_id`, which is already resolved when dispatching the action.
#[derive(Debug, Clone)]
struct SshDropData {
    parent_id: Option<String>,
}

impl DropTargetData for SshDropData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub struct SshManagerPanel {
    nodes: Vec<SshNode>,
    depths: HashMap<String, usize>,
    selected_id: Option<String>,
    focused_row: Option<FocusedRow>,
    keyboard_focused: bool,

    add_folder_btn: CompactRowAction,
    add_server_btn: CompactRowAction,
    collapse_all_btn: CompactRowAction,
    expand_all_btn: CompactRowAction,
    /// Hover state of the whole tree area. It must survive re-renders: a fresh
    /// state reports a hover change on every synthetic mouse move and re-renders forever.
    tree_mouse_state: MouseStateHandle,
    row_states: HashMap<String, MouseStateHandle>,
    /// Cached host-favorite membership plus fixed-width add/remove actions.
    favorite_host_ids: std::collections::HashSet<String>,
    favorite_actions: HashMap<String, CompactRowAction>,
    unfavorite_actions: HashMap<String, CompactRowAction>,
    /// Registry node id to every live daemon host id reached through it. During
    /// cross-version recovery a node may temporarily own current and historical
    /// daemon connections; disconnect must close both.
    connected_host_ids: HashMap<String, Vec<String>>,
    connect_actions: HashMap<String, CompactRowAction>,
    disconnect_actions: HashMap<String, CompactRowAction>,
    connecting_actions: HashMap<String, CompactRowAction>,
    expand_actions: HashMap<String, CompactRowAction>,
    collapse_actions: HashMap<String, CompactRowAction>,
    refresh_actions: HashMap<String, CompactRowAction>,
    refreshing_actions: HashMap<String, CompactRowAction>,
    /// Per-row DraggableState — preserves drag progress across renders, so it must be cached in the view state.
    row_drag_states: HashMap<String, DraggableState>,
    /// Hover state of each node's name label; only this shows the name tooltip.
    name_tooltip_states: HashMap<String, MouseStateHandle>,

    context_menu_position: Option<Vector2F>,
    context_menu_target: Option<String>,
    context_menu_item_states: Vec<MouseStateHandle>,
    /// Keyboard highlight inside the open context menu.
    context_menu_highlight: Option<usize>,
    /// A delete awaiting confirmation, including the exact hosts and credentials
    /// affected. The impact is captured before the shared modal is
    /// shown, so the user never confirms an opaque folder-wide deletion.
    pending_delete: Option<PendingDelete>,
    delete_confirm_scroll_state: ClippedScrollStateHandle,
    delete_confirm_close_btn: ViewHandle<ActionButton>,
    delete_confirm_cancel_btn: ViewHandle<ActionButton>,
    delete_confirm_confirm_btn: ViewHandle<ActionButton>,
    /// A listed session awaiting confirmation before it is ended.
    pending_end: Option<PendingEndSession>,
    end_confirm_close_btn: ViewHandle<ActionButton>,
    end_confirm_cancel_btn: ViewHandle<ActionButton>,
    end_confirm_confirm_btn: ViewHandle<ActionButton>,

    /// The node currently being renamed (editor + node_id).
    rename_state: Option<RenameState>,

    /// `~/.ssh/config` candidates view-model — PRODUCT.md decision A/B/C/D/E.
    candidates: ModelHandle<CandidatesViewModel>,
    /// Hover state for each candidate row (key = alias).
    candidate_row_states: HashMap<String, MouseStateHandle>,
    /// Hover state for the section header's Refresh button.
    candidates_refresh_btn: MouseStateHandle,
    /// "Add a host" popover is open (opened by the toolbar "+").
    /// The `~/.ssh/config` suggestions are shown **only** while this is true, so
    /// nothing unsolicited ever appears in the saved list (PRODUCT decision:
    /// suggestions on-demand-when-adding, not always-on).
    adding_mode: bool,
    /// Candidate aliases ticked for the bulk import in the popover.
    add_selection: HashSet<String>,
    /// Search field at the top of the add popover: filters the suggestions and
    /// accepts `user@host[:port]` to create a host directly.
    /// Created when the popover first opens.
    add_search_editor: Option<ViewHandle<EditorView>>,
    /// Tailscale peers shown in the add popover; `None` until requested.
    tailscale_preview: Option<TailscalePreview>,
    /// Tailscale connect hosts ticked for the bulk import in the popover.
    tailscale_selection: HashSet<String>,
    tailscale_row_states: HashMap<String, MouseStateHandle>,
    add_create_btn: MouseStateHandle,
    /// The popover also lists candidates that are already in the saved tree.
    add_show_existing: bool,
    add_popover_scroll: ClippedScrollStateHandle,
    /// Hover state for the popover's footer buttons and its close button.
    add_blank_btn: MouseStateHandle,
    add_tailscale_btn: MouseStateHandle,
    add_import_btn: MouseStateHandle,
    add_existing_toggle_btn: MouseStateHandle,
    add_cancel_btn: MouseStateHandle,

    // --- Adopt-sidebar: per-host running daemon sessions (multi-session) ---
    /// Running daemon sessions per server node, fetched on demand via
    /// `headless_connect::list_daemon_sessions` (connect-to-list, so it also
    /// surfaces sessions that survived a restart / drop — the main use case).
    host_session_inventories:
        HashMap<String, crate::remote_server::session_inventory::HostSessionInventory>,
    /// Server node_ids whose session list is currently shown (expanded).
    sessions_expanded: std::collections::HashSet<String>,
    /// Hosts whose persistent-session disclosure has already been initialized.
    /// This lets connected persistent hosts reveal their sessions once without
    /// reopening a section the user deliberately collapsed.
    session_disclosure_seen: std::collections::HashSet<String>,
    /// Server node_ids with an in-flight session fetch and its tree generation.
    sessions_loading: HashMap<String, u64>,
    /// Lifecycle events arriving during a fetch require one follow-up inventory.
    sessions_refresh_pending: std::collections::HashSet<String>,
    /// Token of the most recently started inventory fetch; every fetch gets a
    /// fresh one, so a result never lands on a re-created node with the same id.
    session_fetch_seq: u64,
    /// Hosts whose in-flight fetch targets an endpoint that has changed since.
    stale_session_fetches: std::collections::HashSet<String>,
    /// Endpoint per server node as of the last tree load. Only a changed
    /// endpoint invalidates a host's inventory; other tree edits keep it.
    session_endpoints: HashMap<String, SessionEndpoint>,
    /// Server node_ids with an in-flight connect (daemon preflight/install or
    /// classic open). Gives instant feedback on the row and guards against
    /// double-triggering for the complete connection lifecycle. The Workspace
    /// owns completion and the watchdog, and clears this projection explicitly.
    connecting: std::collections::HashSet<String>,
    /// Server node_ids whose host has session resilience (Zaplexify persistent
    /// sessions) enabled — rendered with the mark. Refreshed with the tree.
    resilient_hosts: std::collections::HashSet<String>,
    /// Last fetch error per server node_id (shown inline under the host).
    sessions_error: HashMap<String, String>,
    session_recovery_actions: HashMap<String, ViewHandle<ActionButton>>,
    /// Hover/click state per session row, scoped by host, daemon runtime, PTY
    /// identity, and generation.
    session_row_states: HashMap<String, MouseStateHandle>,
    /// Fixed-width open actions for both daemon and tmux/byobu sessions. The
    /// flag records whether the action shows an existing tab in this window.
    session_open_actions: HashMap<String, (bool, CompactRowAction)>,
    /// End actions of listed daemon sessions that are not open here.
    session_end_actions: HashMap<String, CompactRowAction>,
    /// Native session rows open in this window, keyed like their row state.
    local_session_panes: HashMap<String, LocalSessionPane>,
    /// Pane configurations whose title changes refresh `local_session_panes`.
    observed_pane_configurations: HashMap<EntityId, WeakModelHandle<PaneConfiguration>>,
    /// Shared scroll position for the add-host block and saved host tree.
    content_scroll_state: ClippedScrollStateHandle,
    tailscale_discovery_in_flight: bool,
    command_factory: Arc<dyn WorkspaceCommandFactory>,
}

impl SshManagerPanel {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        Self::new_with_command_factory(Arc::new(DefaultWorkspaceCommandFactory), ctx)
    }

    pub(crate) fn set_connecting(
        &mut self,
        node_id: &str,
        connecting: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let changed = if connecting {
            self.connecting.insert(node_id.to_string())
        } else {
            self.connecting.remove(node_id)
        };
        if changed {
            ctx.notify();
        }
    }

    fn new_with_command_factory(
        command_factory: Arc<dyn WorkspaceCommandFactory>,
        ctx: &mut ViewContext<Self>,
    ) -> Self {
        let candidates = ctx.add_model(|_| CandidatesViewModel::new());
        let delete_confirm_close_btn =
            ctx.add_view(|_| modal_frame::close_button(SshManagerPanelAction::CancelDelete));
        let delete_confirm_cancel_btn = ctx.add_typed_action_view(|_| {
            modal_frame::cancel_button(
                crate::t!("common-cancel"),
                SshManagerPanelAction::CancelDelete,
            )
        });
        let delete_confirm_confirm_btn = ctx.add_typed_action_view(|_| {
            modal_frame::confirm_button(
                crate::t!("common-delete"),
                ConfirmKind::Destructive,
                SshManagerPanelAction::ConfirmDelete,
            )
        });
        let end_confirm_close_btn =
            ctx.add_view(|_| modal_frame::close_button(SshManagerPanelAction::CancelEndSession));
        let end_confirm_cancel_btn = ctx.add_typed_action_view(|_| {
            modal_frame::cancel_button(
                crate::t!("common-cancel"),
                SshManagerPanelAction::CancelEndSession,
            )
        });
        let end_confirm_confirm_btn = ctx.add_typed_action_view(|_| {
            modal_frame::confirm_button(
                crate::t!("workspace-left-panel-ssh-manager-session-end-confirm"),
                ConfirmKind::Destructive,
                SshManagerPanelAction::ConfirmEndSession,
            )
        });

        let mut me = Self {
            nodes: Vec::new(),
            depths: HashMap::new(),
            selected_id: None,
            focused_row: None,
            keyboard_focused: false,
            add_folder_btn: CompactRowAction::new(
                Icon::Folder,
                crate::t!("workspace-left-panel-ssh-manager-menu-new-folder"),
                SshManagerPanelAction::AddRootFolder,
                ctx,
            ),
            add_server_btn: CompactRowAction::new(
                Icon::Plus,
                crate::t!("workspace-left-panel-ssh-manager-add-heading"),
                SshManagerPanelAction::OpenAddPopover,
                ctx,
            ),
            collapse_all_btn: CompactRowAction::new(
                Icon::ChevronUp,
                crate::t!("workspace-left-panel-ssh-manager-collapse-all"),
                SshManagerPanelAction::ToggleAllFolders,
                ctx,
            ),
            expand_all_btn: CompactRowAction::new(
                Icon::ChevronDown,
                crate::t!("workspace-left-panel-ssh-manager-expand-all"),
                SshManagerPanelAction::ToggleAllFolders,
                ctx,
            ),
            tree_mouse_state: MouseStateHandle::default(),
            row_states: HashMap::new(),
            favorite_host_ids: std::collections::HashSet::new(),
            favorite_actions: HashMap::new(),
            unfavorite_actions: HashMap::new(),
            connected_host_ids: HashMap::new(),
            connect_actions: HashMap::new(),
            disconnect_actions: HashMap::new(),
            connecting_actions: HashMap::new(),
            expand_actions: HashMap::new(),
            collapse_actions: HashMap::new(),
            refresh_actions: HashMap::new(),
            refreshing_actions: HashMap::new(),
            row_drag_states: HashMap::new(),
            name_tooltip_states: HashMap::new(),
            context_menu_position: None,
            context_menu_target: None,
            pending_delete: None,
            delete_confirm_scroll_state: ClippedScrollStateHandle::default(),
            delete_confirm_close_btn,
            delete_confirm_cancel_btn,
            delete_confirm_confirm_btn,
            pending_end: None,
            end_confirm_close_btn,
            end_confirm_cancel_btn,
            end_confirm_confirm_btn,
            context_menu_highlight: None,
            context_menu_item_states: (0..MAX_CONTEXT_MENU_ITEMS)
                .map(|_| MouseStateHandle::default())
                .collect(),
            rename_state: None,
            candidates,
            candidate_row_states: HashMap::new(),
            candidates_refresh_btn: MouseStateHandle::default(),
            adding_mode: false,
            add_selection: HashSet::new(),
            add_search_editor: None,
            tailscale_preview: None,
            tailscale_selection: HashSet::new(),
            tailscale_row_states: HashMap::new(),
            add_create_btn: MouseStateHandle::default(),
            add_show_existing: false,
            add_popover_scroll: ClippedScrollStateHandle::default(),
            add_blank_btn: MouseStateHandle::default(),
            add_tailscale_btn: MouseStateHandle::default(),
            add_import_btn: MouseStateHandle::default(),
            add_existing_toggle_btn: MouseStateHandle::default(),
            add_cancel_btn: MouseStateHandle::default(),
            host_session_inventories: HashMap::new(),
            sessions_expanded: std::collections::HashSet::new(),
            session_disclosure_seen: std::collections::HashSet::new(),
            sessions_loading: HashMap::new(),
            sessions_refresh_pending: std::collections::HashSet::new(),
            session_fetch_seq: 0,
            stale_session_fetches: std::collections::HashSet::new(),
            session_endpoints: HashMap::new(),
            connecting: std::collections::HashSet::new(),
            resilient_hosts: std::collections::HashSet::new(),
            sessions_error: HashMap::new(),
            session_recovery_actions: HashMap::new(),
            session_row_states: HashMap::new(),
            session_open_actions: HashMap::new(),
            session_end_actions: HashMap::new(),
            local_session_panes: HashMap::new(),
            observed_pane_configurations: HashMap::new(),
            content_scroll_state: ClippedScrollStateHandle::default(),
            tailscale_discovery_in_flight: false,
            command_factory,
        };
        // `~/.ssh/config` is read on-demand only when the user opens the "Add a
        // host" block (`on_toggle_add_mode`) — never unsolicited on mount, so the
        // saved list never shows hosts the user didn't deliberately add.
        me.refresh_tree(ctx);
        me.sync_favorite_hosts(ctx);

        ctx.subscribe_to_model(
            &SshTreeChangedNotifier::handle(ctx),
            |me, _, event, ctx| match event {
                SshTreeChangedEvent::TreeChanged => me.refresh_tree(ctx),
            },
        );
        ctx.subscribe_to_model(&FavoritesStore::handle(ctx), |me, _, _, ctx| {
            me.sync_favorite_hosts(ctx);
            ctx.notify();
        });
        ctx.subscribe_to_model(&RemoteServerManager::handle(ctx), |me, _, event, ctx| {
            if matches!(
                event,
                RemoteServerManagerEvent::HostConnected { .. }
                    | RemoteServerManagerEvent::HostDisconnected { .. }
                    | RemoteServerManagerEvent::SessionConnected { .. }
                    | RemoteServerManagerEvent::SessionDisconnected { .. }
                    | RemoteServerManagerEvent::SessionReconnected { .. }
                    | RemoteServerManagerEvent::SessionDeregistered { .. }
                    | RemoteServerManagerEvent::SessionExited { .. }
                    | RemoteServerManagerEvent::SessionOpened { .. }
                    | RemoteServerManagerEvent::SessionInventoryChanged { .. }
            ) {
                me.sync_local_session_panes(ctx);
                me.sync_connected_hosts(ctx);
                ctx.notify();
            }
        });

        // Listen for SshSettings changes; refresh the candidates section when the auto-discovery toggle flips.
        ctx.subscribe_to_model(&SshSettings::handle(ctx), |me, _, _, ctx| {
            me.candidates.update(ctx, |vm, ctx| vm.refresh(ctx));
            me.sync_candidate_row_states(ctx);
            ctx.notify();
        });

        me
    }

    fn sync_favorite_hosts(&mut self, ctx: &mut ViewContext<Self>) {
        self.favorite_host_ids = FavoritesStore::as_ref(ctx)
            .items()
            .iter()
            .filter(|favorite| favorite.kind == FavoriteKind::Host)
            .map(|favorite| favorite.target.clone())
            .collect();
    }

    #[cfg(test)]
    pub(crate) fn set_nodes_for_test(&mut self, nodes: Vec<SshNode>, ctx: &mut ViewContext<Self>) {
        let listed: Vec<String> = self
            .host_session_inventories
            .keys()
            .chain(self.sessions_loading.keys())
            .chain(self.sessions_error.keys())
            .cloned()
            .collect();
        for node_id in listed {
            self.invalidate_session_inventory(&node_id);
        }
        self.depths = compute_depths(&nodes);
        self.nodes = sort_for_display(nodes, &self.depths);
        self.sync_node_derived_state(ctx);
    }

    fn sync_connected_hosts(&mut self, ctx: &mut ViewContext<Self>) {
        self.sync_connected_host_ids(ctx);
        for node_id in self.session_refresh_ids() {
            self.fetch_sessions(node_id, ctx);
        }
    }

    fn sync_connected_host_ids(&mut self, ctx: &mut ViewContext<Self>) {
        self.connected_host_ids = connected_hosts_by_registry_node(
            RemoteServerManager::as_ref(ctx).connected_registry_hosts(),
        );
        self.auto_reveal_connected_sessions();
    }

    fn session_refresh_ids(&self) -> Vec<String> {
        self.sessions_expanded
            .iter()
            .filter(|node_id| self.resilient_hosts.contains(*node_id))
            .cloned()
            .collect()
    }

    fn auto_reveal_connected_sessions(&mut self) {
        let newly_visible: Vec<String> = self
            .connected_host_ids
            .keys()
            .filter(|node_id| {
                self.resilient_hosts.contains(*node_id)
                    && !self.session_disclosure_seen.contains(*node_id)
            })
            .cloned()
            .collect();
        for node_id in newly_visible {
            self.session_disclosure_seen.insert(node_id.clone());
            self.sessions_expanded.insert(node_id.clone());
        }
    }

    fn sync_node_derived_state(&mut self, ctx: &mut ViewContext<Self>) {
        let active_ids: std::collections::HashSet<String> =
            self.nodes.iter().map(|node| node.id.clone()).collect();
        self.row_states.retain(|id, _| active_ids.contains(id));
        self.row_drag_states.retain(|id, _| active_ids.contains(id));
        self.name_tooltip_states
            .retain(|id, _| active_ids.contains(id));
        for node in &self.nodes {
            self.row_states.entry(node.id.clone()).or_default();
            self.row_drag_states.entry(node.id.clone()).or_default();
            self.name_tooltip_states.entry(node.id.clone()).or_default();
        }

        let server_ids: std::collections::HashSet<String> = self
            .nodes
            .iter()
            .filter(|node| node.kind == NodeKind::Server)
            .map(|node| node.id.clone())
            .collect();
        self.favorite_actions
            .retain(|id, _| server_ids.contains(id));
        self.unfavorite_actions
            .retain(|id, _| server_ids.contains(id));
        self.connect_actions.retain(|id, _| server_ids.contains(id));
        self.disconnect_actions
            .retain(|id, _| server_ids.contains(id));
        self.connecting_actions
            .retain(|id, _| server_ids.contains(id));
        self.expand_actions.retain(|id, _| server_ids.contains(id));
        self.collapse_actions
            .retain(|id, _| server_ids.contains(id));
        self.refresh_actions.retain(|id, _| server_ids.contains(id));
        self.refreshing_actions
            .retain(|id, _| server_ids.contains(id));
        self.session_recovery_actions
            .retain(|id, _| server_ids.contains(id));
        for node_id in server_ids {
            self.session_recovery_actions
                .entry(node_id.clone())
                .or_insert_with(|| {
                    let id = node_id.clone();
                    ctx.add_typed_action_view(|_| {
                        ActionButton::new(
                            crate::t!("workspace-left-panel-ssh-manager-connect-sessions"),
                            SecondaryTheme,
                        )
                        .on_click(move |ctx| {
                            ctx.dispatch_typed_action(SshManagerPanelAction::ConnectForSessions(
                                id.clone(),
                            ))
                        })
                    })
                });
            for (actions, icon, tooltip, action) in [
                (
                    &mut self.connecting_actions,
                    crate::ui_components::icons::Icon::Loading,
                    crate::t!("workspace-left-panel-ssh-manager-connecting"),
                    SshManagerPanelAction::ToggleConnection(node_id.clone()),
                ),
                (
                    &mut self.expand_actions,
                    crate::ui_components::icons::Icon::ChevronRight,
                    crate::t!("workspace-left-panel-ssh-manager-sessions-expand"),
                    SshManagerPanelAction::ToggleSessions(node_id.clone()),
                ),
                (
                    &mut self.collapse_actions,
                    crate::ui_components::icons::Icon::ChevronDown,
                    crate::t!("workspace-left-panel-ssh-manager-sessions-collapse"),
                    SshManagerPanelAction::ToggleSessions(node_id.clone()),
                ),
                (
                    &mut self.refresh_actions,
                    crate::ui_components::icons::Icon::Refresh,
                    crate::t!("workspace-left-panel-ssh-manager-menu-refresh-sessions"),
                    SshManagerPanelAction::RefreshSessions(node_id.clone()),
                ),
                (
                    &mut self.refreshing_actions,
                    crate::ui_components::icons::Icon::Loading,
                    crate::t!("workspace-left-panel-ssh-manager-sessions-refreshing"),
                    SshManagerPanelAction::RefreshSessions(node_id.clone()),
                ),
            ] {
                actions
                    .entry(node_id.clone())
                    .or_insert_with(|| CompactRowAction::new(icon, tooltip, action, ctx));
            }
            self.favorite_actions
                .entry(node_id.clone())
                .or_insert_with(|| {
                    CompactRowAction::new(
                        crate::ui_components::icons::Icon::Star,
                        crate::t!("cockpit-tt-favorite-add"),
                        SshManagerPanelAction::ToggleFavorite(node_id.clone()),
                        ctx,
                    )
                });
            self.unfavorite_actions
                .entry(node_id.clone())
                .or_insert_with(|| {
                    CompactRowAction::new(
                        crate::ui_components::icons::Icon::StarFilled,
                        crate::t!("cockpit-tt-favorite-remove"),
                        SshManagerPanelAction::ToggleFavorite(node_id.clone()),
                        ctx,
                    )
                });
            self.connect_actions
                .entry(node_id.clone())
                .or_insert_with(|| {
                    CompactRowAction::new(
                        crate::ui_components::icons::Icon::PlugDisconnected,
                        crate::t!("workspace-left-panel-ssh-manager-connect"),
                        SshManagerPanelAction::ToggleConnection(node_id.clone()),
                        ctx,
                    )
                });
            self.disconnect_actions
                .entry(node_id.clone())
                .or_insert_with(|| {
                    CompactRowAction::new_with_icon_ansi_color(
                        crate::ui_components::icons::Icon::PlugConnected,
                        Some(AnsiColorIdentifier::Green),
                        crate::t!("workspace-left-panel-ssh-manager-disconnect"),
                        SshManagerPanelAction::ToggleConnection(node_id),
                        ctx,
                    )
                });
        }

        // Prune per-host adopt-session state for nodes that were deleted, so these
        // maps don't grow unbounded across deletions (keyed by node_id; the
        // row-state map carries host, daemon runtime, PTY identity, and generation.
        self.host_session_inventories
            .retain(|id, _| active_ids.contains(id));
        self.sessions_expanded.retain(|id| active_ids.contains(id));
        self.session_disclosure_seen
            .retain(|id| active_ids.contains(id));
        self.sessions_loading
            .retain(|id, _| active_ids.contains(id));
        self.sessions_refresh_pending
            .retain(|id| active_ids.contains(id));
        self.stale_session_fetches
            .retain(|id| active_ids.contains(id));
        self.sessions_error.retain(|id, _| active_ids.contains(id));
        self.session_row_states.retain(|key, _| {
            key.split(':')
                .next()
                .is_some_and(|node_id| active_ids.contains(node_id))
        });
        self.session_open_actions.retain(|key, _| {
            key.split(':')
                .next()
                .is_some_and(|node_id| active_ids.contains(node_id))
        });
        self.session_end_actions.retain(|key, _| {
            key.split(':')
                .next()
                .is_some_and(|node_id| active_ids.contains(node_id))
        });
    }

    fn refresh_tree(&mut self, ctx: &mut ViewContext<Self>) {
        match warp_ssh_manager::with_conn(|c| Ok(SshRepository::list_nodes(c)?)) {
            Ok(nodes) => {
                let (endpoints, resilient_hosts) = load_session_endpoints(&nodes);
                self.apply_tree(nodes, endpoints, resilient_hosts, ctx);
            }
            Err(e) => {
                log::error!("ssh_manager: failed to load tree: {e:?}");
                ctx.emit(SshManagerPanelEvent::PersistenceError(e.to_string()));
            }
        }

        // Tree changed → recompute the "Added" set (PRODUCT.md decision E). "Imported" is determined by
        // `server.host == candidate.alias` — aligned with ImportCandidate's write
        // semantics (decision I: on import, `server.host = alias`).
        let auto_discover = *SshSettings::as_ref(ctx).enable_ssh_auto_discovery.value();
        if auto_discover {
            let hosts = list_server_hosts();
            self.candidates
                .update(ctx, |vm, ctx| vm.on_tree_changed(hosts, ctx));
            self.sync_candidate_row_states(ctx);
        }

        ctx.notify();
    }

    /// Applies a freshly loaded tree. Session inventories survive unless their
    /// host's endpoint changed; only changed or not yet listed expanded hosts
    /// are fetched again.
    fn apply_tree(
        &mut self,
        nodes: Vec<SshNode>,
        endpoints: HashMap<String, SessionEndpoint>,
        resilient_hosts: std::collections::HashSet<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        let changed: std::collections::HashSet<String> = self
            .session_endpoints
            .keys()
            .chain(endpoints.keys())
            .filter(|id| self.session_endpoints.get(*id) != endpoints.get(*id))
            .cloned()
            .collect();
        for node_id in &changed {
            self.invalidate_session_inventory(node_id);
        }
        self.session_endpoints = endpoints;
        self.depths = compute_depths(&nodes);
        self.nodes = sort_for_display(nodes, &self.depths);
        if let Some(id) = self.selected_id.clone() {
            if !self.nodes.iter().any(|n| n.id == id) {
                self.selected_id = None;
            }
        }
        // If the node being renamed was deleted externally, clear rename_state
        if let Some(rs) = self.rename_state.as_ref() {
            if !self.nodes.iter().any(|n| n.id == rs.node_id) {
                self.rename_state = None;
            }
        }
        // Any tree mutation invalidates the captured host/credential
        // impact. Close the modal rather than let the user confirm
        // against a stale folder snapshot.
        if self.pending_delete.is_some() {
            self.pending_delete = None;
        }
        // Which hosts have Zaplexify persistence enabled (mark).
        self.resilient_hosts = resilient_hosts;

        self.sync_node_derived_state(ctx);
        self.sync_connected_host_ids(ctx);
        for node_id in self.sessions_to_fetch_after_tree_change(&changed) {
            self.fetch_sessions(node_id, ctx);
        }
    }

    /// Expanded hosts whose endpoint changed, plus persistent hosts revealed
    /// without any listing yet. Unchanged listed hosts keep their inventory.
    fn sessions_to_fetch_after_tree_change(
        &self,
        changed: &std::collections::HashSet<String>,
    ) -> Vec<String> {
        self.sessions_expanded
            .iter()
            .filter(|id| {
                changed.contains(*id)
                    || (self.resilient_hosts.contains(*id) && !self.has_session_listing(id))
            })
            .cloned()
            .collect()
    }

    /// Keep the key sets of `candidate_row_states` / `candidate_add_states` in sync with the current
    /// candidates view-model's aliases. Surplus hover states are dropped (freeing memory),
    /// and missing aliases get a default state (so a newly added row doesn't lose state on its first hover).
    fn sync_candidate_row_states(&mut self, ctx: &mut ViewContext<Self>) {
        let aliases: Vec<String> = self
            .candidates
            .as_ref(ctx)
            .rows()
            .into_iter()
            .filter_map(|r| match r {
                CandidateRow::Candidate { alias, .. } => Some(alias),
                CandidateRow::Header { .. }
                | CandidateRow::NotFound { .. }
                | CandidateRow::Empty { .. }
                | CandidateRow::Error { .. } => None,
            })
            .collect();
        let alias_set: std::collections::HashSet<&str> =
            aliases.iter().map(|s| s.as_str()).collect();
        self.candidate_row_states
            .retain(|k, _| alias_set.contains(k.as_str()));
        self.add_selection
            .retain(|k| alias_set.contains(k.as_str()));
        for a in aliases {
            self.candidate_row_states.entry(a).or_default();
        }
    }

    /// Create a new folder. When `parent` is None, it is created at the root level.
    fn on_add_folder_with_parent(&mut self, parent: Option<String>, ctx: &mut ViewContext<Self>) {
        let base_name = crate::t!("workspace-left-panel-ssh-manager-default-folder-name");
        let result = warp_ssh_manager::with_conn(|c| {
            let name = unique_name(c, parent.as_deref(), &base_name)?;
            Ok(SshRepository::create_folder(c, parent.as_deref(), &name)?)
        });
        match result {
            Ok(node) => {
                let new_id = node.id.clone();
                self.selected_id = Some(new_id.clone());
                self.focused_row = Some(FocusedRow::Node(new_id.clone()));
                self.refresh_tree(ctx);
                // Rename right after creating — Drive convention.
                self.enter_rename(new_id, true, ctx);
            }
            Err(e) => {
                log::error!("ssh_manager: create folder failed: {e:?}");
                ctx.emit(SshManagerPanelEvent::PersistenceError(e.to_string()));
            }
        }
    }

    /// Bulk import of everything ticked in the add popover: `~/.ssh/config`
    /// candidates in config order, then Tailscale peers. A single config import
    /// opens the new server's editor like a manual add; a bulk import only
    /// selects the last new host.
    fn on_import_selected_candidates(&mut self, ctx: &mut ViewContext<Self>) {
        let aliases: Vec<String> = self
            .candidates
            .as_ref(ctx)
            .rows()
            .into_iter()
            .filter_map(|row| match row {
                CandidateRow::Candidate { alias, added, .. }
                    if !added && self.add_selection.contains(&alias) =>
                {
                    Some(alias)
                }
                CandidateRow::Candidate { .. }
                | CandidateRow::Header { .. }
                | CandidateRow::NotFound { .. }
                | CandidateRow::Empty { .. }
                | CandidateRow::Error { .. } => None,
            })
            .collect();
        let peers: Vec<TailscaleHost> = match &self.tailscale_preview {
            Some(TailscalePreview::Loaded { peers, saved_hosts }) => peers
                .iter()
                .filter(|peer| {
                    peer.online
                        && !saved_hosts.contains(peer.connect_host())
                        && self.tailscale_selection.contains(peer.connect_host())
                })
                .cloned()
                .collect(),
            Some(TailscalePreview::Loading) | Some(TailscalePreview::Failed(_)) | None => {
                Vec::new()
            }
        };
        if aliases.is_empty() && peers.is_empty() {
            return;
        }
        // Importing is an explicit, deliberate add — close the popover.
        self.close_add_popover(ctx);
        let new_ids: Vec<String> = aliases
            .iter()
            .filter_map(|alias| self.import_candidate(alias, ctx))
            .collect();
        let parent = self.parent_for_new_node();
        let imported_peers = if peers.is_empty() {
            0
        } else {
            match warp_ssh_manager::with_conn(|conn| {
                import_tailscale_hosts(conn, parent.as_deref(), &peers)
            }) {
                Ok(count) => count,
                Err(error) => {
                    log::error!("ssh_manager: Tailscale import failed: {error:?}");
                    ctx.emit(SshManagerPanelEvent::PersistenceError(crate::t!(
                        "workspace-left-panel-ssh-manager-tailscale-import-failed",
                        error = error.to_string()
                    )));
                    0
                }
            }
        };
        if new_ids.is_empty() && imported_peers == 0 {
            ctx.notify();
            return;
        }
        if let Some(last_id) = new_ids.last() {
            self.selected_id = Some(last_id.clone());
            self.focused_row = Some(FocusedRow::Node(last_id.clone()));
        }
        self.refresh_tree(ctx);
        if let ([only_id], 0) = (new_ids.as_slice(), imported_peers) {
            // Consistent with manual creation: open the central editor pane so the user can fill in the password / tweak fields.
            ctx.emit(SshManagerPanelEvent::OpenServerEditor {
                node_id: only_id.clone(),
            });
        }
        // Broadcast the tree change — the candidates' added_aliases refreshes from it.
        SshTreeChangedNotifier::handle(ctx).update(ctx, |_, ctx| {
            ctx.emit(SshTreeChangedEvent::TreeChanged);
        });
    }

    /// Import one candidate from `~/.ssh/config` as a new saved server and
    /// return the new node id; errors are reported to the user and yield `None`.
    ///
    /// Field mapping follows TECH.md §3.3 / PRODUCT.md decision I/J/K strictly:
    /// - `server.host = alias` (preserves OpenSSH alias semantics, so launching `ssh` can still apply
    ///   `ProxyJump` and other directives from `~/.ssh/config`);
    /// - a missing Port defaults to 22, while a declared invalid Port is rejected;
    /// - `auth_type = Key if identity_file.is_some() else Password` (decision J);
    /// - `notes = "Imported from <resolved path>"` (so the user can later trace the source).
    ///
    /// Written via `SshRepository::create_server`, taking the same persistence path as a manual "New server"
    /// — so any schema change to that SQLite row is automatically followed by the import path.
    fn import_candidate(&mut self, alias: &str, ctx: &mut ViewContext<Self>) -> Option<String> {
        let candidate = self
            .candidates
            .read(ctx, |vm, _| vm.find_candidate(alias).cloned());
        let Some(c) = candidate else {
            log::warn!("ssh_manager: import candidate alias not found: {alias}");
            return None;
        };
        let path_display = self
            .candidates
            .read(ctx, |vm, _| vm.path_display())
            .unwrap_or_default();

        let endpoint = match validate_candidate_endpoint(&c) {
            Ok(endpoint) => endpoint,
            Err(error) => {
                ctx.emit(SshManagerPanelEvent::PersistenceError(
                    endpoint_validation_message(error),
                ));
                return None;
            }
        };
        let auth_type = if c.identity_file.is_some() {
            AuthType::Key
        } else {
            AuthType::Password
        };
        let info = SshServerInfo {
            node_id: String::new(),
            // PRODUCT.md decision I: store the alias rather than the resolved HostName.
            host: endpoint.host,
            port: endpoint.port,
            username: c.user.clone().unwrap_or_default(),
            auth_type,
            key_path: c
                .identity_file
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
            credential_id: None,
            startup_command: None,
            // Persisted text: composed without a Fluent placeable so no bidi
            // isolates end up in the stored note.
            notes: Some(format!(
                "{} {path_display}",
                crate::t!("workspace-left-panel-ssh-manager-note-imported-from")
            )),
            last_connected_at: None,
            session_resilience: warp_ssh_manager::SessionResilience::default(),
            ring_ceiling_mb: 0,
        };

        let parent = self.parent_for_new_node();
        let result = warp_ssh_manager::with_conn(|conn| {
            // Same "auto-deduplicate" naming logic as the manual "New server" (unique_name);
            // the first candidate uses the alias as its name, and on collision appends " 2", " 3", …
            let name = unique_name(conn, parent.as_deref(), &c.alias)?;
            Ok(SshRepository::create_server(
                conn,
                parent.as_deref(),
                &name,
                &info,
            )?)
        });
        match result {
            Ok(node) => Some(node.id),
            Err(e) => {
                log::error!("ssh_manager: import candidate failed: {e:?}");
                ctx.emit(SshManagerPanelEvent::PersistenceError(e.to_string()));
                None
            }
        }
    }

    /// The popover's search field, created on first use (like the rename
    /// editor) so the panel holds no editor while nobody adds a host.
    fn ensure_add_search_editor(&mut self, ctx: &mut ViewContext<Self>) -> ViewHandle<EditorView> {
        if let Some(editor) = &self.add_search_editor {
            return editor.clone();
        }
        let editor = ctx.add_typed_action_view(|ctx| {
            let appearance = warp_core::ui::appearance::Appearance::as_ref(ctx);
            let theme = appearance.theme();
            let options = SingleLineEditorOptions {
                is_password: false,
                text: TextOptions {
                    font_size_override: Some(appearance.ui_font_body_large()),
                    font_family_override: Some(appearance.ui_font_family()),
                    text_colors_override: Some(TextColors {
                        default_color: theme.active_ui_text_color(),
                        disabled_color: theme.disabled_ui_text_color(),
                        hint_color: theme.disabled_ui_text_color(),
                    }),
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut editor = EditorView::single_line(options, ctx);
            editor.set_placeholder_text(
                crate::t!("workspace-left-panel-ssh-manager-add-search-placeholder"),
                ctx,
            );
            editor
        });
        ctx.subscribe_to_view(&editor, |me, _, event, ctx| match event {
            EditorEvent::Enter => me.on_add_search_enter(ctx),
            EditorEvent::Escape => {
                me.close_add_popover(ctx);
                ctx.notify();
            }
            EditorEvent::Edited(_) => ctx.notify(),
            _ => {}
        });

        self.add_search_editor = Some(editor.clone());
        editor
    }

    fn add_search_query(&self, app: &AppContext) -> String {
        self.add_search_editor
            .as_ref()
            .map(|editor| editor.as_ref(app).buffer_text(app))
            .unwrap_or_default()
    }

    /// Toolbar "+" — open the "Add a host" popover. Re-reads `~/.ssh/config` so
    /// the suggestions reflect the current file (the user may have edited it
    /// since the panel mounted) and focuses the search field. A click on "+"
    /// while the popover is open first dismisses it as an outside click, so "+"
    /// always (re)opens it.
    fn on_open_add_popover(&mut self, ctx: &mut ViewContext<Self>) {
        self.adding_mode = true;
        self.add_selection.clear();
        self.tailscale_selection.clear();
        self.tailscale_preview = None;
        self.add_show_existing = false;
        let editor = self.ensure_add_search_editor(ctx);
        editor.update(ctx, |editor, ctx| editor.clear_buffer(ctx));
        self.candidates.update(ctx, |vm, ctx| vm.refresh(ctx));
        self.sync_candidate_row_states(ctx);
        ctx.focus(&editor);
        ctx.notify();
    }

    /// Closing is a pure UI change; it never touches the saved list.
    fn close_add_popover(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.adding_mode {
            return;
        }
        self.adding_mode = false;
        self.add_selection.clear();
        self.tailscale_selection.clear();
        if let Some(editor) = &self.add_search_editor {
            editor.update(ctx, |editor, ctx| editor.clear_buffer(ctx));
        }
        ctx.focus_self();
    }

    /// Return in the popover search: create the typed `user@host` host, or
    /// import what is ticked.
    fn on_add_search_enter(&mut self, ctx: &mut ViewContext<Self>) {
        let query = self.add_search_query(ctx);
        if parse_typed_endpoint(&query).is_some() {
            self.on_create_typed_host(ctx);
        } else {
            self.on_import_selected_candidates(ctx);
        }
    }

    /// Creates a server from the `user@host[:port]` typed into the popover
    /// search and opens its editor, like a manual add.
    fn on_create_typed_host(&mut self, ctx: &mut ViewContext<Self>) {
        let query = self.add_search_query(ctx);
        let Some(endpoint) = parse_typed_endpoint(&query) else {
            return;
        };
        self.close_add_popover(ctx);
        let parent = self.parent_for_new_node();
        let mut info = SshServerInfo::new_default(String::new());
        info.host = endpoint.host.clone();
        info.username = endpoint.user;
        if let Some(port) = endpoint.port {
            info.port = port;
        }
        let result = warp_ssh_manager::with_conn(|c| {
            let name = unique_name(c, parent.as_deref(), &endpoint.host)?;
            Ok(SshRepository::create_server(
                c,
                parent.as_deref(),
                &name,
                &info,
            )?)
        });
        match result {
            Ok(node) => {
                let new_id = node.id.clone();
                self.selected_id = Some(new_id.clone());
                self.focused_row = Some(FocusedRow::Node(new_id.clone()));
                self.refresh_tree(ctx);
                ctx.emit(SshManagerPanelEvent::OpenServerEditor { node_id: new_id });
                SshTreeChangedNotifier::handle(ctx).update(ctx, |_, ctx| {
                    ctx.emit(SshTreeChangedEvent::TreeChanged);
                });
            }
            Err(e) => {
                log::error!("ssh_manager: create typed server failed: {e:?}");
                ctx.emit(SshManagerPanelEvent::PersistenceError(e.to_string()));
            }
        }
    }

    fn on_add_server(&mut self, ctx: &mut ViewContext<Self>) {
        // Either path out of the add popover (create blank / import) closes it.
        self.close_add_popover(ctx);
        let parent = self.parent_for_new_node();
        let info_template = SshServerInfo::new_default(String::new());
        let base_name = crate::t!("workspace-left-panel-ssh-manager-default-server-name");
        let result = warp_ssh_manager::with_conn(|c| {
            let name = unique_name(c, parent.as_deref(), &base_name)?;
            Ok(SshRepository::create_server(
                c,
                parent.as_deref(),
                &name,
                &info_template,
            )?)
        });
        match result {
            Ok(node) => {
                let new_id = node.id.clone();
                self.selected_id = Some(new_id.clone());
                self.focused_row = Some(FocusedRow::Node(new_id.clone()));
                self.refresh_tree(ctx);
                // After creating a server, open the central editor pane (user fills in fields) — the name is edited
                // there together with the other fields, not inline in the tree.
                ctx.emit(SshManagerPanelEvent::OpenServerEditor { node_id: new_id });
            }
            Err(e) => {
                log::error!("ssh_manager: create server failed: {e:?}");
                ctx.emit(SshManagerPanelEvent::PersistenceError(e.to_string()));
            }
        }
    }

    /// Loads the Tailscale peers into the add popover so the user can pick
    /// which to add. Runs `tailscale status --json` (a fast local command),
    /// parses it via [`crate::cockpit::tailscale`], and marks peers whose host
    /// is already saved.
    fn on_discover_tailscale(&mut self, ctx: &mut ViewContext<Self>) {
        if self.tailscale_discovery_in_flight {
            return;
        }
        self.tailscale_discovery_in_flight = true;
        self.tailscale_preview = Some(TailscalePreview::Loading);
        let command_factory = self.command_factory.clone();
        ctx.notify();
        ctx.spawn(
            async move {
                let output = tailscale_status_output(command_factory).await?;
                if !output.status.success() {
                    return Err(crate::t!(
                        "workspace-left-panel-ssh-manager-tailscale-unavailable"
                    ));
                }
                let json = String::from_utf8_lossy(&output.stdout).into_owned();
                let peers = crate::cockpit::tailscale::parse_tailscale_status(&json);
                let saved_hosts = tokio::task::spawn_blocking(|| {
                    warp_ssh_manager::with_conn(|conn| saved_server_hosts(conn))
                })
                .await
                .map_err(|error| error.to_string())?
                .map_err(|error| error.to_string())?;
                Ok((peers, saved_hosts))
            },
            |me, result, ctx| {
                me.tailscale_discovery_in_flight = false;
                me.tailscale_preview = Some(match result {
                    Ok((peers, saved_hosts)) => {
                        me.tailscale_row_states = peers
                            .iter()
                            .map(|peer| {
                                let host = peer.connect_host().to_string();
                                let state =
                                    me.tailscale_row_states.remove(&host).unwrap_or_default();
                                (host, state)
                            })
                            .collect();
                        TailscalePreview::Loaded { peers, saved_hosts }
                    }
                    Err(error) => {
                        log::error!("ssh_manager: Tailscale discovery failed: {error}");
                        TailscalePreview::Failed(error)
                    }
                });
                ctx.notify();
            },
        );
    }

    fn on_clone_server(&mut self, source_id: &str, ctx: &mut ViewContext<Self>) {
        let source_id = source_id.to_string();
        let result = warp_ssh_manager::with_conn(|c| {
            let source_info = SshRepository::get_server(c, &source_id)?
                .ok_or_else(|| warp_ssh_manager::SshRepositoryError::NotFound(source_id.clone()))?;
            let source_node = SshRepository::list_nodes(c)?
                .into_iter()
                .find(|n| n.id == source_id)
                .ok_or_else(|| warp_ssh_manager::SshRepositoryError::NotFound(source_id.clone()))?;

            let parent = source_node.parent_id;
            let cloned_info = SshServerInfo::clone_from_template(&source_info, String::new());
            // Persisted name: composed without a Fluent placeable so no bidi
            // isolates end up in the stored name.
            let name = unique_name(
                c,
                parent.as_deref(),
                &format!(
                    "{} {}",
                    source_node.name,
                    crate::t!("workspace-left-panel-ssh-manager-clone-name-suffix")
                ),
            )?;

            let store = KeychainSecretStore;
            Ok(clone_server_with_secrets(
                c,
                &store,
                &source_id,
                parent.as_deref(),
                &name,
                &cloned_info,
            )?)
        });
        match result {
            Ok(node) => {
                let new_id = node.id.clone();
                self.selected_id = Some(new_id.clone());
                self.focused_row = Some(FocusedRow::Node(new_id.clone()));
                self.refresh_tree(ctx);
                ctx.emit(SshManagerPanelEvent::OpenServerEditor { node_id: new_id });
            }
            Err(e) => {
                log::error!("ssh_manager: clone server failed: {e:?}");
                ctx.emit(SshManagerPanelEvent::PersistenceError(
                    credential_operation_message(&e),
                ));
            }
        }
    }

    fn prepare_delete_impact(&self, id: &str) -> anyhow::Result<Option<PendingDelete>> {
        warp_ssh_manager::with_conn(|conn| {
            let Some(expectation) = prepare_delete_node(conn, &KeychainSecretStore, id)? else {
                return Ok(None);
            };
            let nodes = SshRepository::list_nodes(conn)?;
            let credentials = SshRepository::list_onekey_credentials(conn)?
                .into_iter()
                .map(|credential| {
                    let label = credential.display_label();
                    (credential.id, label)
                })
                .collect::<HashMap<_, _>>();
            let mut credential_impacts_by_host = HashMap::new();
            for host in &expectation.hosts {
                let impacts = delete_credential_impacts(host, &credentials);
                if !impacts.is_empty() {
                    credential_impacts_by_host.insert(host.node_id.clone(), impacts);
                }
            }
            Ok(
                build_delete_impact(&nodes, id, &credential_impacts_by_host).map(|impact| {
                    PendingDelete {
                        impact,
                        expectation,
                    }
                }),
            )
        })
    }

    fn show_delete_confirmation(&mut self, id: &str, ctx: &mut ViewContext<Self>) {
        match self.prepare_delete_impact(id) {
            Ok(Some(pending)) => {
                self.delete_confirm_scroll_state.scroll_to(Pixels::zero());
                self.pending_delete = Some(pending);
                // Escape and Enter answer the confirmation only while the
                // panel holds the keyboard focus.
                ctx.focus_self();
                ctx.notify();
            }
            Ok(None) => {}
            Err(error) => {
                log::error!("ssh_manager: failed to prepare delete confirmation: {error:?}");
                ctx.emit(SshManagerPanelEvent::PersistenceError(crate::t!(
                    "common-error"
                )));
            }
        }
    }

    /// Context-menu "Delete": resolve the complete impact, then open the shared
    /// confirmation modal instead of deleting immediately.
    fn on_request_delete(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        self.show_delete_confirmation(&id, ctx);
    }

    fn on_cancel_delete(&mut self, ctx: &mut ViewContext<Self>) {
        if self.pending_delete.take().is_some() {
            ctx.notify();
        }
    }

    /// Perform the irreversible deletion the user just confirmed: the DB node
    /// (and, for a folder, its whole subtree via the repository) plus the node's
    /// three keychain secrets.
    fn on_confirm_delete(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(pending) = self.pending_delete.take() else {
            return;
        };
        let id = pending.expectation.node_id.clone();
        ctx.notify();
        let result = warp_ssh_manager::with_conn(|c| {
            Ok(delete_node_and_secrets(
                c,
                &KeychainSecretStore,
                &pending.expectation,
            )?)
        });
        if let Err(e) = result {
            if matches!(
                e.downcast_ref::<CredentialOperationError>(),
                Some(CredentialOperationError::ImpactChanged { .. })
            ) {
                self.show_delete_confirmation(&id, ctx);
                return;
            }
            log::error!("ssh_manager: delete failed: {e:?}");
            ctx.emit(SshManagerPanelEvent::PersistenceError(
                credential_operation_message(&e),
            ));
            return;
        }
        if self.selected_id.as_deref() == Some(id.as_str()) {
            self.selected_id = None;
        }
        self.refresh_tree(ctx);
        SshTreeChangedNotifier::handle(ctx).update(ctx, |_, ctx| {
            ctx.emit(SshTreeChangedEvent::TreeChanged);
        });
    }

    fn on_connect(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        self.dispatch_connect_for(&id, ctx);
    }

    /// Right-click "SFTP browse": emit the OpenSftpPane event.
    fn on_open_sftp(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        let kind = self.nodes.iter().find(|n| n.id == id).map(|n| n.kind);
        if !matches!(kind, Some(NodeKind::Server)) {
            return;
        }
        let server = warp_ssh_manager::with_conn(|c| Ok(SshRepository::get_server(c, &id)?))
            .ok()
            .flatten();
        if let Some(server) = server {
            ctx.emit(SshManagerPanelEvent::OpenSftpPane {
                node_id: id,
                server,
            });
        }
    }

    fn dispatch_connect_for(&mut self, id: &str, ctx: &mut ViewContext<Self>) {
        let kind = self.nodes.iter().find(|n| n.id == id).map(|n| n.kind);
        if !matches!(kind, Some(NodeKind::Server)) {
            return;
        }
        // Instant acknowledgment + double-trigger guard: the daemon preflight
        // takes a few seconds before any tab appears; without row feedback the
        // click feels dead and users click again.
        if self.connecting.contains(id) {
            return;
        }
        let server = warp_ssh_manager::with_conn(|c| Ok(SshRepository::get_server(c, id)?))
            .ok()
            .flatten();
        if let Some(server) = server {
            if let Err(error) =
                validate_ssh_endpoint(EndpointUse::Connect, &server.host, &server.port.to_string())
            {
                ctx.emit(SshManagerPanelEvent::PersistenceError(
                    endpoint_validation_message(error),
                ));
                return;
            }
            self.connecting.insert(id.to_string());
            ctx.notify();
            ctx.emit(SshManagerPanelEvent::OpenSshTerminal {
                node_id: id.to_string(),
                server,
            });
        }
    }

    /// Toggle the inline running-sessions list for a server node; the first
    /// expand kicks off a connect-to-list fetch.
    fn on_toggle_sessions(&mut self, id: String, ctx: &mut ViewContext<Self>) {
        self.focused_row = Some(FocusedRow::Node(id.clone()));
        ctx.focus_self();
        self.session_disclosure_seen.insert(id.clone());
        if self.sessions_expanded.remove(&id) {
            ctx.notify();
            return;
        }
        self.sessions_expanded.insert(id.clone());
        self.fetch_sessions(id, ctx);
        ctx.notify();
    }

    /// Drops everything listed for one host after its endpoint changed. An
    /// in-flight fetch for it is discarded when it completes.
    fn invalidate_session_inventory(&mut self, node_id: &str) {
        if self.sessions_loading.contains_key(node_id) {
            self.stale_session_fetches.insert(node_id.to_string());
        }
        self.host_session_inventories.remove(node_id);
        self.sessions_error.remove(node_id);
        let prefix = format!("{node_id}:");
        self.session_row_states
            .retain(|key, _| !key.starts_with(&prefix));
        self.session_open_actions
            .retain(|key, _| !key.starts_with(&prefix));
        self.session_end_actions
            .retain(|key, _| !key.starts_with(&prefix));
        self.local_session_panes
            .retain(|key, _| !key.starts_with(&prefix));
        self.normalize_session_focus(node_id);
    }

    /// Whether the host already shows a listing, an error, or has one in flight.
    fn has_session_listing(&self, node_id: &str) -> bool {
        self.host_session_inventories.contains_key(node_id)
            || self.sessions_error.contains_key(node_id)
            || self.sessions_loading.contains_key(node_id)
    }

    fn begin_session_fetch(&mut self, id: &str) -> Option<u64> {
        if self.sessions_loading.contains_key(id) {
            self.sessions_refresh_pending.insert(id.to_string());
            return None;
        }
        self.stale_session_fetches.remove(id);
        self.session_fetch_seq += 1;
        let token = self.session_fetch_seq;
        self.sessions_loading.insert(id.to_string(), token);
        Some(token)
    }

    /// Returns whether an event queued a newer inventory while this fetch ran.
    fn complete_session_fetch(
        &mut self,
        id: &str,
        generation: u64,
        result: Result<crate::remote_server::session_inventory::HostSessionInventory, String>,
        ctx: &mut ViewContext<Self>,
    ) -> bool {
        if self.sessions_loading.get(id) != Some(&generation) {
            return false;
        }
        self.sessions_loading.remove(id);
        let refresh_pending = self.sessions_refresh_pending.remove(id);
        if !self.stale_session_fetches.remove(id) {
            match result {
                Ok(inventory) => {
                    self.sessions_error.remove(id);
                    sync_session_row_states(
                        &mut self.session_row_states,
                        id,
                        &inventory.sessions,
                        &inventory.multiplexers.sessions,
                    );
                    self.host_session_inventories
                        .insert(id.to_string(), inventory);
                    self.sync_local_session_panes(ctx);
                    self.sync_session_open_actions(id, ctx);
                }
                Err(error) => {
                    self.sessions_error.insert(id.to_string(), error);
                }
            }
        }
        self.normalize_session_focus(id);
        ctx.notify();
        refresh_pending
    }

    /// Supply deterministic layout data through the normal inventory completion
    /// path. This never connects to a host and is not live-runtime evidence.
    #[cfg(feature = "integration_tests")]
    pub(crate) fn apply_layout_inventory(
        &mut self,
        node_id: &str,
        inventory: crate::remote_server::session_inventory::HostSessionInventory,
        ctx: &mut ViewContext<Self>,
    ) -> Vec<String> {
        assert!(self.nodes.iter().any(|node| node.id == node_id));
        let keys = inventory
            .sessions
            .iter()
            .map(|session| session_row_key(node_id, &session.session, session.route.as_ref()))
            .chain(
                inventory
                    .multiplexers
                    .sessions
                    .iter()
                    .map(|session| multiplexer_row_key(node_id, session)),
            )
            .collect();
        self.sessions_expanded.insert(node_id.to_string());
        let generation = self
            .begin_session_fetch(node_id)
            .expect("fixture has no in-flight fetch");
        assert!(!self.complete_session_fetch(node_id, generation, Ok(inventory), ctx));
        keys
    }

    /// Fetches a server's running daemon sessions via connect-to-list and stores
    /// them in `host_session_inventories` (or records `sessions_error`).
    #[allow(unused_variables)]
    fn fetch_sessions(&mut self, id: String, ctx: &mut ViewContext<Self>) {
        let server = warp_ssh_manager::with_conn(|c| resolve_server_for_node(c, &id))
            .ok()
            .flatten();
        let Some(server) = server else {
            return;
        };
        #[cfg(unix)]
        {
            use crate::auth::AuthStateProvider;
            use crate::remote_server::auth_context::server_api_auth_context;
            use crate::remote_server::headless_connect;

            if !server.session_resilience.is_enabled() {
                self.sessions_error.insert(
                    id.clone(),
                    crate::t!("workspace-left-panel-ssh-manager-sessions-not-persistent"),
                );
                self.normalize_session_focus(&id);
                return;
            }
            // The daemon listing runs headless (BatchMode), which only works
            // with effective key auth. `resolve_server_for_node` also ensures
            // that OneKey hosts target the same user@host ControlMaster as the
            // normal connection path.
            if server.auth_type != AuthType::Key {
                self.sessions_error.insert(
                    id.clone(),
                    crate::t!("workspace-left-panel-ssh-manager-sessions-needs-key"),
                );
                self.normalize_session_focus(&id);
                return;
            }
            let Some(generation) = self.begin_session_fetch(&id) else {
                return;
            };
            let auth_context = std::sync::Arc::new(server_api_auth_context(
                AuthStateProvider::as_ref(ctx).get().clone(),
            ));
            let socket_path = headless_connect::control_socket_path(&server);
            let executor = ctx.background_executor().clone();
            ctx.spawn(
                headless_connect::list_daemon_sessions(server, socket_path, auth_context, executor),
                move |me, result, ctx| {
                    if me.complete_session_fetch(&id, generation, result, ctx) {
                        me.fetch_sessions(id, ctx);
                    }
                },
            );
        }
        #[cfg(not(unix))]
        {
            self.sessions_error.insert(
                id,
                crate::t!("workspace-left-panel-ssh-manager-sessions-unix-only"),
            );
        }
    }

    /// Adopt a listed daemon session in a new tab (attach + replay).
    fn on_adopt_session(
        &mut self,
        node_id: String,
        pty_session_id: String,
        pty_generation: u64,
        daemon_route: Option<remote_server::transport::DaemonRuntimeRoute>,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(session) = self
            .host_session_inventories
            .get(&node_id)
            .and_then(|inventory| {
                inventory.sessions.iter().find(|session| {
                    session.session.session_id == pty_session_id
                        && session.session.generation == pty_generation
                        && session.route == daemon_route
                })
            })
        else {
            self.reload_stale_session_list(node_id, ctx);
            return;
        };
        let expected_host_id = session.host_id.clone();
        let expected_daemon_runtime = session.daemon_runtime.clone();
        // Resolve OneKey → effective auth so the adopt connects with the same
        // username/key_path the listing + connect paths use — otherwise an
        // OneKey-key host would target a different ControlMaster / fail auth.
        match warp_ssh_manager::with_conn(|c| resolve_server_for_node(c, &node_id)) {
            Ok(Some(server)) => ctx.emit(SshManagerPanelEvent::AdoptDaemonSession {
                server,
                pty_session_id,
                pty_generation,
                daemon_route,
                expected_host_id,
                expected_daemon_runtime,
            }),
            Ok(None) => {
                self.sessions_error.insert(
                    node_id.clone(),
                    crate::t!("workspace-left-panel-ssh-manager-session-host-missing"),
                );
                ctx.notify();
            }
            Err(error) => {
                self.sessions_error.insert(
                    node_id.clone(),
                    crate::t!(
                        "workspace-left-panel-ssh-manager-session-open-error",
                        detail = error.to_string()
                    ),
                );
                ctx.notify();
            }
        }
        self.normalize_session_focus(&node_id);
    }

    /// Opens the confirmation for ending a listed session that is not open
    /// here. The row's exact daemon identity travels with the request.
    fn on_request_end_session(&mut self, key: &str, ctx: &mut ViewContext<Self>) {
        if self.local_session_panes.contains_key(key) {
            return;
        }
        let pending = self
            .host_session_inventories
            .iter()
            .find_map(|(node_id, inventory)| {
                let routed = inventory.sessions.iter().find(|routed| {
                    session_row_key(node_id, &routed.session, routed.route.as_ref()) == key
                })?;
                if !session_can_be_ended(routed) {
                    return None;
                }
                let host_name = self
                    .nodes
                    .iter()
                    .find(|node| &node.id == node_id)
                    .map(|node| node.name.clone())
                    .unwrap_or_default();
                Some(PendingEndSession {
                    node_id: node_id.clone(),
                    title: daemon_session_identity(&host_name, &routed.session).short,
                    host_name,
                    pty_session_id: routed.session.session_id.clone(),
                    pty_generation: routed.session.generation,
                    route: routed.route.clone(),
                    host_id: routed.host_id.clone().unwrap_or_default(),
                    agent_running: session_runs_agent(&routed.session),
                })
            });
        if let Some(pending) = pending {
            self.pending_end = Some(pending);
            ctx.focus_self();
            ctx.notify();
        }
    }

    /// Ends the confirmed session through a transient daemon connection, then
    /// refreshes the host's list; a failure replaces the list with its reason.
    fn on_confirm_end_session(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(pending) = self.pending_end.take() else {
            return;
        };
        ctx.notify();
        #[cfg(unix)]
        {
            use crate::auth::AuthStateProvider;
            use crate::remote_server::auth_context::server_api_auth_context;
            use crate::remote_server::headless_connect;

            let node_id = pending.node_id;
            let server = match warp_ssh_manager::with_conn(|c| resolve_server_for_node(c, &node_id))
            {
                Ok(Some(server)) => server,
                Ok(None) => {
                    self.sessions_error.insert(
                        node_id.clone(),
                        crate::t!("workspace-left-panel-ssh-manager-session-host-missing"),
                    );
                    self.normalize_session_focus(&node_id);
                    return;
                }
                Err(error) => {
                    self.sessions_error.insert(
                        node_id.clone(),
                        crate::t!(
                            "workspace-left-panel-ssh-manager-session-end-failed",
                            detail = error.to_string()
                        ),
                    );
                    self.normalize_session_focus(&node_id);
                    return;
                }
            };
            let auth_context = Arc::new(server_api_auth_context(
                AuthStateProvider::as_ref(ctx).get().clone(),
            ));
            let socket_path = headless_connect::control_socket_path(&server);
            let executor = ctx.background_executor().clone();
            ctx.spawn(
                headless_connect::terminate_daemon_session(
                    server,
                    socket_path,
                    auth_context,
                    executor,
                    pending.route,
                    pending.host_id,
                    pending.pty_session_id,
                    pending.pty_generation,
                ),
                move |me, result, ctx| {
                    match result {
                        Ok(()) => me.fetch_sessions(node_id, ctx),
                        Err(error) => {
                            me.sessions_error.insert(
                                node_id.clone(),
                                crate::t!(
                                    "workspace-left-panel-ssh-manager-session-end-failed",
                                    detail = error
                                ),
                            );
                            me.normalize_session_focus(&node_id);
                        }
                    }
                    ctx.notify();
                },
            );
        }
    }

    /// A session row was picked from a list that no longer matches the host's
    /// inventory, e.g. after a daemon restart changed a PTY generation. Say so
    /// and reload the list, so the session can be picked again if it still
    /// exists.
    fn reload_stale_session_list(&mut self, node_id: String, ctx: &mut ViewContext<Self>) {
        let window_id = ctx.window_id();
        ToastStack::handle(ctx).update(ctx, |stack, ctx| {
            stack.add_ephemeral_toast(
                DismissibleToast::default(crate::t!(
                    "workspace-left-panel-ssh-manager-session-stale"
                )),
                window_id,
                ctx,
            );
        });
        self.fetch_sessions(node_id, ctx);
    }

    fn sync_session_open_actions(&mut self, node_id: &str, ctx: &mut ViewContext<Self>) {
        let prefix = format!("{node_id}:");
        let keys: std::collections::HashSet<String> = self
            .session_navigation_rows(node_id)
            .into_iter()
            .filter_map(|(row, _)| match row {
                FocusedRow::Session(key) => Some(key),
                FocusedRow::Node(_) => None,
            })
            .collect();
        self.session_open_actions
            .retain(|key, _| !key.starts_with(&prefix) || keys.contains(key));
        for key in keys {
            let open_here = self.local_session_panes.contains_key(&key);
            if self
                .session_open_actions
                .get(&key)
                .is_some_and(|(action_open_here, _)| *action_open_here == open_here)
            {
                continue;
            }
            // Opening a session that is already open here shows its tab; any
            // other session opens in a new tab.
            let action = CompactRowAction::new(
                crate::ui_components::icons::Icon::Terminal,
                if open_here {
                    crate::t!("workspace-left-panel-ssh-manager-session-show-tab")
                } else {
                    crate::t!("workspace-left-panel-ssh-manager-multiplexer-open")
                },
                SshManagerPanelAction::OpenSessionRow(key.clone()),
                ctx,
            );
            self.session_open_actions.insert(key, (open_here, action));
        }
        // A session open here ends with its pane; every other listed session
        // can be ended from the list.
        let endable: std::collections::HashSet<String> =
            if self.sessions_error.contains_key(node_id) {
                std::collections::HashSet::new()
            } else {
                self.host_session_inventories
                    .get(node_id)
                    .map(|inventory| {
                        inventory
                            .sessions
                            .iter()
                            .filter(|routed| session_can_be_ended(routed))
                            .map(|routed| {
                                session_row_key(node_id, &routed.session, routed.route.as_ref())
                            })
                            .filter(|key| !self.local_session_panes.contains_key(key))
                            .collect()
                    })
                    .unwrap_or_default()
            };
        self.session_end_actions
            .retain(|key, _| !key.starts_with(&prefix) || endable.contains(key));
        for key in endable {
            if self.session_end_actions.contains_key(&key) {
                continue;
            }
            let action = CompactRowAction::new(
                crate::ui_components::icons::Icon::Stop,
                crate::t!("workspace-left-panel-ssh-manager-session-end"),
                SshManagerPanelAction::EndSessionRow(key.clone()),
                ctx,
            );
            self.session_end_actions.insert(key, action);
        }
    }

    /// Recomputes which listed native sessions are open in this window and
    /// with which pane title. The claim registry is the source: it maps each
    /// daemon PTY to the terminal holding it. Title changes of those panes
    /// re-run this projection; moving a tab to another window or closing it
    /// into Undo Close is picked up by the next lifecycle event or refresh.
    fn sync_local_session_panes(&mut self, ctx: &mut ViewContext<Self>) {
        let window_id = ctx.window_id();
        let mut local = HashMap::new();
        let mut configurations = Vec::new();
        for (node_id, inventory) in &self.host_session_inventories {
            for routed in &inventory.sessions {
                let Some(configuration) = daemon_pty_identity(routed).and_then(|identity| {
                    local_session_pane_configuration(&identity, window_id, ctx)
                }) else {
                    continue;
                };
                let pane = configuration.as_ref(ctx);
                let title = pane.title().to_string();
                let tooltip = pane.title_tooltip().unwrap_or(title.as_str()).to_string();
                local.insert(
                    session_row_key(node_id, &routed.session, routed.route.as_ref()),
                    LocalSessionPane { title, tooltip },
                );
                configurations.push(configuration);
            }
        }
        self.observed_pane_configurations
            .retain(|_, configuration| configuration.upgrade(ctx).is_some());
        for configuration in configurations {
            if self
                .observed_pane_configurations
                .contains_key(&configuration.id())
            {
                continue;
            }
            self.observed_pane_configurations
                .insert(configuration.id(), configuration.downgrade());
            ctx.subscribe_to_model(&configuration, |me, _, event, ctx| {
                // A tooltip-only change emits just `HeaderContentChanged`.
                if matches!(
                    event,
                    PaneConfigurationEvent::TitleUpdated
                        | PaneConfigurationEvent::HeaderContentChanged
                ) {
                    me.sync_local_session_panes(ctx);
                    ctx.notify();
                }
            });
        }
        if local == self.local_session_panes {
            return;
        }
        self.local_session_panes = local;
        let node_ids: Vec<String> = self.host_session_inventories.keys().cloned().collect();
        for node_id in node_ids {
            self.sync_session_open_actions(&node_id, ctx);
        }
    }

    fn session_row_action(&self, key: &str) -> Option<SshManagerPanelAction> {
        self.navigation_rows()
            .into_iter()
            .find_map(|(row, action)| {
                (row == FocusedRow::Session(key.to_string())).then_some(action)
            })
    }

    fn normalize_session_focus(&mut self, node_id: &str) {
        let Some(FocusedRow::Session(key)) = self.focused_row.as_ref() else {
            return;
        };
        if key.starts_with(&format!("{node_id}:")) && self.session_row_action(key).is_none() {
            self.focused_row = Some(FocusedRow::Node(node_id.to_string()));
        }
    }

    fn session_navigation_rows(&self, node_id: &str) -> Vec<(FocusedRow, SshManagerPanelAction)> {
        if self.sessions_error.contains_key(node_id) {
            return Vec::new();
        }
        let Some(inventory) = self.host_session_inventories.get(node_id) else {
            return Vec::new();
        };
        let mut rows: Vec<_> =
            ordered_daemon_sessions(node_id, &inventory.sessions, &self.local_session_panes)
                .into_iter()
                .map(|(key, routed)| {
                    (
                        FocusedRow::Session(key),
                        SshManagerPanelAction::AdoptSession {
                            node_id: node_id.to_string(),
                            pty_session_id: routed.session.session_id.clone(),
                            pty_generation: routed.session.generation,
                            daemon_route: routed.route.clone(),
                        },
                    )
                })
                .collect();
        rows.extend(inventory.multiplexers.sessions.iter().map(|session| {
            (
                FocusedRow::Session(multiplexer_row_key(node_id, session)),
                SshManagerPanelAction::OpenMultiplexerSession {
                    node_id: node_id.to_string(),
                    session: session.clone(),
                },
            )
        }));
        rows
    }

    fn navigation_rows(&self) -> Vec<(FocusedRow, SshManagerPanelAction)> {
        let mut rows = Vec::new();
        for node in self.nodes.iter().filter(|node| self.is_visible(node)) {
            let action = match node.kind {
                NodeKind::Folder => SshManagerPanelAction::Click(node.id.clone()),
                NodeKind::Server => SshManagerPanelAction::DoubleClick(node.id.clone()),
            };
            rows.push((FocusedRow::Node(node.id.clone()), action));
            if self.sessions_expanded.contains(&node.id) {
                rows.extend(self.session_navigation_rows(&node.id));
            }
        }
        rows
    }

    fn move_focus(&mut self, forward: bool, ctx: &mut ViewContext<Self>) {
        let rows = self.navigation_rows();
        if rows.is_empty() {
            return;
        }
        let current = rows
            .iter()
            .position(|(row, _)| Some(row) == self.focused_row.as_ref());
        let index = match current {
            Some(index) if forward => (index + 1).min(rows.len() - 1),
            Some(index) => index.saturating_sub(1),
            None => 0,
        };
        self.focused_row = Some(rows[index].0.clone());
        if let FocusedRow::Node(id) = &rows[index].0 {
            self.selected_id = Some(id.clone());
        }
        self.content_scroll_state.scroll_to_position(ScrollTarget {
            position_id: rows[index].0.position_id(),
            mode: ScrollToPositionMode::FullyIntoView,
        });
        ctx.focus_self();
        ctx.notify();
    }

    fn focused_node_id(&self) -> Option<String> {
        match self.focused_row.as_ref()? {
            FocusedRow::Node(id) => Some(id.clone()),
            FocusedRow::Session(key) => self
                .nodes
                .iter()
                .find(|node| key.starts_with(&format!("{}:", node.id)))
                .map(|node| node.id.clone()),
        }
    }

    fn set_focused_expanded(&mut self, expanded: bool, ctx: &mut ViewContext<Self>) {
        let Some(id) = self.focused_node_id() else {
            return;
        };
        let Some(node) = self.nodes.iter().find(|node| node.id == id) else {
            return;
        };
        match node.kind {
            NodeKind::Folder if node.is_collapsed == expanded => {
                self.on_toggle_node_collapsed(&id, ctx)
            }
            NodeKind::Server
                if self.resilient_hosts.contains(&id)
                    && self.sessions_expanded.contains(&id) != expanded =>
            {
                self.on_toggle_sessions(id.clone(), ctx)
            }
            NodeKind::Folder | NodeKind::Server => {}
        }
        if !expanded {
            self.focused_row = Some(FocusedRow::Node(id));
        }
        ctx.notify();
    }

    fn on_open_multiplexer_session(
        &mut self,
        node_id: String,
        session: MultiplexerSessionInfo,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(mode) = multiplexer_attach_mode(session.kind, session.attached_clients) else {
            ctx.emit(SshManagerPanelEvent::PersistenceError(crate::t!(
                "workspace-left-panel-ssh-manager-multiplexer-invalid"
            )));
            return;
        };
        let server = warp_ssh_manager::with_conn(|conn| resolve_server_for_node(conn, &node_id))
            .ok()
            .flatten();
        let Some(server) = server else {
            ctx.emit(SshManagerPanelEvent::PersistenceError(crate::t!(
                "workspace-left-panel-ssh-manager-multiplexer-host-missing"
            )));
            return;
        };
        if let Err(error) =
            validate_ssh_endpoint(EndpointUse::Connect, &server.host, &server.port.to_string())
        {
            ctx.emit(SshManagerPanelEvent::PersistenceError(
                endpoint_validation_message(error),
            ));
            return;
        }
        ctx.emit(SshManagerPanelEvent::OpenMultiplexerSession {
            node_id,
            server,
            mode,
            target: session.target,
            session_name: session.name,
            window_count: session.windows,
        });
    }

    fn on_edit(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        let kind = self.nodes.iter().find(|n| n.id == id).map(|n| n.kind);
        if !matches!(kind, Some(NodeKind::Server)) {
            // "Edit" on a folder = rename
            self.enter_rename(id, false, ctx);
            return;
        }
        ctx.emit(SshManagerPanelEvent::OpenServerEditor { node_id: id });
    }

    /// Double-click a server = connect (open a new tab). Double-clicking a folder = two toggles cancel out, a no-op.
    fn on_double_click(&mut self, id: String, ctx: &mut ViewContext<Self>) {
        let kind = self.nodes.iter().find(|n| n.id == id).map(|n| n.kind);
        if matches!(kind, Some(NodeKind::Server)) {
            self.dispatch_connect_for(&id, ctx);
        }
    }

    /// Toggle a single folder's collapsed state; server nodes are ignored.
    fn on_toggle_node_collapsed(&mut self, node_id: &str, ctx: &mut ViewContext<Self>) {
        let kind = self.nodes.iter().find(|n| n.id == node_id).map(|n| n.kind);
        if !matches!(kind, Some(NodeKind::Folder)) {
            return;
        }
        let new_collapsed = !self
            .nodes
            .iter()
            .find(|n| n.id == node_id)
            .map(|n| n.is_collapsed)
            .unwrap_or(false);
        let id = node_id.to_string();
        let result = warp_ssh_manager::with_conn(move |c| {
            Ok(SshRepository::set_collapsed(c, &id, new_collapsed)?)
        });
        if let Err(e) = result {
            log::error!("ssh_manager: toggle collapse failed: {e:?}");
            ctx.emit(SshManagerPanelEvent::PersistenceError(e.to_string()));
            return;
        }
        self.refresh_tree(ctx);
        SshTreeChangedNotifier::handle(ctx).update(ctx, |_, ctx| {
            ctx.emit(SshTreeChangedEvent::TreeChanged);
        });
    }

    /// Top button: if any folder is currently expanded → collapse all; if all are already collapsed → expand all.
    fn on_toggle_all_folders(&mut self, ctx: &mut ViewContext<Self>) {
        let any_expanded = self
            .nodes
            .iter()
            .any(|n| matches!(n.kind, NodeKind::Folder) && !n.is_collapsed);
        let new_collapsed = any_expanded; // at least one expanded → collapse all; otherwise expand all
        let result = warp_ssh_manager::with_conn(|c| {
            Ok(SshRepository::set_all_folders_collapsed(c, new_collapsed)?)
        });
        if let Err(e) = result {
            log::error!("ssh_manager: toggle all failed: {e:?}");
            ctx.emit(SshManagerPanelEvent::PersistenceError(e.to_string()));
            return;
        }
        self.refresh_tree(ctx);
        SshTreeChangedNotifier::handle(ctx).update(ctx, |_, ctx| {
            ctx.emit(SshTreeChangedEvent::TreeChanged);
        });
    }

    /// Whether the node is visually visible — hidden if any ancestor folder is collapsed.
    /// Root-level nodes are always visible.
    fn is_visible(&self, node: &SshNode) -> bool {
        let mut cursor = node.parent_id.as_deref();
        while let Some(pid) = cursor {
            let parent = match self.nodes.iter().find(|n| n.id == pid) {
                Some(p) => p,
                None => return true, // data inconsistency; show it to be safe
            };
            if matches!(parent.kind, NodeKind::Folder) && parent.is_collapsed {
                return false;
            }
            cursor = parent.parent_id.as_deref();
        }
        true
    }

    fn on_click(&mut self, id: String, ctx: &mut ViewContext<Self>) {
        // Clicking another row = exit the current rename (commit)
        if self
            .rename_state
            .as_ref()
            .map(|rs| rs.node_id != id)
            .unwrap_or(false)
        {
            self.commit_rename(ctx);
        }

        // commit_rename clears selected_id for a newly created folder (is_newly_created), but the semantics of a
        // single click are to select the clicked item, so immediately overwriting with the new id here is expected
        // — the clear only applies to exit paths with no new selection (Enter/ESC/blur to empty space); a click
        // itself already provides a new selection context.
        self.selected_id = Some(id.clone());
        self.focused_row = Some(FocusedRow::Node(id.clone()));
        ctx.focus_self();
        // Navigating the tree dismisses the guided add block — it's only relevant
        // while the user is actively adding a host from the toolbar.
        self.close_add_popover(ctx);
        let kind = self.nodes.iter().find(|n| n.id == id).map(|n| n.kind);
        match kind {
            Some(NodeKind::Server) => {
                // Click a server = select only. **Connecting is on double-click** (`on_double_click`).
            }
            Some(NodeKind::Folder) => {
                // Click a folder = toggle collapse/expand (selection already done above)
                self.on_toggle_node_collapsed(&id, ctx);
                return; // on_toggle already calls ctx.notify internally
            }
            None => {}
        }
        ctx.notify();
    }

    fn on_toggle_connection(&mut self, node_id: &str, ctx: &mut ViewContext<Self>) {
        if self.connecting.contains(node_id) {
            return;
        }
        let Some(host_ids) = self.connected_host_ids.get(node_id).cloned() else {
            self.dispatch_connect_for(node_id, ctx);
            return;
        };

        RemoteServerManager::handle(ctx).update(ctx, |manager, ctx| {
            for host_id in host_ids {
                let host_id = HostId::new(host_id);
                let session_ids = manager
                    .sessions_for_host(&host_id)
                    .map(|sessions| sessions.iter().copied().collect::<Vec<_>>())
                    .unwrap_or_default();
                for session_id in session_ids {
                    manager.deregister_session(session_id, false, ctx);
                }
            }
        });
    }

    fn on_open_context_menu(
        &mut self,
        target: Option<String>,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        // Close rename before opening the menu (otherwise the rename buffer is lost).
        if self.rename_state.is_some() {
            self.commit_rename(ctx);
        }
        if let Some(t) = target.as_ref() {
            self.selected_id = Some(t.clone());
            self.focused_row = Some(FocusedRow::Node(t.clone()));
        } else {
            // Right-clicking empty space means operating at the root level; clear the old selection state.
            self.selected_id = None;
            self.focused_row = None;
        }
        self.context_menu_target = target;
        self.context_menu_position = Some(position);
        self.context_menu_highlight = None;
        ctx.notify();
    }

    fn on_dismiss_context_menu(&mut self, ctx: &mut ViewContext<Self>) {
        self.context_menu_position = None;
        self.context_menu_target = None;
        self.context_menu_highlight = None;
        ctx.notify();
    }

    fn focused_node_row(&self) -> Option<String> {
        match self.focused_row.as_ref()? {
            FocusedRow::Node(id) => Some(id.clone()),
            FocusedRow::Session(_) => None,
        }
    }

    fn on_edit_focused(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(id) = self.focused_node_row() else {
            return;
        };
        self.selected_id = Some(id);
        self.on_edit(ctx);
    }

    fn on_delete_focused(&mut self, ctx: &mut ViewContext<Self>) {
        match self.focused_row.clone() {
            Some(FocusedRow::Node(id)) => {
                self.selected_id = Some(id);
                self.on_request_delete(ctx);
            }
            Some(FocusedRow::Session(key)) => self.on_request_end_session(&key, ctx),
            None => {}
        }
    }

    /// Opens the menu below the focused row, with its first entry
    /// highlighted. Without a focused host or folder the root menu opens.
    fn on_open_focused_context_menu(&mut self, ctx: &mut ViewContext<Self>) {
        let target = match self.focused_row.as_ref() {
            Some(FocusedRow::Session(_)) => return,
            Some(FocusedRow::Node(id)) => Some(id.clone()),
            None => None,
        };
        let panel_origin = ctx
            .element_position_by_id(SSH_PANEL_POSITION_ID)
            .map(|bounds| bounds.origin())
            .unwrap_or_default();
        let position = self
            .focused_row
            .as_ref()
            .and_then(|row| ctx.element_position_by_id(row.position_id()))
            .map(|row| vec2f(row.min_x() + ITEM_PADDING_HORIZONTAL, row.max_y()) - panel_origin)
            .unwrap_or_default();
        self.on_open_context_menu(target, position, ctx);
        if !self.context_menu_items().is_empty() {
            self.context_menu_highlight = Some(0);
        }
    }

    fn move_context_menu_highlight(&mut self, forward: bool, ctx: &mut ViewContext<Self>) {
        let len = self.context_menu_items().len();
        if len == 0 {
            return;
        }
        self.context_menu_highlight = Some(match self.context_menu_highlight {
            Some(index) if forward => (index + 1).min(len - 1),
            Some(index) => index.saturating_sub(1),
            None => 0,
        });
        ctx.notify();
    }

    fn on_activate_context_menu_highlight(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(action) = self
            .context_menu_highlight
            .and_then(|index| self.context_menu_items().into_iter().nth(index))
            .map(|(_, action)| action)
        else {
            return;
        };
        self.handle_action(&action, ctx);
        self.on_dismiss_context_menu(ctx);
    }

    fn enter_rename(
        &mut self,
        node_id: String,
        is_newly_created: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let current_name = self
            .nodes
            .iter()
            .find(|n| n.id == node_id)
            .map(|n| n.name.clone())
            .unwrap_or_default();

        let editor = ctx.add_typed_action_view(move |ctx| {
            let appearance = warp_core::ui::appearance::Appearance::as_ref(ctx);
            let theme = appearance.theme();
            let options = SingleLineEditorOptions {
                is_password: false,
                text: TextOptions {
                    font_size_override: Some(appearance.ui_font_subheading()),
                    font_family_override: Some(appearance.ui_font_family()),
                    text_colors_override: Some(TextColors {
                        default_color: theme.active_ui_text_color(),
                        disabled_color: theme.disabled_ui_text_color(),
                        hint_color: theme.disabled_ui_text_color(),
                    }),
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut editor = EditorView::single_line(options, ctx);
            editor.set_buffer_text(&current_name, ctx);
            editor
        });

        // Listen for Enter / Blurred → commit; Escape → cancel.
        ctx.subscribe_to_view(&editor, |me, _, event, ctx| match event {
            EditorEvent::Enter => me.commit_rename(ctx),
            EditorEvent::Blurred => me.commit_rename(ctx),
            EditorEvent::Escape => me.cancel_rename(ctx),
            _ => {}
        });

        ctx.focus(&editor);
        self.rename_state = Some(RenameState {
            node_id,
            editor,
            is_newly_created,
        });
        ctx.notify();
    }

    fn commit_rename(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(rs) = self.rename_state.take() else {
            return;
        };
        let new_name = rs.editor.as_ref(ctx).buffer_text(ctx).trim().to_string();
        let id = rs.node_id.clone();
        let was_newly_created = rs.is_newly_created;
        if new_name.is_empty() {
            // The name cannot be empty: cancel. For a newly created folder, also clear the selection.
            if was_newly_created {
                self.selected_id = None;
            }
            ctx.notify();
            return;
        }
        let result =
            warp_ssh_manager::with_conn(|c| Ok(SshRepository::rename_node(c, &id, &new_name)?));
        if let Err(e) = result {
            log::error!("ssh_manager: rename failed: {e:?}");
            ctx.emit(SshManagerPanelEvent::PersistenceError(e.to_string()));
            return;
        }
        // After finishing the rename of a newly created folder, clear the selection so the next "New folder" is created at the root level.
        if was_newly_created {
            self.selected_id = None;
        }
        self.refresh_tree(ctx);
        SshTreeChangedNotifier::handle(ctx).update(ctx, |_, ctx| {
            ctx.emit(SshTreeChangedEvent::TreeChanged);
        });
    }

    fn cancel_rename(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(rs) = self.rename_state.take() {
            // After canceling the rename of a newly created folder, clear the selection so the next "New folder" is created at the root level.
            if rs.is_newly_created {
                self.selected_id = None;
            }
        }
        ctx.notify();
    }

    /// Check whether moving `dragged` under `new_parent` would create a cycle (also reject outright
    /// when `new_parent` is a descendant of `dragged` / is itself / is already the current parent, saving a write).
    fn move_is_legal(&self, dragged: &str, new_parent: Option<&str>) -> bool {
        // Move under itself: forbidden
        if Some(dragged) == new_parent {
            return false;
        }
        // No movement: reject (avoid an idempotent write)
        let current_parent = self
            .nodes
            .iter()
            .find(|n| n.id == dragged)
            .and_then(|n| n.parent_id.as_deref());
        if current_parent == new_parent {
            return false;
        }
        // Move a folder under one of its own descendants: forbidden (cycle)
        if let Some(target_parent) = new_parent {
            let mut cursor = Some(target_parent);
            while let Some(id) = cursor {
                if id == dragged {
                    return false;
                }
                cursor = self
                    .nodes
                    .iter()
                    .find(|n| n.id == id)
                    .and_then(|n| n.parent_id.as_deref());
            }
        }
        true
    }

    fn on_move_node(
        &mut self,
        node_id: String,
        new_parent_id: Option<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        if !self.move_is_legal(&node_id, new_parent_id.as_deref()) {
            // Bumped to warn: when a drag has no visible effect, this log is easier to find than debug.
            // Most `false` results come from "dropping onto the current parent / dropping onto itself".
            let current_parent = self
                .nodes
                .iter()
                .find(|n| n.id == node_id)
                .and_then(|n| n.parent_id.clone());
            log::warn!(
                "ssh_manager: move rejected. node={node_id} current_parent={current_parent:?} target_parent={new_parent_id:?}"
            );
            return;
        }
        // sort_order takes the target parent's current max +1 (placed at the end). A simpler approach:
        // use i32::MAX/2 to let the SQL layer put it last (normalize later). Here we run a SQL
        // query to get the real next_sort_order.
        let result = warp_ssh_manager::with_conn(|c| {
            use diesel::prelude::*;
            use persistence::schema::ssh_nodes;
            let max: Option<i32> = match new_parent_id.as_deref() {
                Some(p) => ssh_nodes::table
                    .filter(ssh_nodes::parent_id.eq(p))
                    .select(diesel::dsl::max(ssh_nodes::sort_order))
                    .first(c)?,
                None => ssh_nodes::table
                    .filter(ssh_nodes::parent_id.is_null())
                    .select(diesel::dsl::max(ssh_nodes::sort_order))
                    .first(c)?,
            };
            let next_sort = max.unwrap_or(-1) + 1;
            Ok(SshRepository::move_node(
                c,
                &node_id,
                new_parent_id.as_deref(),
                next_sort,
            )?)
        });
        if let Err(e) = result {
            log::error!("ssh_manager: move failed: {e:?}");
            ctx.emit(SshManagerPanelEvent::PersistenceError(e.to_string()));
            return;
        }
        self.refresh_tree(ctx);
        SshTreeChangedNotifier::handle(ctx).update(ctx, |_, ctx| {
            ctx.emit(SshTreeChangedEvent::TreeChanged);
        });
    }

    fn parent_for_new_node(&self) -> Option<String> {
        resolve_parent_for_new_node(self.selected_id.as_deref(), &self.nodes)
    }

    fn render_toolbar(&self) -> Box<dyn Element> {
        let button = |action: &CompactRowAction| {
            Container::new(
                ConstrainedBox::new(action.render())
                    .with_width(TOOLBAR_BUTTON_SIZE)
                    .with_height(TOOLBAR_BUTTON_SIZE)
                    .finish(),
            )
            .with_uniform_padding(2.0)
            .finish()
        };
        let left_group = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(4.0)
            .with_child(button(&self.add_folder_btn))
            .with_child(
                SavePosition::new(button(&self.add_server_btn), ADD_HOST_BUTTON_POSITION_ID)
                    .finish(),
            )
            .with_main_axis_size(MainAxisSize::Min)
            .finish();
        let any_expanded = self
            .nodes
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Folder) && !node.is_collapsed);
        let toggle = if any_expanded {
            &self.collapse_all_btn
        } else {
            &self.expand_all_btn
        };
        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(left_group)
            .with_child(button(toggle))
            .finish()
    }

    /// "Add a host" popover (toolbar "+"): a fixed-width overlay below the "+"
    /// that floats over the saved tree, so opening it never moves the list.
    /// It holds the manual and Tailscale paths, the `~/.ssh/config` suggestions
    /// as a checklist, and a footer that imports every ticked host at once.
    fn render_add_popover(
        &self,
        appearance: &warp_core::ui::appearance::Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let muted = theme.sub_text_color(theme.surface_2());
        let main = theme.main_text_color(theme.surface_2());
        let divider = theme.surface_3();

        let title = Text::new_inline(
            crate::t!("workspace-left-panel-ssh-manager-add-heading"),
            appearance.ui_font_family(),
            appearance.ui_font_subheading(),
        )
        .with_color(main.into())
        .finish();
        let close_icon = ConstrainedBox::new(Icon::X.to_warpui_icon(muted).finish())
            .with_width(ITEM_ICON_SIZE)
            .with_height(ITEM_ICON_SIZE)
            .finish();
        let close_btn = Hoverable::new(self.add_cancel_btn.clone(), move |mouse| {
            let mut c = Container::new(close_icon)
                .with_uniform_padding(3.0)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)));
            if mouse.is_hovered() {
                c = c.with_background(internal_colors::fg_overlay_2(theme));
            }
            c.finish()
        })
        .with_cursor(Cursor::PointingHand)
        .on_click(|ctx, _, _| {
            ctx.dispatch_typed_action(SshManagerPanelAction::CloseAddPopover);
        })
        .finish();
        let header = Container::new(
            Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_main_axis_size(MainAxisSize::Max)
                .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .with_child(title)
                .with_child(close_btn)
                .finish(),
        )
        .with_padding_top(8.0)
        .with_padding_bottom(8.0)
        .with_padding_left(12.0)
        .with_padding_right(8.0)
        .finish();

        let query = self.add_search_query(app);
        let search_icon = ConstrainedBox::new(Icon::Search.to_warpui_icon(muted).finish())
            .with_width(ITEM_ICON_SIZE)
            .with_height(ITEM_ICON_SIZE)
            .finish();
        let search_row = Container::new(
            Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_spacing(ITEM_ICON_TEXT_SPACING)
                .with_main_axis_size(MainAxisSize::Max)
                .with_child(search_icon)
                .with_child(
                    Shrinkable::new(
                        1.0,
                        self.add_search_editor
                            .as_ref()
                            .map(|editor| ChildView::new(editor).finish())
                            .unwrap_or_else(|| Empty::new().finish()),
                    )
                    .finish(),
                )
                .finish(),
        )
        .with_horizontal_padding(12.0)
        .with_vertical_padding(8.0)
        .with_border(Border::top(1.0).with_border_color(divider.into()))
        .finish();

        let mut body = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
        if let Some(endpoint) = parse_typed_endpoint(&query) {
            body.add_child(self.render_create_typed_row(&endpoint, appearance));
        }
        body.add_child(self.render_add_action_row(
            Icon::Plus,
            crate::t!("workspace-left-panel-ssh-manager-add-blank"),
            self.add_blank_btn.clone(),
            SshManagerPanelAction::AddServer,
            appearance,
        ));
        if self.tailscale_preview.is_none() {
            body.add_child(self.render_add_action_row(
                Icon::Globe,
                crate::t!("workspace-left-panel-ssh-manager-discover-tailscale"),
                self.add_tailscale_btn.clone(),
                SshManagerPanelAction::DiscoverTailscale,
                appearance,
            ));
        }
        body.add_child(self.render_candidates(&query, appearance, app));
        if let Some(preview) = &self.tailscale_preview {
            body.add_child(self.render_tailscale_preview(preview, &query, appearance));
        }
        let list = ConstrainedBox::new(
            ClippedScrollable::vertical(
                self.add_popover_scroll.clone(),
                Container::new(body.with_main_axis_size(MainAxisSize::Min).finish())
                    .with_uniform_padding(4.0)
                    .finish(),
                ScrollbarWidth::Custom(4.0),
                theme.nonactive_ui_detail().into(),
                theme.active_ui_detail().into(),
                ElementFill::None,
            )
            .with_overlayed_scrollbar()
            .finish(),
        )
        .with_max_height(ADD_POPOVER_LIST_MAX_HEIGHT)
        .finish();

        let selected = self.add_selection.len() + self.tailscale_selection.len();
        let import_label = Text::new_inline(
            crate::t!(
                "workspace-left-panel-ssh-manager-add-import-selected",
                count = (selected as i64)
            ),
            appearance.ui_font_family(),
            appearance.ui_font_body(),
        )
        .with_color(if selected > 0 {
            theme.background().into_solid()
        } else {
            muted.into()
        })
        .finish();
        let accent = theme.accent().into_solid();
        let import_btn = Hoverable::new(self.add_import_btn.clone(), move |mouse| {
            let mut c = Container::new(import_label)
                .with_horizontal_padding(12.0)
                .with_vertical_padding(5.0)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(6.0)));
            c = if selected > 0 {
                c.with_background_color(if mouse.is_hovered() {
                    coloru_with_opacity(accent, 90)
                } else {
                    accent
                })
            } else {
                c.with_border(Border::all(1.0).with_border_color(divider.into()))
            };
            c.finish()
        });
        let import_btn = if selected > 0 {
            import_btn
                .with_cursor(Cursor::PointingHand)
                .on_click(|ctx, _, _| {
                    ctx.dispatch_typed_action(SshManagerPanelAction::ImportSelectedCandidates);
                })
                .finish()
        } else {
            import_btn.finish()
        };
        let footer = Container::new(
            Flex::row()
                .with_main_axis_size(MainAxisSize::Max)
                .with_main_axis_alignment(MainAxisAlignment::End)
                .with_child(import_btn)
                .finish(),
        )
        .with_uniform_padding(8.0)
        .with_border(Border::top(1.0).with_border_color(divider.into()))
        .finish();

        let popover = ConstrainedBox::new(
            Container::new(
                Flex::column()
                    .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .with_main_axis_size(MainAxisSize::Min)
                    .with_child(header)
                    .with_child(search_row)
                    .with_child(
                        Container::new(list)
                            .with_border(Border::top(1.0).with_border_color(divider.into()))
                            .finish(),
                    )
                    .with_child(footer)
                    .finish(),
            )
            .with_background(theme.surface_2())
            .with_border(Border::all(1.0).with_border_color(divider.into()))
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(10.0)))
            .with_drop_shadow(DropShadow::default())
            .finish(),
        )
        .with_width(ADD_POPOVER_WIDTH)
        .finish();

        Dismiss::new(popover)
            .on_dismiss(|ctx, _| {
                ctx.dispatch_typed_action(SshManagerPanelAction::CloseAddPopover);
            })
            .finish()
    }

    /// One icon + label action row at the top of the add popover.
    fn render_add_action_row(
        &self,
        icon: Icon,
        label: String,
        state: MouseStateHandle,
        action: SshManagerPanelAction,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let icon_el = ConstrainedBox::new(
            icon.to_warpui_icon(theme.sub_text_color(theme.surface_2()))
                .finish(),
        )
        .with_width(ITEM_ICON_SIZE)
        .with_height(ITEM_ICON_SIZE)
        .finish();
        let label_el = Text::new_inline(
            label,
            appearance.ui_font_family(),
            appearance.ui_font_body_large(),
        )
        .with_color(theme.main_text_color(theme.surface_2()).into())
        .finish();
        let row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(ITEM_ICON_TEXT_SPACING)
            .with_main_axis_size(MainAxisSize::Max)
            .with_child(icon_el)
            .with_child(label_el)
            .finish();
        Hoverable::new(state, move |mouse| {
            let mut c = Container::new(row)
                .with_vertical_padding(7.0)
                .with_horizontal_padding(ITEM_PADDING_HORIZONTAL)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(6.0)));
            if mouse.is_hovered() {
                c = c.with_background(internal_colors::fg_overlay_2(theme));
            }
            c.finish()
        })
        .with_cursor(Cursor::PointingHand)
        .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
        .finish()
    }

    /// The `~/.ssh/config` suggestions inside the add popover: a section header
    /// with the config path and a Refresh button, the importable hosts as a
    /// checklist, and the hosts already in the saved tree folded behind one row
    /// (PRODUCT.md decision E keeps them visible as "Added" when unfolded).
    fn render_candidates(
        &self,
        query: &str,
        appearance: &warp_core::ui::appearance::Appearance,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let rows = self.candidates.as_ref(app).rows();
        if rows.is_empty() {
            // Auto-discovery is off: the popover offers only the manual and Tailscale paths.
            return Empty::new().finish();
        }

        let muted = theme.sub_text_color(theme.surface_2());
        let main = theme.main_text_color(theme.surface_2());
        let home_dir = dirs::home_dir().and_then(|p| p.to_str().map(String::from));
        let friendly = |path: &str| user_friendly_path(path, home_dir.as_deref()).into_owned();

        let mut col = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
        let mut existing = Vec::new();
        for row in rows {
            match row {
                CandidateRow::Header {
                    path_display,
                    can_refresh,
                    ..
                } => {
                    col.add_child(self.render_candidates_header(
                        &friendly(&path_display),
                        can_refresh,
                        appearance,
                    ));
                }
                CandidateRow::NotFound { path_display } => {
                    col.add_child(self.render_candidates_message(
                        &crate::t!(
                            "workspace-left-panel-ssh-manager-candidates-not-found",
                            path = friendly(&path_display)
                        ),
                        muted,
                        appearance,
                    ));
                }
                CandidateRow::Empty { path_display } => {
                    col.add_child(self.render_candidates_message(
                        &crate::t!(
                            "workspace-left-panel-ssh-manager-candidates-empty",
                            path = friendly(&path_display)
                        ),
                        muted,
                        appearance,
                    ));
                }
                CandidateRow::Error {
                    path_display,
                    message,
                } => {
                    // Error rows use the error red — `ui_error_color` returns a ColorU directly,
                    // the same approach as the "over-limit character counter" in `ai_assistant/panel.rs`.
                    let err_color: pathfinder_color::ColorU = theme.ui_error_color();
                    col.add_child(self.render_candidates_message_color(
                        &crate::t!(
                            "workspace-left-panel-ssh-manager-candidates-error",
                            path = friendly(&path_display),
                            error = message
                        ),
                        err_color,
                        appearance,
                    ));
                }
                CandidateRow::Candidate {
                    alias,
                    hostname,
                    user,
                    port,
                    identity_file: _,
                    added,
                } => {
                    if !matches_add_search(
                        query,
                        &[Some(alias.as_str()), user.as_deref(), hostname.as_deref()],
                    ) {
                        continue;
                    }
                    let fields = CandidateRowFields {
                        alias: &alias,
                        hostname: hostname.as_deref(),
                        user: user.as_deref(),
                        port,
                        added,
                    };
                    let element = self.render_candidate_row(
                        fields,
                        CandidateRowColors { main, muted },
                        appearance,
                    );
                    if added {
                        existing.push(element);
                    } else {
                        col.add_child(element);
                    }
                }
            }
        }

        if !existing.is_empty() {
            col.add_child(self.render_existing_candidates_toggle(existing.len(), appearance));
            if self.add_show_existing {
                for element in existing {
                    col.add_child(element);
                }
            }
        }

        col.with_main_axis_size(MainAxisSize::Min).finish()
    }

    fn render_candidates_header(
        &self,
        path_display: &str,
        can_refresh: bool,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let muted = theme.sub_text_color(theme.surface_2());

        let path = Text::new_inline(
            path_display.to_string(),
            appearance.monospace_font_family(),
            appearance.ui_font_footnote(),
        )
        .with_color(muted.into())
        .with_clip(ClipConfig::ellipsis())
        .finish();

        let refresh_icon = ConstrainedBox::new(Icon::Refresh.to_warpui_icon(muted).finish())
            .with_width(ITEM_ICON_SIZE - 2.0)
            .with_height(ITEM_ICON_SIZE - 2.0)
            .finish();
        let refresh_btn = if can_refresh {
            Hoverable::new(self.candidates_refresh_btn.clone(), move |mouse| {
                let mut c = Container::new(refresh_icon)
                    .with_uniform_padding(3.0)
                    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)));
                if mouse.is_hovered() {
                    c = c.with_background(internal_colors::fg_overlay_2(theme));
                }
                c.finish()
            })
            .with_cursor(Cursor::PointingHand)
            .on_click(|ctx, _, _| {
                ctx.dispatch_typed_action(SshManagerPanelAction::RefreshCandidates);
            })
            .finish()
        } else {
            refresh_icon
        };

        render_add_section_header(
            crate::t!("workspace-left-panel-ssh-manager-candidates-section"),
            Some(
                Flex::row()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_spacing(ITEM_ICON_TEXT_SPACING)
                    .with_child(Shrinkable::new(1.0, Align::new(path).right().finish()).finish())
                    .with_child(refresh_btn)
                    .finish(),
            ),
            appearance,
        )
    }

    /// The fold row for candidates that are already in the saved tree.
    fn render_existing_candidates_toggle(
        &self,
        count: usize,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let muted = theme.sub_text_color(theme.surface_2());
        let chevron = if self.add_show_existing {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        let row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(6.0)
            .with_main_axis_size(MainAxisSize::Max)
            .with_child(
                ConstrainedBox::new(chevron.to_warpui_icon(muted).finish())
                    .with_width(12.0)
                    .with_height(12.0)
                    .finish(),
            )
            .with_child(
                Text::new_inline(
                    crate::t!(
                        "workspace-left-panel-ssh-manager-candidates-existing",
                        count = (count as i64)
                    ),
                    appearance.ui_font_family(),
                    appearance.ui_font_body(),
                )
                .with_color(muted.into())
                .finish(),
            )
            .finish();
        Hoverable::new(self.add_existing_toggle_btn.clone(), move |mouse| {
            let mut c = Container::new(row)
                .with_vertical_padding(6.0)
                .with_horizontal_padding(ITEM_PADDING_HORIZONTAL)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(6.0)));
            if mouse.is_hovered() {
                c = c.with_background(internal_colors::fg_overlay_2(theme));
            }
            c.finish()
        })
        .with_cursor(Cursor::PointingHand)
        .on_click(|ctx, _, _| {
            ctx.dispatch_typed_action(SshManagerPanelAction::ToggleExistingCandidates);
        })
        .finish()
    }

    /// The row offered when the search holds `user@host[:port]`: creates that
    /// host directly (also on Return).
    fn render_create_typed_row(
        &self,
        endpoint: &TypedEndpoint,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let accent = theme.accent().into_solid();
        let label = candidate_endpoint_label(
            Some(endpoint.user.as_str()),
            Some(endpoint.host.as_str()),
            endpoint.port,
        )
        .unwrap_or_default();
        let row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(10.0)
            .with_main_axis_size(MainAxisSize::Max)
            .with_child(
                ConstrainedBox::new(Icon::Plus.to_warpui_icon(accent.into()).finish())
                    .with_width(ITEM_ICON_SIZE)
                    .with_height(ITEM_ICON_SIZE)
                    .finish(),
            )
            .with_child(
                Shrinkable::new(
                    1.0,
                    Flex::column()
                        .with_cross_axis_alignment(CrossAxisAlignment::Start)
                        .with_child(
                            Text::new_inline(
                                crate::t!("workspace-left-panel-ssh-manager-add-create-typed"),
                                appearance.ui_font_family(),
                                appearance.ui_font_body_large(),
                            )
                            .with_color(theme.main_text_color(theme.surface_2()).into())
                            .finish(),
                        )
                        .with_child(
                            Text::new_inline(
                                label,
                                appearance.monospace_font_family(),
                                appearance.ui_font_footnote(),
                            )
                            .with_color(theme.sub_text_color(theme.surface_2()).into())
                            .with_clip(ClipConfig::ellipsis())
                            .finish(),
                        )
                        .finish(),
                )
                .finish(),
            )
            .finish();
        Hoverable::new(self.add_create_btn.clone(), move |mouse| {
            Container::new(row)
                .with_vertical_padding(6.0)
                .with_horizontal_padding(ITEM_PADDING_HORIZONTAL)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(6.0)))
                .with_background_color(coloru_with_opacity(
                    accent,
                    if mouse.is_hovered() { 26 } else { 16 },
                ))
                .finish()
        })
        .with_cursor(Cursor::PointingHand)
        .on_click(|ctx, _, _| {
            ctx.dispatch_typed_action(SshManagerPanelAction::CreateTypedHost);
        })
        .finish()
    }

    /// The Tailscale section of the add popover: a header, then one row per
    /// peer matching the search. Online peers that are not saved yet can be
    /// ticked for the bulk import; offline and saved peers are shown but not
    /// selectable.
    fn render_tailscale_preview(
        &self,
        preview: &TailscalePreview,
        query: &str,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let muted = theme.sub_text_color(theme.surface_2());
        let mut col = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
        col.add_child(render_add_section_header(
            crate::t!("workspace-left-panel-ssh-manager-tailscale-section"),
            None,
            appearance,
        ));
        match preview {
            TailscalePreview::Loading => {
                col.add_child(self.render_candidates_message(
                    &crate::t!("workspace-left-panel-ssh-manager-tailscale-loading"),
                    muted,
                    appearance,
                ));
            }
            TailscalePreview::Failed(error) => {
                col.add_child(self.render_candidates_message_color(
                    error,
                    theme.ui_error_color(),
                    appearance,
                ));
            }
            TailscalePreview::Loaded { peers, .. } if peers.is_empty() => {
                col.add_child(self.render_candidates_message(
                    &crate::t!("workspace-left-panel-ssh-manager-tailscale-empty"),
                    muted,
                    appearance,
                ));
            }
            TailscalePreview::Loaded { peers, saved_hosts } => {
                for peer in peers {
                    if !matches_add_search(
                        query,
                        &[Some(peer.hostname.as_str()), Some(peer.connect_host())],
                    ) {
                        continue;
                    }
                    let saved = saved_hosts.contains(peer.connect_host());
                    col.add_child(self.render_tailscale_row(peer, saved, appearance));
                }
            }
        }
        col.with_main_axis_size(MainAxisSize::Min).finish()
    }

    fn render_tailscale_row(
        &self,
        peer: &TailscaleHost,
        saved: bool,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let main = theme.main_text_color(theme.surface_2());
        let muted = theme.sub_text_color(theme.surface_2());
        let host = peer.connect_host().to_string();
        let selectable = peer.online && !saved;
        let selected = selectable && self.tailscale_selection.contains(&host);

        let checkbox = if selectable {
            render_add_checkbox(selected, appearance)
        } else {
            ConstrainedBox::new(Empty::new().finish())
                .with_width(ADD_CHECKBOX_SIZE)
                .with_height(ADD_CHECKBOX_SIZE)
                .finish()
        };
        let labels = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .with_child(
                Text::new_inline(
                    peer.hostname.clone(),
                    appearance.ui_font_family(),
                    appearance.ui_font_body_large(),
                )
                .with_color(if selectable { main } else { muted }.into())
                .with_clip(ClipConfig::ellipsis())
                .finish(),
            )
            .with_child(
                Text::new_inline(
                    host.clone(),
                    appearance.monospace_font_family(),
                    appearance.ui_font_footnote(),
                )
                .with_color(muted.into())
                .with_clip(ClipConfig::ellipsis())
                .finish(),
            )
            .with_main_axis_size(MainAxisSize::Min)
            .finish();
        let status: Box<dyn Element> = if saved {
            Text::new_inline(
                crate::t!("workspace-left-panel-ssh-manager-candidates-added"),
                appearance.ui_font_family(),
                appearance.ui_font_footnote(),
            )
            .with_color(muted.into())
            .finish()
        } else {
            let dot_color = if peer.online {
                theme.terminal_colors().normal.green.into()
            } else {
                muted.into_solid()
            };
            Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_spacing(5.0)
                .with_child(
                    ConstrainedBox::new(
                        Container::new(Empty::new().finish())
                            .with_background_color(dot_color)
                            .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.0)))
                            .finish(),
                    )
                    .with_width(6.0)
                    .with_height(6.0)
                    .finish(),
                )
                .with_child(
                    Text::new_inline(
                        if peer.online {
                            crate::t!("workspace-left-panel-ssh-manager-tailscale-online")
                        } else {
                            crate::t!("workspace-left-panel-ssh-manager-tailscale-offline")
                        },
                        appearance.ui_font_family(),
                        appearance.ui_font_footnote(),
                    )
                    .with_color(muted.into())
                    .finish(),
                )
                .finish()
        };
        let row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(10.0)
            .with_main_axis_size(MainAxisSize::Max)
            .with_child(checkbox)
            .with_child(Shrinkable::new(1.0, labels).finish())
            .with_child(status)
            .finish();

        let state = self
            .tailscale_row_states
            .get(&host)
            .cloned()
            .unwrap_or_default();
        let hoverable = Hoverable::new(state, move |mouse| {
            let mut c = Container::new(row)
                .with_vertical_padding(6.0)
                .with_horizontal_padding(ITEM_PADDING_HORIZONTAL)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(6.0)));
            if mouse.is_hovered() && selectable {
                c = c.with_background(internal_colors::fg_overlay_2(theme));
            }
            c.finish()
        });
        if !selectable {
            return hoverable.finish();
        }
        hoverable
            .with_cursor(Cursor::PointingHand)
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(SshManagerPanelAction::ToggleTailscaleSelection {
                    host: host.clone(),
                });
            })
            .finish()
    }

    fn render_candidates_message(
        &self,
        text: &str,
        color: warp_core::ui::theme::Fill,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        Container::new(
            Text::new_inline(
                text.to_string(),
                appearance.ui_font_family(),
                appearance.ui_font_body(),
            )
            .with_color(color.into())
            .finish(),
        )
        .with_padding_top(ITEM_PADDING_VERTICAL)
        .with_padding_bottom(ITEM_PADDING_VERTICAL)
        .with_padding_left(ITEM_PADDING_HORIZONTAL + FOLDER_DEPTH_INDENT)
        .with_padding_right(ITEM_PADDING_HORIZONTAL)
        .finish()
    }

    /// Same as `render_candidates_message`, but takes a `ColorU` — Error rows use the red returned directly by
    /// the theme's `ui_error_color()`, avoiding another Fill wrapping.
    fn render_candidates_message_color(
        &self,
        text: &str,
        color: pathfinder_color::ColorU,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        Container::new(
            Text::new_inline(
                text.to_string(),
                appearance.ui_font_family(),
                appearance.ui_font_body(),
            )
            .with_color(color)
            .finish(),
        )
        .with_padding_top(ITEM_PADDING_VERTICAL)
        .with_padding_bottom(ITEM_PADDING_VERTICAL)
        .with_padding_left(ITEM_PADDING_HORIZONTAL + FOLDER_DEPTH_INDENT)
        .with_padding_right(ITEM_PADDING_HORIZONTAL)
        .finish()
    }

    /// One `~/.ssh/config` candidate: a checkbox, the alias, and the
    /// `user@host:port` endpoint on a second line. Clicking the row ticks it for
    /// the bulk import. Hosts already in the tree show "Added" instead of a box.
    fn render_candidate_row(
        &self,
        fields: CandidateRowFields<'_>,
        colors: CandidateRowColors,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let CandidateRowFields {
            alias,
            hostname,
            user,
            port,
            added,
        } = fields;
        let CandidateRowColors { main, muted } = colors;
        let theme = appearance.theme();
        let selected = !added && self.add_selection.contains(alias);

        let checkbox = if added {
            ConstrainedBox::new(Empty::new().finish())
                .with_width(ADD_CHECKBOX_SIZE)
                .with_height(ADD_CHECKBOX_SIZE)
                .finish()
        } else {
            render_add_checkbox(selected, appearance)
        };

        let label_color = if added { muted } else { main };
        let mut title_row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(6.0)
            .with_child(
                Shrinkable::new(
                    1.0,
                    Text::new_inline(
                        alias.to_string(),
                        appearance.ui_font_family(),
                        appearance.ui_font_body_large(),
                    )
                    .with_color(label_color.into())
                    .with_clip(ClipConfig::ellipsis())
                    .finish(),
                )
                .finish(),
            );
        if is_git_service_endpoint(user, hostname) {
            title_row.add_child(
                Container::new(
                    Text::new_inline(
                        crate::t!("workspace-left-panel-ssh-manager-candidates-git-service"),
                        appearance.ui_font_family(),
                        appearance.ui_font_footnote(),
                    )
                    .with_color(muted.into())
                    .finish(),
                )
                .with_horizontal_padding(6.0)
                .with_vertical_padding(1.0)
                .with_background(internal_colors::fg_overlay_2(theme))
                .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.0)))
                .finish(),
            );
        }

        let mut label_col = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .with_child(title_row.with_main_axis_size(MainAxisSize::Min).finish());
        if let Some(endpoint) = candidate_endpoint_label(user, hostname, port) {
            label_col.add_child(
                Text::new_inline(
                    endpoint,
                    appearance.monospace_font_family(),
                    appearance.ui_font_footnote(),
                )
                .with_color(muted.into())
                .with_clip(ClipConfig::ellipsis())
                .finish(),
            );
        }

        let mut row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(10.0)
            .with_main_axis_size(MainAxisSize::Max)
            .with_child(checkbox)
            .with_child(
                Shrinkable::new(
                    1.0,
                    label_col.with_main_axis_size(MainAxisSize::Min).finish(),
                )
                .finish(),
            );
        if added {
            row.add_child(
                Text::new_inline(
                    crate::t!("workspace-left-panel-ssh-manager-candidates-added"),
                    appearance.ui_font_family(),
                    appearance.ui_font_footnote(),
                )
                .with_color(muted.into())
                .finish(),
            );
        }
        let row = row.finish();

        let row_state = self
            .candidate_row_states
            .get(alias)
            .cloned()
            .unwrap_or_default();
        let hoverable = Hoverable::new(row_state, move |mouse| {
            let mut c = Container::new(row)
                .with_vertical_padding(6.0)
                .with_horizontal_padding(ITEM_PADDING_HORIZONTAL)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(6.0)));
            if mouse.is_hovered() && !added {
                c = c.with_background(internal_colors::fg_overlay_2(theme));
            }
            c.finish()
        });
        if added {
            return hoverable.finish();
        }
        let alias_for_click = alias.to_string();
        hoverable
            .with_cursor(Cursor::PointingHand)
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(SshManagerPanelAction::ToggleCandidateSelection {
                    alias: alias_for_click.clone(),
                });
            })
            .finish()
    }

    fn render_session_row(
        &self,
        key: &str,
        identity: TerminalIdentity,
        metadata: Option<String>,
        open_here: bool,
        indent: f32,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let focused =
            self.keyboard_focused && self.focused_row == Some(FocusedRow::Session(key.to_string()));
        let state = self
            .session_row_states
            .get(key)
            .cloned()
            .unwrap_or_default();
        let details = session_row_details(identity.short, metadata, key, appearance);
        let row_key = key.to_string();
        let primary = Hoverable::new(state, move |mouse| {
            let mut row = Container::new(details)
                .with_padding_top(ITEM_PADDING_VERTICAL)
                .with_padding_bottom(ITEM_PADDING_VERTICAL)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)));
            if let Some(fill) = ItemHighlightState::from_flags(focused, mouse.is_hovered())
                .background_color(appearance)
            {
                row = row.with_background(fill);
            }
            let mut stack = Stack::new().with_child(row.finish());
            if mouse.is_hovered() {
                let tooltip = ConstrainedBox::new(
                    appearance
                        .ui_builder()
                        .tool_tip(identity.full)
                        .build()
                        .finish(),
                )
                .with_max_width(400.0)
                .finish();
                // Above the row, like the Cockpit tree, so it never covers
                // the next session.
                stack.add_positioned_overlay_child(
                    tooltip,
                    OffsetPositioning::offset_from_parent(
                        Vector2F::new(0.0, -3.0),
                        ParentOffsetBounds::WindowByPosition,
                        ParentAnchor::TopLeft,
                        ChildAnchor::BottomLeft,
                    ),
                );
            }
            stack.finish()
        })
        .with_cursor(Cursor::PointingHand)
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(SshManagerPanelAction::OpenSessionRow(row_key.clone()))
        })
        .finish();
        let open = self.session_open_actions.get(key).map(|(_, action)| {
            SavePosition::new(
                Container::new(action.render())
                    .with_horizontal_padding(1.0)
                    .finish(),
                &format!("ssh-manager-session:{key}:open"),
            )
            .for_single_frame()
            .finish()
        });
        let end = self.session_end_actions.get(key).map(|action| {
            SavePosition::new(
                Container::new(action.render())
                    .with_horizontal_padding(1.0)
                    .finish(),
                &format!("ssh-manager-session:{key}:end"),
            )
            .for_single_frame()
            .finish()
        });
        // The open-here mark hangs in the fixed indentation slot before the
        // title, so marked and unmarked rows share one text axis. Its meaning
        // is named in the row tooltip.
        let mark: Box<dyn Element> = if open_here {
            SavePosition::new(
                Container::new(
                    Text::new_inline(
                        "\u{2022}".to_string(),
                        appearance.ui_font_family(),
                        appearance.ui_font_body(),
                    )
                    .with_color(theme.accent().into_solid())
                    .finish(),
                )
                .with_padding_left(ITEM_PADDING_HORIZONTAL / 2.0)
                .finish(),
                &format!("ssh-manager-session:{key}:open-here"),
            )
            .for_single_frame()
            .finish()
        } else {
            Empty::new().finish()
        };
        let row = Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                ConstrainedBox::new(mark)
                    .with_width(FOLDER_DEPTH_INDENT)
                    .finish(),
            )
            .with_child(
                Shrinkable::new(1.0, compose_session_row_targets(primary, open, end)).finish(),
            )
            .finish();
        SavePosition::new(
            Container::new(row)
                .with_padding_left(indent - FOLDER_DEPTH_INDENT)
                .with_padding_right(ITEM_PADDING_HORIZONTAL)
                .with_margin_bottom(ITEM_MARGIN_BOTTOM)
                .finish(),
            &FocusedRow::Session(key.to_string()).position_id(),
        )
        .for_single_frame()
        .finish()
    }

    /// Renders one host's native daemon sessions followed by its separately
    /// labelled existing tmux/byobu sessions. Runtime diagnostics remain out of
    /// this ordinary navigation list.
    fn render_session_rows(
        &self,
        node: &SshNode,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Vec<Box<dyn Element>> {
        let theme = appearance.theme();
        let muted: pathfinder_color::ColorU = theme.sub_text_color(theme.surface_2()).into();
        let depth = self.depths.get(&node.id).copied().unwrap_or(0);
        // Server names follow one fixed disclosure slot, without a leading icon.
        // Section labels align with the host; session content is one level in.
        let section_indent = ITEM_PADDING_HORIZONTAL
            + depth as f32 * FOLDER_DEPTH_INDENT
            + ROW_ACTION_SIZE
            + ITEM_PADDING_HORIZONTAL;
        let session_indent = section_indent + FOLDER_DEPTH_INDENT;

        let message = |text: String, color: pathfinder_color::ColorU| -> Box<dyn Element> {
            Container::new(
                Text::new(
                    text,
                    appearance.ui_font_family(),
                    appearance.ui_font_footnote(),
                )
                .with_color(color)
                .soft_wrap(true)
                .finish(),
            )
            .with_padding_top(ITEM_PADDING_VERTICAL)
            .with_padding_bottom(ITEM_PADDING_VERTICAL)
            .with_padding_left(section_indent)
            .with_padding_right(ITEM_PADDING_HORIZONTAL)
            .with_margin_bottom(ITEM_MARGIN_BOTTOM)
            .finish()
        };

        let mut rows = vec![message(
            crate::t!("workspace-left-panel-ssh-manager-zaplex-sessions"),
            muted,
        )];
        let host_inventory = self.host_session_inventories.get(&node.id);
        // Only the first load has nothing to show yet; a refetch keeps the
        // previous rows or error and signals progress in the refresh slot.
        if self.sessions_loading.contains_key(&node.id)
            && host_inventory.is_none()
            && !self.sessions_error.contains_key(&node.id)
        {
            rows.push(
                SavePosition::new(
                    message(
                        crate::t!("workspace-left-panel-ssh-manager-sessions-loading"),
                        muted,
                    ),
                    &format!("ssh-manager-sessions-loading:{}", node.id),
                )
                .for_single_frame()
                .finish(),
            );
            return rows;
        }
        if let Some(err) = self.sessions_error.get(&node.id) {
            // A failed session fetch is an error — render it in the theme's error
            // color, matching the candidates error row (no glyph needed).
            rows.push(
                SavePosition::new(
                    message(err.clone(), theme.ui_error_color()),
                    &format!("ssh-manager-session-error:{}", node.id),
                )
                .for_single_frame()
                .finish(),
            );
            if let Some(action) = self.session_recovery_actions.get(&node.id) {
                if !self.connecting.contains(&node.id) {
                    rows.push(
                        Container::new(ChildView::new(action).finish())
                            .with_padding_left(section_indent)
                            .with_padding_right(ITEM_PADDING_HORIZONTAL)
                            .with_padding_bottom(ITEM_PADDING_VERTICAL)
                            .finish(),
                    );
                }
            }
            return rows;
        }
        if let Some(sessions) = host_inventory
            .map(|inventory| inventory.sessions.as_slice())
            .filter(|sessions| !sessions.is_empty())
        {
            let now_epoch_millis = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64);
            for (key, routed) in
                ordered_daemon_sessions(&node.id, sessions, &self.local_session_panes)
            {
                let row = daemon_session_row(
                    &node.name,
                    &routed.session,
                    self.local_session_panes.get(&key),
                    now_epoch_millis,
                );
                rows.push(self.render_session_row(
                    &key,
                    row.identity,
                    row.metadata,
                    row.open_here,
                    session_indent,
                    appearance,
                ));
            }
        } else {
            rows.push(message(
                crate::t!("workspace-left-panel-ssh-manager-sessions-empty"),
                muted,
            ));
        }

        if let Some(inventory) = self
            .host_session_inventories
            .get(&node.id)
            .map(|inventory| &inventory.multiplexers)
        {
            if !inventory.sessions.is_empty() || !inventory.warnings.is_empty() {
                rows.push(message(
                    crate::t!("workspace-left-panel-ssh-manager-multiplexer-heading"),
                    muted,
                ));
                for warning in &inventory.warnings {
                    rows.push(message(
                        crate::t!(
                            "workspace-left-panel-ssh-manager-multiplexer-scan-error",
                            detail = warning.clone()
                        ),
                        theme.ui_error_color(),
                    ));
                }
                for session in &inventory.sessions {
                    let key = multiplexer_row_key(&node.id, session);
                    let title = if session.name.is_empty() {
                        session.target.clone()
                    } else {
                        session.name.clone()
                    };
                    let metadata = multiplexer_metadata(session);
                    rows.push(self.render_session_row(
                        &key,
                        TerminalIdentity {
                            full: title.clone(),
                            short: title,
                        },
                        Some(metadata),
                        false,
                        session_indent,
                        appearance,
                    ));
                }
            }
        }
        rows
    }

    fn render_tree(&self, appearance: &warp_core::ui::appearance::Appearance) -> Box<dyn Element> {
        let mut col = Flex::column();

        // While the "Add a host" block is shown, suppress the "no servers yet"
        // empty-state — showing both at once reads as a contradiction.
        if self.nodes.is_empty() && !self.adding_mode {
            let theme = appearance.theme();
            let muted = theme.sub_text_color(theme.surface_2());
            let instruction = crate::t!("workspace-left-panel-ssh-manager-tree-empty");
            #[cfg(feature = "integration_tests")]
            let last_char = instruction.chars().count().saturating_sub(1);
            let text = Text::new(
                instruction,
                appearance.ui_font_family(),
                appearance.ui_font_subheading(),
            )
            .with_color(muted.into());
            #[cfg(feature = "integration_tests")]
            let text =
                text.with_saved_char_position(last_char, "connections-empty-last-char".into());
            col.add_child(
                Container::new(text.finish())
                    .with_padding_top(20.0)
                    .with_padding_bottom(20.0)
                    .with_padding_left(ITEM_PADDING_HORIZONTAL)
                    .with_padding_right(ITEM_PADDING_HORIZONTAL)
                    .finish(),
            );
        } else {
            for node in &self.nodes {
                if !self.is_visible(node) {
                    continue;
                }
                col.add_child(self.render_row(node, appearance));
                // Adopt-sidebar: inline running daemon sessions under an expanded host.
                if matches!(node.kind, NodeKind::Server)
                    && self.sessions_expanded.contains(&node.id)
                {
                    for child in self.render_session_rows(node, appearance) {
                        col.add_child(child);
                    }
                }
            }
        }
        let inner = col
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_main_axis_size(MainAxisSize::Min)
            .finish();
        // Right-click on empty space = OpenContextMenu with node None.
        let hoverable = Hoverable::new(self.tree_mouse_state.clone(), move |_| inner)
            .on_right_click(|ctx, _, position| {
                let offset = match ctx.element_position_by_id(SSH_PANEL_POSITION_ID) {
                    Some(bounds) => position - bounds.origin(),
                    None => position,
                };
                ctx.dispatch_typed_action(SshManagerPanelAction::OpenContextMenu {
                    target: None,
                    position: offset,
                });
            })
            .finish();
        // The whole tree area is also a drop target; parent_id=None means dropping to root.
        // Row-level DropTargets have higher priority (smaller), so dropping onto a folder still goes into the folder.
        DropTarget::new(hoverable, SshDropData { parent_id: None }).finish()
    }

    fn render_row(
        &self,
        node: &SshNode,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let depth = self.depths.get(&node.id).copied().unwrap_or(0);
        let is_selected = if self.keyboard_focused {
            self.focused_row == Some(FocusedRow::Node(node.id.clone()))
        } else {
            self.selected_id.as_deref() == Some(node.id.as_str())
        };
        let is_renaming = self
            .rename_state
            .as_ref()
            .map(|rs| rs.node_id == node.id)
            .unwrap_or(false);

        let icon_color = theme.sub_text_color(theme.surface_2());
        let icon_el = tree_row_leading_icon(node.kind).map(|icon| {
            ConstrainedBox::new(icon.to_warpui_icon(icon_color).finish())
                .with_width(ITEM_ICON_SIZE)
                .with_height(ITEM_ICON_SIZE)
                .finish()
        });

        // Folder chevrons belong to their primary target. Server disclosures
        // are separate compact actions so they never trigger the host click.
        let chevron_el: Box<dyn Element> = match node.kind {
            NodeKind::Folder => {
                let chevron_icon = if node.is_collapsed {
                    crate::ui_components::icons::Icon::ChevronRight
                } else {
                    crate::ui_components::icons::Icon::ChevronDown
                };
                ConstrainedBox::new(chevron_icon.to_warpui_icon(icon_color).finish())
                    .with_width(ITEM_ICON_SIZE)
                    .with_height(ITEM_ICON_SIZE)
                    .finish()
            }
            NodeKind::Server => ConstrainedBox::new(Empty::new().finish())
                .with_width(ITEM_ICON_SIZE)
                .finish(),
        };

        // Right half — text or the rename input box.
        // EditorView must be rendered inside a finite-width container, otherwise element.rs:1670 will
        // panic("infinite width constraint on buffer elements"). A Flex::row child
        // has no column-stretch semantics, so wrap it in a ConstrainedBox to give a fixed width.
        let label_or_editor: Box<dyn Element> = if is_renaming {
            let editor_handle = self
                .rename_state
                .as_ref()
                .map(|rs| rs.editor.clone())
                .expect("is_renaming implies rename_state.is_some");
            let input = appearance
                .ui_builder()
                .text_input(editor_handle)
                .with_style(UiComponentStyles {
                    padding: Some(Coords {
                        left: 4.0,
                        right: 4.0,
                        top: 1.0,
                        bottom: 1.0,
                    }),
                    background: Some(theme.surface_2().into()),
                    border_color: Some(theme.accent().into()),
                    border_width: Some(1.0),
                    border_radius: Some(CornerRadius::with_all(Radius::Pixels(3.0))),
                    font_size: Some(appearance.ui_font_body_large()),
                    ..Default::default()
                })
                .build()
                .finish();
            ConstrainedBox::new(input).with_width(180.0).finish()
        } else {
            let label = Text::new_inline(
                node.name.clone(),
                appearance.ui_font_family(),
                appearance.ui_font_body_large(),
            )
            .with_color(theme.main_text_color(theme.surface_2()).into())
            .with_clip(ClipConfig::ellipsis())
            .finish();
            // The full name appears only while the pointer is on the label,
            // above it like in the Cockpit tree; keyboard focus shows as the
            // row highlight instead.
            appearance.ui_builder().overlay_tool_tip_on_element(
                node.name.clone(),
                self.name_tooltip_states
                    .get(&node.id)
                    .cloned()
                    .unwrap_or_default(),
                label,
                ParentAnchor::TopLeft,
                ChildAnchor::BottomLeft,
                Vector2F::new(0.0, -4.0),
            )
        };

        let label_or_editor = SavePosition::new(
            label_or_editor,
            &format!("ssh-manager-node:{}:title", node.id),
        )
        .for_single_frame()
        .finish();
        // Use MainAxisSize::Max so the tree node row fills the panel width, eliminating the gap on the right.
        let mut row_flex = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(ITEM_ICON_TEXT_SPACING);
        if node.kind == NodeKind::Folder {
            row_flex = row_flex
                .with_child(
                    ConstrainedBox::new(Empty::new().finish())
                        .with_width(depth as f32 * FOLDER_DEPTH_INDENT)
                        .finish(),
                )
                .with_child(chevron_el);
        }
        if let Some(icon_el) = icon_el {
            row_flex = row_flex.with_child(icon_el);
        }
        // Keep the identity slot full-width even for short names; the trailing
        // persistence mark must not move with the text's intrinsic width.
        row_flex = row_flex.with_child(Expanded::new(1.0, label_or_editor).finish());
        // Lightning mark: this host opens as a Zaplexify persistent session
        // (survives disconnects). The icon-font mark (#107) is the at-a-glance
        // signal in the host list — quiet, muted, body-sized, not a shout.
        if self.resilient_hosts.contains(&node.id) {
            let mark_size = appearance.ui_font_body();
            row_flex = row_flex.with_child(
                warpui::elements::ConstrainedBox::new(
                    crate::ui_components::icons::Icon::Lightning
                        .to_warpui_icon(theme.sub_text_color(theme.surface_2()))
                        .finish(),
                )
                .with_width(mark_size)
                .with_height(mark_size)
                .finish(),
            );
        }
        let row_capabilities = connection_row_capabilities(
            node.kind,
            is_renaming,
            self.connected_host_ids.contains_key(&node.id),
        );
        let favorite_action: Option<Box<dyn Element>> = if row_capabilities.favorite {
            let action = if self.favorite_host_ids.contains(&node.id) {
                self.unfavorite_actions.get(&node.id)
            } else {
                self.favorite_actions.get(&node.id)
            };
            debug_assert!(action.is_some());
            action.map(CompactRowAction::render)
        } else {
            None
        };
        let connection_action: Option<Box<dyn Element>> =
            if row_capabilities.connect && self.connecting.contains(&node.id) {
                self.connecting_actions
                    .get(&node.id)
                    .map(CompactRowAction::render)
            } else if row_capabilities.connect {
                let action = self.connect_actions.get(&node.id);
                debug_assert!(action.is_some());
                action.map(CompactRowAction::render)
            } else if row_capabilities.disconnect {
                let action = self.disconnect_actions.get(&node.id);
                debug_assert!(action.is_some());
                action.map(CompactRowAction::render)
            } else {
                None
            };
        let row = row_flex.with_main_axis_size(MainAxisSize::Max).finish();

        let state = self.row_states.get(&node.id).cloned().unwrap_or_default();
        let id_for_click = node.id.clone();
        let id_for_double_click = node.id.clone();
        let management_target = row_capabilities.management.then(|| node.id.clone());

        // While renaming, don't accept clicks/right-clicks (let EditorView handle them).
        // Padding must match the normal (hoverable) branch exactly so the row does
        // not shift when rename mode toggles — the normal branch adds no bottom
        // margin, so this one must not either.
        if is_renaming {
            return Container::new(row)
                .with_padding_top(ITEM_PADDING_VERTICAL)
                .with_padding_bottom(ITEM_PADDING_VERTICAL)
                .with_padding_left(if node.kind == NodeKind::Server {
                    2.0 * ITEM_PADDING_HORIZONTAL
                        + ROW_ACTION_SIZE
                        + depth as f32 * FOLDER_DEPTH_INDENT
                } else {
                    ITEM_PADDING_HORIZONTAL
                })
                .with_padding_right(ITEM_PADDING_HORIZONTAL)
                .finish();
        }

        let hoverable = Hoverable::new(state, move |mouse| {
            let mut c = Container::new(row)
                .with_padding_top(ITEM_PADDING_VERTICAL)
                .with_padding_bottom(ITEM_PADDING_VERTICAL)
                .with_padding_left(ITEM_PADDING_HORIZONTAL)
                .with_padding_right(ITEM_PADDING_HORIZONTAL)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)));
            if let Some(fill) = ItemHighlightState::from_flags(is_selected, mouse.is_hovered())
                .background_color(appearance)
            {
                c = c.with_background(fill);
            }
            c.finish()
        })
        .with_cursor(Cursor::PointingHand)
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(SshManagerPanelAction::Click(id_for_click.clone()));
        })
        .on_double_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(SshManagerPanelAction::DoubleClick(
                id_for_double_click.clone(),
            ));
        })
        .on_right_click(move |ctx, _, position| {
            let Some(target) = management_target.as_ref() else {
                return;
            };
            let offset = match ctx.element_position_by_id(SSH_PANEL_POSITION_ID) {
                Some(bounds) => position - bounds.origin(),
                None => position,
            };
            ctx.dispatch_typed_action(SshManagerPanelAction::OpenContextMenu {
                target: Some(target.clone()),
                position: offset,
            });
        })
        .finish();

        // Keep favorite and connection controls outside the primary click
        // target: either action must remain independent from row selection.
        let persistent = self.resilient_hosts.contains(&node.id);
        let refresh_action = if persistent {
            let action = if self.sessions_loading.contains_key(&node.id) {
                self.refreshing_actions.get(&node.id)
            } else {
                self.refresh_actions.get(&node.id)
            };
            action.map(|action| {
                SavePosition::new(
                    action.render(),
                    &format!("ssh-manager-node:{}:refresh", node.id),
                )
                .for_single_frame()
                .finish()
            })
        } else {
            None
        };
        let disclosure = if node.kind == NodeKind::Server {
            let action = if persistent {
                let actions = if self.sessions_expanded.contains(&node.id) {
                    &self.collapse_actions
                } else {
                    &self.expand_actions
                };
                actions.get(&node.id).map(CompactRowAction::render)
            } else {
                None
            };
            Some(
                Container::new(
                    SavePosition::new(
                        ConstrainedBox::new(action.unwrap_or_else(|| Empty::new().finish()))
                            .with_width(ROW_ACTION_SIZE)
                            .with_height(ROW_ACTION_SIZE)
                            .finish(),
                        &format!("ssh-manager-node:{}:disclosure", node.id),
                    )
                    .for_single_frame()
                    .finish(),
                )
                .with_padding_left(ITEM_PADDING_HORIZONTAL + depth as f32 * FOLDER_DEPTH_INDENT)
                .finish(),
            )
        } else {
            None
        };
        let interactive_row = SavePosition::new(
            compose_connection_row_targets(
                hoverable,
                favorite_action,
                connection_action,
                refresh_action,
                disclosure,
            ),
            &FocusedRow::Node(node.id.clone()).position_id(),
        )
        .for_single_frame()
        .finish();

        // Wrap the row into an element that is "both draggable and accepts drops".
        //
        // **Key nesting**: `DropTarget(Container(Draggable(Hoverable)))`.
        // Without the Container layer there is a bug — `Draggable::origin()` returns `child.origin()`
        // (`crates/warpui_core/src/elements/drag/draggable.rs:746-757`), and the
        // child is painted at drag_origin while in the Dragging state, so child.origin() =
        // the ghost position. As a result, when DropTarget wraps Draggable directly, the bounds follow the ghost
        // → the drop target is always under the cursor and can never land on another row. Container.origin/size
        // lock the layout values in their own paint (`container.rs:288 self.origin = ...`),
        // giving the DropTarget stable bounds.
        let drag_state = self
            .row_drag_states
            .get(&node.id)
            .cloned()
            .unwrap_or_default();
        let dragged_id = node.id.clone();
        let draggable = Draggable::new(drag_state, interactive_row)
            .with_accepted_by_drop_target_fn(move |drop_data, _app| {
                if drop_data.as_any().downcast_ref::<SshDropData>().is_some() {
                    AcceptedByDropTarget::Yes
                } else {
                    AcceptedByDropTarget::No
                }
            })
            .on_drop(move |ctx, _app, _bounds, data| {
                if let Some(drop) = data.and_then(|d| d.as_any().downcast_ref::<SshDropData>()) {
                    ctx.dispatch_typed_action(SshManagerPanelAction::MoveNode {
                        node_id: dragged_id.clone(),
                        new_parent_id: drop.parent_id.clone(),
                    });
                }
            })
            .finish();

        // The intermediate Container that locks the layout origin — see the comment above.
        let stable_anchor = Container::new(draggable).finish();

        let drop_parent_id = match node.kind {
            NodeKind::Folder => Some(node.id.clone()),
            NodeKind::Server => node.parent_id.clone(),
        };
        DropTarget::new(
            stable_anchor,
            SshDropData {
                parent_id: drop_parent_id,
            },
        )
        .finish()
    }

    fn context_menu_items(&self) -> Vec<(String, SshManagerPanelAction)> {
        match self.context_menu_target.as_ref() {
            None => vec![
                (
                    crate::t!("workspace-left-panel-ssh-manager-menu-new-folder"),
                    SshManagerPanelAction::AddFolder,
                ),
                (
                    crate::t!("workspace-left-panel-ssh-manager-menu-new-server"),
                    SshManagerPanelAction::AddServer,
                ),
            ],
            Some(id) => {
                let kind = self.nodes.iter().find(|n| &n.id == id).map(|n| n.kind);
                match kind {
                    Some(NodeKind::Folder) => vec![
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-new-folder"),
                            SshManagerPanelAction::AddFolder,
                        ),
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-new-server"),
                            SshManagerPanelAction::AddServer,
                        ),
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-rename"),
                            SshManagerPanelAction::StartRename(id.clone()),
                        ),
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-delete"),
                            SshManagerPanelAction::DeleteSelected,
                        ),
                    ],
                    Some(NodeKind::Server) => vec![
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-edit"),
                            SshManagerPanelAction::Edit,
                        ),
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-connect"),
                            SshManagerPanelAction::Connect,
                        ),
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-sessions"),
                            SshManagerPanelAction::ToggleSessions(id.clone()),
                        ),
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-refresh-sessions"),
                            SshManagerPanelAction::RefreshSessions(id.clone()),
                        ),
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-sftp"),
                            SshManagerPanelAction::OpenSftp,
                        ),
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-clone"),
                            SshManagerPanelAction::CloneServer(id.clone()),
                        ),
                        (
                            crate::t!("workspace-left-panel-ssh-manager-menu-delete"),
                            SshManagerPanelAction::DeleteSelected,
                        ),
                    ],
                    None => vec![],
                }
            }
        }
    }

    fn render_context_menu(
        &self,
        appearance: &warp_core::ui::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let items = self.context_menu_items();
        let mut col = Flex::column().with_cross_axis_alignment(CrossAxisAlignment::Stretch);
        for (i, (label, action)) in items.into_iter().enumerate() {
            let state = self
                .context_menu_item_states
                .get(i)
                .cloned()
                .unwrap_or_default();
            let label_el = Text::new_inline(
                label,
                appearance.ui_font_family(),
                appearance.ui_font_subheading(),
            )
            .with_color(theme.main_text_color(theme.surface_2()).into())
            .finish();
            let row_action = action.clone();
            let is_highlighted = self.context_menu_highlight == Some(i);
            let item = Hoverable::new(state, move |mouse| {
                let mut c = Container::new(label_el)
                    .with_padding_top(CONTEXT_MENU_ITEM_PADDING_V)
                    .with_padding_bottom(CONTEXT_MENU_ITEM_PADDING_V)
                    .with_padding_left(CONTEXT_MENU_ITEM_PADDING_H)
                    .with_padding_right(CONTEXT_MENU_ITEM_PADDING_H)
                    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(3.0)));
                if mouse.is_hovered() || is_highlighted {
                    c = c.with_background(internal_colors::fg_overlay_3(theme));
                }
                c.finish()
            })
            .with_cursor(Cursor::PointingHand)
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(row_action.clone());
                ctx.dispatch_typed_action(SshManagerPanelAction::DismissContextMenu);
            })
            .finish();
            col.add_child(item);
        }
        let menu_inner = ConstrainedBox::new(
            Container::new(col.with_main_axis_size(MainAxisSize::Min).finish())
                .with_background(theme.surface_2())
                .with_border(Border::all(1.0).with_border_color(theme.surface_3().into()))
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(6.0)))
                .with_uniform_padding(4.0)
                .finish(),
        )
        .with_width(CONTEXT_MENU_WIDTH)
        .finish();

        Dismiss::new(menu_inner)
            .on_dismiss(|ctx, _| {
                ctx.dispatch_typed_action(SshManagerPanelAction::DismissContextMenu);
            })
            .finish()
    }

    /// Shared confirmation modal for deleting a host or folder.
    fn render_delete_confirm(&self, impact: &DeleteImpact, app: &AppContext) -> Box<dyn Element> {
        let appearance = warp_core::ui::appearance::Appearance::as_ref(app);
        let theme = appearance.theme();
        let family = appearance.ui_font_family();
        let main = theme.main_text_color(theme.background()).into_solid();
        let muted = theme.sub_text_color(theme.background()).into_solid();

        let title = crate::t!(
            "workspace-left-panel-ssh-manager-delete-title",
            name = impact.node_name.clone()
        );
        let summary = match impact.node_kind {
            NodeKind::Folder if impact.host_names.is_empty() => {
                crate::t!("workspace-left-panel-ssh-manager-delete-folder-empty")
            }
            NodeKind::Folder => crate::t!(
                "workspace-left-panel-ssh-manager-delete-folder-summary",
                count = (impact.host_names.len() as u64)
            ),
            NodeKind::Server => crate::t!("workspace-left-panel-ssh-manager-delete-host-summary"),
        };
        let hosts = if matches!(impact.node_kind, NodeKind::Folder) && !impact.host_names.is_empty()
        {
            Some(crate::t!(
                "workspace-left-panel-ssh-manager-delete-contained-hosts",
                hosts = impact.host_names.join(", ")
            ))
        } else {
            None
        };
        let credentials = if impact.credential_impacts.is_empty() {
            crate::t!("workspace-left-panel-ssh-manager-delete-credential-assignments-none")
        } else {
            let assignments = impact
                .credential_impacts
                .iter()
                .map(|assignment| {
                    format!(
                        "{} \u{2192} {}",
                        assignment.host_name, assignment.credential_label
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            crate::t!(
                "workspace-left-panel-ssh-manager-delete-credential-assignments",
                assignments = assignments
            )
        };

        let mut body = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_spacing(8.0)
            .with_child(
                Text::new(summary, family, appearance.ui_font_body())
                    .with_color(main)
                    .finish(),
            );
        if let Some(hosts) = hosts {
            body.add_child(
                Text::new(hosts, family, appearance.ui_font_body())
                    .with_color(muted)
                    .finish(),
            );
        }
        body.add_child(
            Text::new(credentials, family, appearance.ui_font_body())
                .with_color(muted)
                .finish(),
        );
        body.add_child(
            Text::new(
                crate::t!("workspace-left-panel-ssh-manager-delete-cannot-undo"),
                family,
                appearance.ui_font_body(),
            )
            .with_color(main)
            .finish(),
        );
        let scrollable_body = ClippedScrollable::vertical(
            self.delete_confirm_scroll_state.clone(),
            body.finish(),
            ScrollbarWidth::Auto,
            theme.disabled_text_color(theme.background()).into(),
            theme.main_text_color(theme.background()).into(),
            ElementFill::None,
        )
        .with_overlayed_scrollbar()
        .finish();
        let bounded_body = ConstrainedBox::new(scrollable_body)
            .with_max_height(DELETE_CONFIRM_BODY_MAX_HEIGHT)
            .finish();

        let buttons = modal_frame::modal_footer(
            ChildView::new(&self.delete_confirm_cancel_btn).finish(),
            ChildView::new(&self.delete_confirm_confirm_btn).finish(),
        );
        let content = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_main_axis_size(MainAxisSize::Min)
            .with_child(
                Container::new(modal_frame::modal_header(
                    title,
                    None,
                    ChildView::new(&self.delete_confirm_close_btn).finish(),
                    appearance,
                ))
                .with_margin_bottom(16.0)
                .finish(),
            )
            .with_child(bounded_body)
            .with_child(Container::new(buttons).with_margin_top(20.0).finish())
            .finish();

        let card = modal_frame::modal_card(content, modal_frame::MODAL_WIDTH_STANDARD, appearance);
        modal_frame::modal_overlay(card, Some(SshManagerPanelAction::CancelDelete), app)
    }

    /// Confirmation for ending a listed session: what ends, and a warning
    /// when an agent runs in it.
    fn render_end_session_confirm(
        &self,
        pending: &PendingEndSession,
        app: &AppContext,
    ) -> Box<dyn Element> {
        let appearance = warp_core::ui::appearance::Appearance::as_ref(app);
        let theme = appearance.theme();
        let family = appearance.ui_font_family();
        let main = theme.main_text_color(theme.background()).into_solid();

        let mut body = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_spacing(8.0)
            .with_child(
                Text::new(
                    crate::t!(
                        "workspace-left-panel-ssh-manager-session-end-summary",
                        host = pending.host_name.clone()
                    ),
                    family,
                    appearance.ui_font_body(),
                )
                .with_color(main)
                .finish(),
            );
        if pending.agent_running {
            body.add_child(
                Text::new(
                    crate::t!("workspace-left-panel-ssh-manager-session-end-agent"),
                    family,
                    appearance.ui_font_body(),
                )
                .with_color(main)
                .finish(),
            );
        }
        let buttons = modal_frame::modal_footer(
            ChildView::new(&self.end_confirm_cancel_btn).finish(),
            ChildView::new(&self.end_confirm_confirm_btn).finish(),
        );
        let content = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_main_axis_size(MainAxisSize::Min)
            .with_child(
                Container::new(modal_frame::modal_header(
                    crate::t!(
                        "workspace-left-panel-ssh-manager-session-end-title",
                        name = pending.title.clone()
                    ),
                    None,
                    ChildView::new(&self.end_confirm_close_btn).finish(),
                    appearance,
                ))
                .with_margin_bottom(16.0)
                .finish(),
            )
            .with_child(body.finish())
            .with_child(Container::new(buttons).with_margin_top(20.0).finish())
            .finish();

        let card = modal_frame::modal_card(content, modal_frame::MODAL_WIDTH_STANDARD, appearance);
        modal_frame::modal_overlay(card, Some(SshManagerPanelAction::CancelEndSession), app)
    }
}

impl Entity for SshManagerPanel {
    type Event = SshManagerPanelEvent;
}

impl TypedActionView for SshManagerPanel {
    type Action = SshManagerPanelAction;

    fn handle_action(&mut self, action: &SshManagerPanelAction, ctx: &mut ViewContext<Self>) {
        match action {
            SshManagerPanelAction::OpenSessionRow(key) => {
                if let Some(action) = self.session_row_action(key) {
                    self.focused_row = Some(FocusedRow::Session(key.clone()));
                    self.handle_action(&action, ctx);
                } else if let Some(node_id) = self
                    .nodes
                    .iter()
                    .find(|node| key.starts_with(&format!("{}:", node.id)))
                    .map(|node| node.id.clone())
                {
                    // The row was rendered before its host's session list changed.
                    self.reload_stale_session_list(node_id, ctx);
                }
            }
            SshManagerPanelAction::FocusPrevious => self.move_focus(false, ctx),
            SshManagerPanelAction::FocusNext => self.move_focus(true, ctx),
            SshManagerPanelAction::ActivateFocused => {
                let action = self
                    .navigation_rows()
                    .into_iter()
                    .find(|(row, _)| Some(row) == self.focused_row.as_ref())
                    .map(|(_, action)| action);
                if let Some(action) = action {
                    self.handle_action(&action, ctx);
                }
            }
            SshManagerPanelAction::CollapseFocused => self.set_focused_expanded(false, ctx),
            SshManagerPanelAction::ExpandFocused => self.set_focused_expanded(true, ctx),
            SshManagerPanelAction::RefreshFocused => {
                if let Some(id) = self
                    .focused_node_id()
                    .filter(|id| self.resilient_hosts.contains(id))
                {
                    self.handle_action(&SshManagerPanelAction::RefreshSessions(id), ctx);
                }
            }
            SshManagerPanelAction::AddRootFolder => self.on_add_folder_with_parent(None, ctx),
            SshManagerPanelAction::AddFolder => {
                let parent = self.parent_for_new_node();
                self.on_add_folder_with_parent(parent, ctx)
            }
            SshManagerPanelAction::OpenAddPopover => self.on_open_add_popover(ctx),
            SshManagerPanelAction::CloseAddPopover => {
                if self.adding_mode {
                    self.close_add_popover(ctx);
                    ctx.notify();
                }
            }
            SshManagerPanelAction::ToggleCandidateSelection { alias } => {
                if !self.add_selection.remove(alias) {
                    self.add_selection.insert(alias.clone());
                }
                ctx.notify();
            }
            SshManagerPanelAction::ImportSelectedCandidates => {
                self.on_import_selected_candidates(ctx)
            }
            SshManagerPanelAction::ToggleExistingCandidates => {
                self.add_show_existing = !self.add_show_existing;
                ctx.notify();
            }
            SshManagerPanelAction::ToggleTailscaleSelection { host } => {
                if !self.tailscale_selection.remove(host) {
                    self.tailscale_selection.insert(host.clone());
                }
                ctx.notify();
            }
            SshManagerPanelAction::CreateTypedHost => self.on_create_typed_host(ctx),
            SshManagerPanelAction::AddServer => self.on_add_server(ctx),
            SshManagerPanelAction::DiscoverTailscale => self.on_discover_tailscale(ctx),
            SshManagerPanelAction::DeleteSelected => self.on_request_delete(ctx),
            SshManagerPanelAction::ConfirmDelete => self.on_confirm_delete(ctx),
            SshManagerPanelAction::CancelDelete => self.on_cancel_delete(ctx),
            SshManagerPanelAction::EndSessionRow(key) => self.on_request_end_session(key, ctx),
            SshManagerPanelAction::ConfirmEndSession => self.on_confirm_end_session(ctx),
            SshManagerPanelAction::CancelEndSession => {
                if self.pending_end.take().is_some() {
                    ctx.notify();
                }
            }
            SshManagerPanelAction::Connect => self.on_connect(ctx),
            SshManagerPanelAction::Edit => self.on_edit(ctx),
            SshManagerPanelAction::CloneServer(id) => self.on_clone_server(id, ctx),
            SshManagerPanelAction::ToggleFavorite(id) => {
                if let Some(node) = self
                    .nodes
                    .iter()
                    .find(|node| node.id == *id && node.kind == NodeKind::Server)
                {
                    let favorite = Favorite::new(FavoriteKind::Host, id.clone(), node.name.clone());
                    FavoritesStore::handle(ctx).update(ctx, |store, ctx| {
                        store.toggle(favorite, ctx);
                    });
                }
            }
            SshManagerPanelAction::ToggleConnection(id) => self.on_toggle_connection(id, ctx),
            SshManagerPanelAction::ToggleSessions(id) => self.on_toggle_sessions(id.clone(), ctx),
            SshManagerPanelAction::ConnectForSessions(id) => {
                self.sessions_expanded.insert(id.clone());
                let server = warp_ssh_manager::with_conn(|conn| resolve_server_for_node(conn, id))
                    .ok()
                    .flatten();
                if server.is_some_and(|server| {
                    server.auth_type != AuthType::Key || !server.session_resilience.is_enabled()
                }) {
                    ctx.emit(SshManagerPanelEvent::OpenServerEditor {
                        node_id: id.clone(),
                    });
                } else if !self.connecting.contains(id) {
                    self.dispatch_connect_for(id, ctx);
                }
            }
            SshManagerPanelAction::RefreshSessions(id) => {
                self.focused_row = Some(FocusedRow::Node(id.clone()));
                ctx.focus_self();
                self.sessions_expanded.insert(id.clone());
                self.fetch_sessions(id.clone(), ctx);
                ctx.notify();
            }
            SshManagerPanelAction::AdoptSession {
                node_id,
                pty_session_id,
                pty_generation,
                daemon_route,
            } => self.on_adopt_session(
                node_id.clone(),
                pty_session_id.clone(),
                *pty_generation,
                daemon_route.clone(),
                ctx,
            ),
            SshManagerPanelAction::OpenMultiplexerSession { node_id, session } => {
                self.on_open_multiplexer_session(node_id.clone(), session.clone(), ctx)
            }
            SshManagerPanelAction::Click(id) => self.on_click(id.clone(), ctx),
            SshManagerPanelAction::StartRename(id) => self.enter_rename(id.clone(), false, ctx),
            SshManagerPanelAction::CommitRename => self.commit_rename(ctx),
            SshManagerPanelAction::CancelRename => self.cancel_rename(ctx),
            SshManagerPanelAction::OpenContextMenu { target, position } => {
                self.on_open_context_menu(target.clone(), *position, ctx)
            }
            SshManagerPanelAction::DismissContextMenu => self.on_dismiss_context_menu(ctx),
            SshManagerPanelAction::EditFocused => self.on_edit_focused(ctx),
            SshManagerPanelAction::DeleteFocused => self.on_delete_focused(ctx),
            SshManagerPanelAction::OpenFocusedContextMenu => self.on_open_focused_context_menu(ctx),
            SshManagerPanelAction::ContextMenuHighlightPrevious => {
                self.move_context_menu_highlight(false, ctx)
            }
            SshManagerPanelAction::ContextMenuHighlightNext => {
                self.move_context_menu_highlight(true, ctx)
            }
            SshManagerPanelAction::ContextMenuActivateHighlighted => {
                self.on_activate_context_menu_highlight(ctx)
            }
            SshManagerPanelAction::MoveNode {
                node_id,
                new_parent_id,
            } => self.on_move_node(node_id.clone(), new_parent_id.clone(), ctx),
            SshManagerPanelAction::ToggleNodeCollapsed(id) => {
                self.on_toggle_node_collapsed(id, ctx)
            }
            SshManagerPanelAction::ToggleAllFolders => self.on_toggle_all_folders(ctx),
            SshManagerPanelAction::DoubleClick(id) => self.on_double_click(id.clone(), ctx),
            SshManagerPanelAction::OpenSftp => self.on_open_sftp(ctx),
            SshManagerPanelAction::RefreshCandidates => {
                self.candidates.update(ctx, |vm, ctx| vm.refresh(ctx));
                self.sync_candidate_row_states(ctx);
                ctx.notify();
            }
        }
    }
}

impl View for SshManagerPanel {
    fn ui_name() -> &'static str {
        "SshManagerPanel"
    }

    fn on_focus(&mut self, focus_ctx: &FocusContext, ctx: &mut ViewContext<Self>) {
        if focus_ctx.is_self_focused() {
            self.keyboard_focused = true;
            if !self
                .navigation_rows()
                .iter()
                .any(|(row, _)| Some(row) == self.focused_row.as_ref())
            {
                self.focused_row = self.navigation_rows().first().map(|(row, _)| row.clone());
            }
            ctx.notify();
        }
    }

    fn on_blur(&mut self, blur_ctx: &BlurContext, ctx: &mut ViewContext<Self>) {
        if blur_ctx.is_self_blurred() {
            self.keyboard_focused = false;
            ctx.notify();
        }
    }

    fn keymap_context(&self, _ctx: &AppContext) -> warpui::keymap::Context {
        let mut context = Self::default_keymap_context();
        if self.keyboard_focused
            && self.rename_state.is_none()
            && self.pending_delete.is_none()
            && self.pending_end.is_none()
            && self.context_menu_position.is_none()
        {
            context.set.insert("SshManagerPanelNavigation");
        }
        if self.keyboard_focused && self.context_menu_position.is_some() {
            context.set.insert("SshManagerPanelContextMenu");
        }
        if self.pending_delete.is_some() {
            context.set.insert("SshManagerDeleteConfirm");
        } else if self.pending_end.is_some() {
            context.set.insert("SshManagerEndSessionConfirm");
        }
        context
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = warp_core::ui::appearance::Appearance::as_ref(app);

        let toolbar = Container::new(self.render_toolbar())
            .with_uniform_padding(PANEL_HORIZONTAL_PADDING)
            .finish();

        let tree = Container::new(self.render_tree(appearance))
            .with_padding_left(PANEL_HORIZONTAL_PADDING - ITEM_PADDING_HORIZONTAL)
            .with_padding_right(PANEL_HORIZONTAL_PADDING - ITEM_PADDING_HORIZONTAL)
            .finish();

        let root_content = Flex::column()
            .with_main_axis_size(MainAxisSize::Min)
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_child(tree)
            .finish();

        let scrollable_content = ClippedScrollable::vertical_centered(
            self.content_scroll_state.clone(),
            root_content,
            ScrollbarWidth::Custom(4.0),
            appearance.theme().nonactive_ui_detail().into(),
            appearance.theme().active_ui_detail().into(),
            ElementFill::None,
        )
        .with_overlayed_scrollbar()
        .finish();

        let panel_content = Container::new(
            Flex::column()
                .with_main_axis_size(MainAxisSize::Max)
                .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
                .with_child(toolbar)
                .with_child(Shrinkable::new(1.0, scrollable_content).finish())
                .finish(),
        )
        .with_background(appearance.theme().surface_2())
        .finish();

        let positioned_panel = SavePosition::new(panel_content, SSH_PANEL_POSITION_ID).finish();

        // Overlays: the context menu and/or the delete-confirmation dialog. With
        // neither up, return the bare panel unchanged.
        if self.context_menu_position.is_none()
            && self.pending_delete.is_none()
            && self.pending_end.is_none()
            && !self.adding_mode
        {
            return positioned_panel;
        }

        let mut stack = Stack::new();
        stack.add_child(positioned_panel);
        // The saved tree shows **only** what the user deliberately added. The
        // "Add a host" popover floats below the toolbar "+" while the user is
        // actively adding, so nothing unsolicited appears in the list and the
        // list never moves.
        if self.adding_mode {
            stack.add_positioned_overlay_child(
                self.render_add_popover(appearance, app),
                OffsetPositioning::offset_from_save_position_element(
                    ADD_HOST_BUTTON_POSITION_ID,
                    vec2f(0., 4.),
                    PositionedElementOffsetBounds::WindowByPosition,
                    PositionedElementAnchor::BottomLeft,
                    ChildAnchor::TopLeft,
                ),
            );
        }
        if let Some(position) = self.context_menu_position {
            let menu_el = self.render_context_menu(appearance);
            let positioning = OffsetPositioning::offset_from_parent(
                position,
                ParentOffsetBounds::ParentByPosition,
                ParentAnchor::TopLeft,
                ChildAnchor::TopLeft,
            );
            stack.add_positioned_overlay_child(menu_el, positioning);
        }
        if let Some(pending) = self.pending_delete.as_ref() {
            stack.add_overlay_child(self.render_delete_confirm(&pending.impact, app));
        }
        if let Some(pending) = self.pending_end.as_ref() {
            stack.add_overlay_child(self.render_end_session_confirm(pending, app));
        }
        stack.finish()
    }
}

// --- helpers --------------------------------------------------------------

/// Compute the parent ID for a new node based on the current selection and the node list.
/// - Folder selected → create it as a child under that folder
/// - Server selected → create it as a sibling (inheriting the server's parent)
/// - Nothing selected → create at the root level (return None)
fn resolve_parent_for_new_node(selected_id: Option<&str>, nodes: &[SshNode]) -> Option<String> {
    let id = selected_id?;
    let node = nodes.iter().find(|n| n.id == id)?;
    match node.kind {
        NodeKind::Folder => Some(node.id.clone()),
        NodeKind::Server => node.parent_id.clone(),
    }
}

fn validate_candidate_endpoint(
    candidate: &SshConfigCandidate,
) -> Result<ValidatedSshEndpoint, SshEndpointValidationError> {
    match candidate.invalid_port.as_deref() {
        Some(invalid_port) => {
            validate_ssh_endpoint(EndpointUse::Save, &candidate.alias, invalid_port)
        }
        None => validate_ssh_endpoint(
            EndpointUse::Save,
            &candidate.alias,
            &candidate.port.unwrap_or(22).to_string(),
        ),
    }
}

fn descendant_server_nodes<'a>(nodes: &'a [SshNode], node_id: &str) -> Vec<&'a SshNode> {
    let mut subtree_ids = std::collections::HashSet::from([node_id.to_string()]);
    loop {
        let mut changed = false;
        for node in nodes {
            if node
                .parent_id
                .as_ref()
                .is_some_and(|parent_id| subtree_ids.contains(parent_id))
            {
                changed |= subtree_ids.insert(node.id.clone());
            }
        }
        if !changed {
            break;
        }
    }
    nodes
        .iter()
        .filter(|node| subtree_ids.contains(&node.id) && matches!(node.kind, NodeKind::Server))
        .collect()
}

fn build_delete_impact(
    nodes: &[SshNode],
    node_id: &str,
    credential_impacts_by_host: &HashMap<String, Vec<String>>,
) -> Option<DeleteImpact> {
    let target = nodes.iter().find(|node| node.id == node_id)?;
    let hosts = descendant_server_nodes(nodes, node_id);
    let host_names = hosts.iter().map(|host| host.name.clone()).collect();
    let credential_impacts = hosts
        .into_iter()
        .flat_map(|host| {
            credential_impacts_by_host
                .get(&host.id)
                .into_iter()
                .flatten()
                .map(move |credential_label| DeleteCredentialImpact {
                    host_name: host.name.clone(),
                    credential_label: credential_label.clone(),
                })
        })
        .collect();
    Some(DeleteImpact {
        node_id: target.id.clone(),
        node_name: target.name.clone(),
        node_kind: target.kind,
        host_names,
        credential_impacts,
    })
}

fn delete_credential_impacts(
    host: &DeleteHostExpectation,
    onekey_labels: &HashMap<String, String>,
) -> Vec<String> {
    let mut impacts = Vec::new();
    match host.auth_type {
        AuthType::Password => {}
        AuthType::Key => {
            if let Some(path) = &host.key_path {
                impacts.push(crate::t!(
                    "workspace-left-panel-ssh-manager-delete-credential-identity-file",
                    path = path.clone()
                ));
            }
        }
        AuthType::OneKey => {
            if let Some(credential_id) = &host.credential_id {
                let label = onekey_labels
                    .get(credential_id)
                    .cloned()
                    .unwrap_or_else(|| {
                        crate::t!("workspace-left-panel-ssh-manager-delete-credential-unavailable")
                    });
                impacts.push(crate::t!(
                    "workspace-left-panel-ssh-manager-delete-credential-onekey-assignment",
                    label = label
                ));
            }
        }
    }
    for kind in &host.secret_kinds {
        let impact = match kind {
            SecretKind::Password => {
                crate::t!("workspace-left-panel-ssh-manager-delete-credential-password")
            }
            SecretKind::Passphrase => {
                crate::t!("workspace-left-panel-ssh-manager-delete-credential-passphrase")
            }
            SecretKind::RootPassword => {
                crate::t!("workspace-left-panel-ssh-manager-delete-credential-root-password")
            }
            SecretKind::OneKeyPassword => continue,
        };
        impacts.push(impact);
    }
    impacts
}

fn sort_for_display(nodes: Vec<SshNode>, depths: &HashMap<String, usize>) -> Vec<SshNode> {
    use std::collections::{BTreeMap, HashSet};
    let ids: HashSet<String> = nodes.iter().map(|n| n.id.clone()).collect();
    let mut by_parent: BTreeMap<Option<String>, Vec<SshNode>> = BTreeMap::new();
    for n in nodes {
        by_parent.entry(n.parent_id.clone()).or_default().push(n);
    }
    for v in by_parent.values_mut() {
        v.sort_by_key(|n| (n.sort_order, n.name.clone()));
    }
    let mut out = Vec::with_capacity(depths.len());
    fn walk(
        parent: Option<&String>,
        by_parent: &BTreeMap<Option<String>, Vec<SshNode>>,
        out: &mut Vec<SshNode>,
        seen: &mut HashSet<String>,
    ) {
        if let Some(children) = by_parent.get(&parent.cloned()) {
            for c in children {
                if !seen.insert(c.id.clone()) {
                    continue;
                }
                out.push(c.clone());
                walk(Some(&c.id), by_parent, out, seen);
            }
        }
    }
    let root_parents: Vec<Option<String>> = by_parent
        .keys()
        .filter(|parent| parent.as_ref().is_none_or(|id| !ids.contains(id)))
        .cloned()
        .collect();
    let mut seen = HashSet::new();
    for parent in root_parents {
        walk(parent.as_ref(), &by_parent, &mut out, &mut seen);
    }
    for children in by_parent.values() {
        for child in children {
            if !seen.insert(child.id.clone()) {
                continue;
            }
            out.push(child.clone());
            walk(Some(&child.id), &by_parent, &mut out, &mut seen);
        }
    }
    out
}

fn compute_depths(nodes: &[SshNode]) -> HashMap<String, usize> {
    let by_id: HashMap<&str, &SshNode> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut depths = HashMap::with_capacity(nodes.len());
    for n in nodes {
        let mut d = 0;
        let mut p = n.parent_id.as_deref();
        while let Some(pid) = p {
            let Some(parent) = by_id.get(pid) else {
                break;
            };
            d += 1;
            p = parent.parent_id.as_deref();
            if d > 64 {
                break;
            }
        }
        depths.insert(n.id.clone(), d);
    }
    depths
}

/// Pull the `host` field of all ssh_servers rows in one go. On failure, return an empty Vec — when SQLite
/// is temporarily down, the candidates section's "Added" badge renders as "no imported items at all", rather than
/// crashing the whole panel.
fn list_server_hosts() -> Vec<String> {
    use diesel::prelude::*;
    use persistence::schema::ssh_servers;
    warp_ssh_manager::with_conn(|conn| {
        let hosts: Vec<String> = ssh_servers::table.select(ssh_servers::host).load(conn)?;
        Ok(hosts)
    })
    .unwrap_or_else(|e| {
        log::warn!("ssh_manager: failed to list server hosts for candidates: {e:?}");
        Vec::new()
    })
}

/// Import one discovery result atomically, including its sync-version changes.
/// Hosts of every saved server, used to mark Tailscale peers that are already added.
fn saved_server_hosts(conn: &mut SqliteConnection) -> anyhow::Result<HashSet<String>> {
    let mut hosts = HashSet::new();
    for node in SshRepository::list_nodes(conn)? {
        if matches!(node.kind, NodeKind::Server) {
            if let Some(info) = SshRepository::get_server(conn, &node.id)? {
                hosts.insert(info.host);
            }
        }
    }
    Ok(hosts)
}

fn import_tailscale_hosts(
    conn: &mut SqliteConnection,
    parent: Option<&str>,
    candidates: &[TailscaleHost],
) -> anyhow::Result<usize> {
    conn.transaction(|conn| {
        let mut existing = saved_server_hosts(conn)?;
        let mut count = 0usize;
        for candidate in candidates {
            let host = candidate.connect_host().to_string();
            if host.is_empty() || existing.contains(&host) {
                continue;
            }
            let info = SshServerInfo {
                node_id: String::new(),
                host: host.clone(),
                port: 22,
                username: String::new(),
                auth_type: AuthType::Key,
                key_path: None,
                credential_id: None,
                startup_command: None,
                // Persisted text: composed without a Fluent placeable so no
                // bidi isolates end up in the stored note.
                notes: Some(format!(
                    "{} ({})",
                    crate::t!("workspace-left-panel-ssh-manager-note-discovered-via-tailscale"),
                    candidate.os
                )),
                last_connected_at: None,
                session_resilience: warp_ssh_manager::SessionResilience::default(),
                ring_ceiling_mb: 0,
            };
            let name = unique_name(conn, parent, &candidate.hostname)?;
            SshRepository::create_server(conn, parent, &name, &info)?;
            existing.insert(host);
            count += 1;
        }
        Ok(count)
    })
}

fn resolve_server_for_node(
    conn: &mut diesel::sqlite::SqliteConnection,
    node_id: &str,
) -> anyhow::Result<Option<SshServerInfo>> {
    let Some(mut server) = SshRepository::get_server(conn, node_id)? else {
        return Ok(None);
    };
    let auth = SshRepository::resolve_server_auth(conn, &server)?;
    server.username = auth.username;
    server.key_path = auth.key_path;
    server.auth_type = auth.auth_type;
    Ok(Some(server))
}

/// The resolved connection fields a session listing depends on. Names, notes,
/// placement and folder state are not part of it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SessionEndpoint {
    host: String,
    port: u16,
    username: String,
    auth_type: AuthType,
    key_path: Option<String>,
    session_resilience: SessionResilience,
}

/// Reads every server's session endpoint (with effective OneKey auth) and the
/// set of hosts with session persistence enabled.
fn load_session_endpoints(
    nodes: &[SshNode],
) -> (
    HashMap<String, SessionEndpoint>,
    std::collections::HashSet<String>,
) {
    warp_ssh_manager::with_conn(|c| {
        let mut endpoints = HashMap::new();
        let mut resilient = std::collections::HashSet::new();
        for node in nodes.iter().filter(|node| node.kind == NodeKind::Server) {
            let Some(server) = SshRepository::get_server(c, &node.id)? else {
                continue;
            };
            if server.session_resilience.is_enabled() {
                resilient.insert(node.id.clone());
            }
            match SshRepository::resolve_server_auth(c, &server) {
                Ok(auth) => {
                    endpoints.insert(
                        node.id.clone(),
                        SessionEndpoint {
                            host: server.host,
                            port: server.port,
                            username: auth.username,
                            auth_type: auth.auth_type,
                            key_path: auth.key_path,
                            session_resilience: server.session_resilience,
                        },
                    );
                }
                Err(error) => {
                    log::warn!(
                        "ssh_manager: cannot resolve auth for {}: {error:?}",
                        node.id
                    );
                }
            }
        }
        Ok((endpoints, resilient))
    })
    .unwrap_or_default()
}

/// Create a blank registered SSH host at the top level (the "New server" path)
/// and return its `node_id`. Shared by this panel's add button and the Conductor
/// spine's "＋ Add host" (design §10 folds host add/edit onto the spine). The
/// caller opens the editor + broadcasts the tree change.
pub(crate) fn create_blank_host() -> anyhow::Result<String> {
    let base_name = crate::t!("workspace-left-panel-ssh-manager-default-server-name");
    warp_ssh_manager::with_conn(|c| {
        let name = unique_name(c, None, &base_name)?;
        let info = SshServerInfo::new_default(String::new());
        let node = SshRepository::create_server(c, None, &name, &info)?;
        Ok(node.id)
    })
}

fn unique_name(
    conn: &mut diesel::sqlite::SqliteConnection,
    parent: Option<&str>,
    base: &str,
) -> Result<String, anyhow::Error> {
    use diesel::prelude::*;
    use persistence::schema::ssh_nodes;
    let existing: Vec<String> = match parent {
        Some(p) => ssh_nodes::table
            .filter(ssh_nodes::parent_id.eq(p))
            .select(ssh_nodes::name)
            .load(conn)?,
        None => ssh_nodes::table
            .filter(ssh_nodes::parent_id.is_null())
            .select(ssh_nodes::name)
            .load(conn)?,
    };
    let set: std::collections::HashSet<String> = existing.into_iter().collect();
    if !set.contains(base) {
        return Ok(base.to_string());
    }
    for i in 2..1000 {
        let cand = format!("{base} {i}");
        if !set.contains(&cand) {
            return Ok(cand);
        }
    }
    Ok(format!("{base} {}", uuid::Uuid::new_v4()))
}

fn multiplexer_row_key(node_id: &str, session: &MultiplexerSessionInfo) -> String {
    format!("{node_id}:mux:{}:{}", session.kind, session.target)
}

fn multiplexer_attach_mode(kind: i32, attached_clients: u32) -> Option<MultiplexerAttachMode> {
    match MultiplexerKind::try_from(kind).ok()? {
        MultiplexerKind::Tmux | MultiplexerKind::ByobuTmux => Some(MultiplexerAttachMode::Tmux),
        MultiplexerKind::ByobuScreen if attached_clients > 0 => {
            Some(MultiplexerAttachMode::ScreenAttached)
        }
        MultiplexerKind::ByobuScreen => Some(MultiplexerAttachMode::ScreenDetached),
        MultiplexerKind::Unspecified => None,
    }
}

/// The multiplexer kind plus the window and client counts the backend
/// reported; the protocol uses 0 for "not reported".
fn multiplexer_metadata(session: &MultiplexerSessionInfo) -> String {
    let mut parts = vec![multiplexer_kind_label(session.kind)];
    if session.windows > 0 {
        parts.push(crate::t!(
            "workspace-left-panel-ssh-manager-multiplexer-windows",
            count = session.windows
        ));
    }
    if session.attached_clients > 0 {
        parts.push(crate::t!(
            "workspace-left-panel-ssh-manager-multiplexer-clients",
            count = session.attached_clients
        ));
    }
    parts.join(" · ")
}

fn multiplexer_kind_label(kind: i32) -> String {
    match MultiplexerKind::try_from(kind) {
        Ok(MultiplexerKind::Tmux) => "tmux".to_string(),
        Ok(MultiplexerKind::ByobuTmux) => "byobu (tmux)".to_string(),
        Ok(MultiplexerKind::ByobuScreen) => "byobu (screen)".to_string(),
        Ok(MultiplexerKind::Unspecified) | Err(_) => {
            crate::t!("workspace-left-panel-ssh-manager-multiplexer-kind-unknown")
        }
    }
}

#[cfg(test)]
#[path = "panel_tests.rs"]
mod tests;
