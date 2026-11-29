use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use warp_core::ui::theme::color::internal_colors;
use warp_core::{send_telemetry_from_ctx, ui::Icon, HostId, SessionId};
use warp_util::path::LineAndColumnArg;
use warpui::{
    elements::{
        resizable_state_handle, ChildView, ConstrainedBox, Container, CornerRadius,
        CrossAxisAlignment, DragBarSide, Element, Empty, Fill as ElementFill, Flex,
        MainAxisAlignment, MainAxisSize, MouseStateHandle, ParentElement, Radius, Resizable,
        ResizableStateHandle, Shrinkable,
    },
    platform::Cursor,
    ui_components::components::{Coords, UiComponent, UiComponentStyles},
    AppContext, Entity, FocusContext, ModelHandle, SingletonEntity, TypedActionView, View,
    ViewContext, ViewHandle, WeakViewHandle,
};

use crate::ai::agent::conversation::AIConversationId;
use crate::ai::agent_conversations_model::AgentConversationsModel;
use crate::ai::skills::{SkillManager, SkillOpenOrigin};
use crate::cockpit::accounts_panel::CockpitAccountsPanelEvent;
use crate::cockpit::model::{CockpitEvent, CockpitModel};
use crate::cockpit::style::attention_coloru;
use crate::cockpit::{CockpitAccountsPanel, CockpitPanel};
use crate::code::editor_management::CodeSource;
#[cfg(feature = "local_fs")]
use crate::code::file_tree::FileTreeEvent;
use crate::coding_panel_enablement_state::CodingPanelEnablementState;
use crate::drive::panel::{DrivePanel, DrivePanelEvent};
use crate::pane_group::working_directories::WorkingDirectory;
use crate::pane_group::{PaneGroup, WorkingDirectoriesEvent, WorkingDirectoriesModel};
#[cfg(feature = "local_fs")]
use crate::server::telemetry::CodePanelsFileOpenEntrypoint;
use crate::server::telemetry::{FileTreeSource, WarpDriveSource};
use crate::settings_view::keybindings::{KeybindingChangedEvent, KeybindingChangedNotifier};
use crate::skill_manager::{SkillManagerPanel, SkillManagerPanelEvent};
use crate::ssh_manager::SshManagerPanel;
use crate::terminal::model::session::Session;
#[cfg(feature = "local_fs")]
use crate::util::file::external_editor::EditorSettings;
#[cfg(feature = "local_fs")]
use crate::util::openable_file_type::resolve_file_target_with_editor_choice;
use crate::util::openable_file_type::FileTarget;
use crate::view_components::action_button::{ActionButton, ButtonSize, PaneHeaderTheme};
use crate::workspace::view::conversation_list::view::{
    ConversationListView, Event as ConversationListViewEvent,
};
use crate::workspace::view::global_search::view::{
    Event as GlobalSearchViewEvent, GlobalSearchEntryFocus, GlobalSearchView,
};
use crate::workspace::view::server_file_browser::{ServerFileBrowserEvent, ServerFileBrowserView};
use crate::workspace::view::{
    LEFT_PANEL_AGENT_CONVERSATIONS_BINDING_NAME, LEFT_PANEL_GLOBAL_SEARCH_BINDING_NAME,
    LEFT_PANEL_PROJECT_EXPLORER_BINDING_NAME, LEFT_PANEL_SKILL_MANAGER_BINDING_NAME,
    LEFT_PANEL_SSH_MANAGER_BINDING_NAME, LEFT_PANEL_ZAPLEX_DRIVE_BINDING_NAME,
    OPEN_GLOBAL_SEARCH_BINDING_NAME, TOGGLE_CONVERSATION_LIST_VIEW_BINDING_NAME,
    TOGGLE_PROJECT_EXPLORER_BINDING_NAME, TOGGLE_ZAPLEX_DRIVE_BINDING_NAME,
};
use crate::{
    appearance::Appearance,
    code::file_tree::FileTreeView,
    drive::panel::{MAX_SIDEBAR_WIDTH_RATIO, MIN_SIDEBAR_WIDTH},
    pane_group::pane::view::header::{components::HEADER_EDGE_PADDING, PANE_HEADER_HEIGHT},
    pane_group::{self},
    terminal::resizable_data::{ModalType, ResizableData},
    ui_components::{
        buttons::{icon_button, icon_button_with_color},
        icons,
        red_notification_dot::RedNotificationDot,
    },
    util::bindings::keybinding_name_to_display_string,
    workspace::WorkspaceAction,
    TelemetryEvent,
};

#[derive(Default)]
struct MouseStateHandles {
    project_explorer_button: MouseStateHandle,
    global_search_button: MouseStateHandle,
    warp_drive_button: MouseStateHandle,
    conversation_list_view_button: MouseStateHandle,
    ssh_manager_button: MouseStateHandle,
    server_file_browser_button: MouseStateHandle,
    skill_manager_button: MouseStateHandle,
    cockpit_button: MouseStateHandle,
    cockpit_accounts_button: MouseStateHandle,
    return_from_secondary_view_button: MouseStateHandle,
}

impl MouseStateHandles {
    /// The hover state of the toolbelt button for `action`. The toolbelt's
    /// buttons depend on the enabled views, so each button keeps its own
    /// handle instead of taking whichever comes next in a fixed list.
    fn for_action(&self, action: &LeftPanelAction) -> MouseStateHandle {
        match action {
            LeftPanelAction::ProjectExplorer => self.project_explorer_button.clone(),
            LeftPanelAction::GlobalSearch { .. } => self.global_search_button.clone(),
            LeftPanelAction::ZaplexDrive => self.warp_drive_button.clone(),
            LeftPanelAction::ConversationListView => self.conversation_list_view_button.clone(),
            LeftPanelAction::SshManager => self.ssh_manager_button.clone(),
            LeftPanelAction::ServerFileBrowser => self.server_file_browser_button.clone(),
            LeftPanelAction::SkillManager => self.skill_manager_button.clone(),
            LeftPanelAction::Cockpit => self.cockpit_button.clone(),
            LeftPanelAction::CockpitAccounts => self.cockpit_accounts_button.clone(),
            LeftPanelAction::ReturnFromSecondaryView => {
                self.return_from_secondary_view_button.clone()
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum LeftPanelAction {
    ProjectExplorer,
    GlobalSearch { entry_focus: GlobalSearchEntryFocus },
    ZaplexDrive,
    ConversationListView,
    SshManager,
    ServerFileBrowser,
    SkillManager,
    Cockpit,
    CockpitAccounts,
    ReturnFromSecondaryView,
}

pub enum LeftPanelEvent {
    #[cfg_attr(not(feature = "local_fs"), allow(dead_code))]
    FileTree(pane_group::Event),
    ZaplexDrive(DrivePanelEvent),
    ServerFileBrowser(ServerFileBrowserEvent),
    #[cfg_attr(not(feature = "local_fs"), allow(dead_code))]
    OpenFileWithTarget {
        path: PathBuf,
        target: FileTarget,
        line_col: Option<LineAndColumnArg>,
    },
    OpenSkillFile {
        source: CodeSource,
    },
    /// User clicks a file in remote file tree → main window should open it as remote buffer.
    #[cfg_attr(not(feature = "local_tty"), allow(dead_code))]
    OpenRemoteFile {
        remote_path: crate::code::buffer_location::RemotePath,
    },
    /// User clicks an image in remote file tree → main window should open it with remote image viewer.
    #[cfg_attr(not(feature = "local_tty"), allow(dead_code))]
    OpenRemoteImage {
        remote_path: crate::code::buffer_location::RemotePath,
    },
    NewConversationInNewTab,
    ShowDeleteConfirmationDialog {
        conversation_id: AIConversationId,
        conversation_title: String,
        terminal_view_id: Option<warpui::EntityId>,
    },
    /// User clicks server / double-clicks / right-clicks "Edit" in SSH manager tree → main window should
    /// open/focus `SshServerPane` in central area (specific: `WorkspaceView::open_ssh_server`).
    OpenSshServerEditor {
        node_id: String,
    },
    /// User right-clicks "Connect" in SSH manager → main window runs `ssh ...` in new terminal pane
    /// and launches SecretInjector (implemented in Commit 3; currently a placeholder event).
    OpenSshTerminal {
        node_id: String,
        server: warp_ssh_manager::SshServerInfo,
    },
    /// User right-clicks "SFTP Browse" in SSH manager → main window opens SFTP file browser pane.
    OpenSftpPane {
        node_id: String,
        server: warp_ssh_manager::SshServerInfo,
    },
    /// User clicked "open dashboard" in the cockpit sidebar → main window opens
    /// the roomy cockpit pane in the central area.
    /// Open the cockpit pane: `None` = the fleet dashboard, `Some(account.key)`
    /// = that account's own pane (deduped on the key — see
    /// `Workspace::open_cockpit_pane_for`).
    OpenCockpitPane(Option<String>),
    /// User clicked a listed running daemon session in the SSH manager → main
    /// window adopts it (attach + replay) in a new tab.
    AdoptDaemonSession {
        server: warp_ssh_manager::SshServerInfo,
        pty_session_id: String,
        pty_generation: u64,
        daemon_route: Option<remote_server::transport::DaemonRuntimeRoute>,
        expected_host_id: Option<String>,
        expected_daemon_runtime: Option<remote_server::transport::DaemonRuntimeRoute>,
    },
    OpenMultiplexerSession {
        node_id: String,
        server: warp_ssh_manager::SshServerInfo,
        mode: warp_ssh_manager::MultiplexerAttachMode,
        target: String,
        session_name: String,
        window_count: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolPanelView {
    ProjectExplorer,
    GlobalSearch { entry_focus: GlobalSearchEntryFocus },
    ZaplexDrive,
    ConversationListView,
    SshManager,
    ServerFileBrowser,
    SkillManager,
    Cockpit,
    CockpitAccounts,
}

const TOOLBELT_SEPARATOR_HEIGHT: f32 = 14.;

/// The toolbelt's groups, shown in this order with a hairline between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ToolbeltGroup {
    Agents,
    Remote,
    Local,
}

impl ToolPanelView {
    pub fn toolbelt_group(self) -> ToolbeltGroup {
        match self {
            Self::Cockpit | Self::CockpitAccounts | Self::ConversationListView => {
                ToolbeltGroup::Agents
            }
            Self::SshManager | Self::ServerFileBrowser => ToolbeltGroup::Remote,
            Self::ProjectExplorer
            | Self::GlobalSearch { .. }
            | Self::ZaplexDrive
            | Self::SkillManager => ToolbeltGroup::Local,
        }
    }
}

/// Whether a group hairline belongs before each button.
fn toolbelt_separators(groups: &[ToolbeltGroup]) -> Vec<bool> {
    groups
        .iter()
        .enumerate()
        .map(|(index, group)| index > 0 && groups[index - 1] != *group)
        .collect()
}

/// Encapsulates the active view state to enforce that all mutations go through
/// `active_view_state::set`, which handles necessary side effects.
mod active_view_state {
    use super::ToolPanelView;
    use warpui::ViewContext;

    pub struct ActiveViewState(ToolPanelView);

    impl ActiveViewState {
        pub fn get(&self) -> ToolPanelView {
            self.0
        }
    }

    pub fn new(view: ToolPanelView) -> ActiveViewState {
        ActiveViewState(view)
    }

    pub fn set(
        left_panel: &mut super::LeftPanelView,
        new_view: ToolPanelView,
        ctx: &mut ViewContext<super::LeftPanelView>,
    ) {
        let previous = left_panel.active_view.0;
        left_panel.active_view.0 = new_view;
        left_panel.update_button_active_states();
        ctx.notify();

        let was_conversation_list_open = previous == ToolPanelView::ConversationListView;
        let is_conversation_list_open = new_view == ToolPanelView::ConversationListView;
        if was_conversation_list_open && !is_conversation_list_open {
            left_panel.on_conversation_list_view_visibility_changed(false, ctx);
        } else if !was_conversation_list_open && is_conversation_list_open {
            left_panel.on_conversation_list_view_visibility_changed(true, ctx);
        }

        left_panel.update_active_file_tree_subscription_state(ctx);
    }
}

pub struct ToolbeltButtonConfig {
    pub group: ToolbeltGroup,
    pub icon: warp_core::ui::Icon,
    /// Optional icon to use when the given toolbelt option is in an active state.
    pub active_icon: Option<warp_core::ui::Icon>,
    pub tooltip_text: String,
    pub action: LeftPanelAction,
    /// Whether the button should be rendered with an "active" state.
    pub render_with_active_state: bool,
    /// Ordered list of binding names used to populate the tooltip keybinding display.
    ///
    /// Earlier bindings in the list are preferred in the tooltip.
    pub tooltip_keybinding_names: Vec<&'static str>,
    /// Cached keybinding display string for the tooltip.
    ///
    /// This is updated in response to [`KeybindingChangedEvent`]s.
    pub tooltip_keybinding: Option<String>,
}

pub struct LeftPanelView {
    resizable_state_handle: ResizableStateHandle,
    mouse_state_handles: MouseStateHandles,
    close_button_mouse_state: MouseStateHandle,
    secondary_back_button: ViewHandle<ActionButton>,
    warp_drive_view: ViewHandle<DrivePanel>,
    conversation_list_view: ViewHandle<ConversationListView>,
    ssh_manager_view: ViewHandle<SshManagerPanel>,
    server_file_browser_view: ViewHandle<ServerFileBrowserView>,
    skill_manager_view: ViewHandle<SkillManagerPanel>,
    cockpit_view: ViewHandle<CockpitPanel>,
    cockpit_accounts_view: ViewHandle<CockpitAccountsPanel>,
    /// How many fleet agents wait on the user (drives the toolbelt mark and
    /// its accessible label).
    fleet_waiting: usize,
    active_view: active_view_state::ActiveViewState,
    available_views: Vec<ToolPanelView>,
    toolbelt_buttons: Vec<ToolbeltButtonConfig>,
    active_pane_group: Option<WeakViewHandle<PaneGroup>>,
    #[cfg_attr(not(feature = "local_fs"), allow(dead_code))]
    working_directories_model: ModelHandle<WorkingDirectoriesModel>,
    is_agent_management_view_open: bool,
    panel_position: super::PanelPosition,
}

fn toolbelt_tooltip_keybinding(binding_names: &[&'static str], app: &AppContext) -> Option<String> {
    let mut parts = Vec::new();
    let mut seen = HashSet::new();

    // Preserve caller-provided ordering so we can prioritize specific bindings.
    for binding_name in binding_names {
        if let Some(displayed) = keybinding_name_to_display_string(binding_name, app) {
            if seen.insert(displayed.clone()) {
                parts.push(displayed);
            }
        }
    }

    (!parts.is_empty()).then(|| parts.join(", "))
}

/// Secondary panels are drill-ins, not parallel navigation roots. Deriving the
/// return target from the configured primary views keeps the back path intact
/// after panel close/reopen and after restoring a persisted active view.
fn secondary_return_target(
    active_view: ToolPanelView,
    available_views: &[ToolPanelView],
) -> Option<ToolPanelView> {
    let cockpit_is_primary = available_views.contains(&ToolPanelView::Cockpit);
    let ssh_manager_is_primary = available_views.contains(&ToolPanelView::SshManager);

    (active_view == ToolPanelView::SshManager && cockpit_is_primary && !ssh_manager_is_primary)
        .then_some(ToolPanelView::Cockpit)
}

/// The Sessions toolbelt entry carries the amber waiting mark while another
/// view hides the tree, so switching to the accounts never hides that an agent
/// needs the user (#504). The tree's own header shows the count when it is open.
fn sessions_entry_shows_attention(active_view: ToolPanelView, fleet_waiting: bool) -> bool {
    fleet_waiting && active_view != ToolPanelView::Cockpit
}

fn view_remains_available(active_view: ToolPanelView, available_views: &[ToolPanelView]) -> bool {
    available_views
        .iter()
        .any(|view| match (view, active_view) {
            (ToolPanelView::GlobalSearch { .. }, ToolPanelView::GlobalSearch { .. }) => true,
            _ => std::mem::discriminant(view) == std::mem::discriminant(&active_view),
        })
        || secondary_return_target(active_view, available_views).is_some()
}

impl LeftPanelView {
    pub(crate) fn set_ssh_connecting(
        &mut self,
        node_id: &str,
        connecting: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.ssh_manager_view.update(ctx, |view, ctx| {
            view.set_connecting(node_id, connecting, ctx);
        });
    }

    pub fn new(
        working_directories_model: ModelHandle<WorkingDirectoriesModel>,
        views: Vec<ToolPanelView>,
        ctx: &mut ViewContext<Self>,
    ) -> Self {
        let resizable_data_handle = ResizableData::handle(ctx);
        let resizable_state_handle = match resizable_data_handle
            .as_ref(ctx)
            .get_handle(ctx.window_id(), ModalType::LeftPanelWidth)
        {
            Some(handle) => handle,
            None => {
                log::error!("Couldn't retrieve left panel resizable state handle.");
                resizable_state_handle(600.0)
            }
        };
        let warp_drive_view = ctx.add_typed_action_view(DrivePanel::new);
        let secondary_back_button = ctx.add_typed_action_view(|_| {
            ActionButton::new(crate::t!("cockpit-zone-connections"), PaneHeaderTheme)
                .with_size(ButtonSize::XSmall)
                .with_icon(Icon::ArrowLeft)
                .with_tooltip(crate::t!("workspace-left-panel-back-to-connections"))
                .on_click(|ctx| ctx.dispatch_typed_action(LeftPanelAction::ReturnFromSecondaryView))
        });
        let conversation_list_view = ctx.add_typed_action_view(ConversationListView::new);
        let ssh_manager_view = ctx.add_typed_action_view(SshManagerPanel::new);
        let server_file_browser_view = ctx.add_typed_action_view(ServerFileBrowserView::new);
        let skill_manager_view = ctx.add_typed_action_view(SkillManagerPanel::new);
        let cockpit_view = ctx.add_typed_action_view(CockpitPanel::new);
        let cockpit_accounts_view = ctx.add_typed_action_view(CockpitAccountsPanel::new);
        ctx.subscribe_to_view(&cockpit_accounts_view, |_, _, event, ctx| match event {
            CockpitAccountsPanelEvent::OpenCockpitPane(account_key) => {
                ctx.emit(LeftPanelEvent::OpenCockpitPane(account_key.clone()));
            }
        });
        // The Sessions toolbelt entry mirrors waiting attention while another
        // view is active; re-render only when that fact flips.
        ctx.subscribe_to_model(&CockpitModel::handle(ctx), |me, model, event, ctx| {
            if matches!(event, CockpitEvent::Updated) {
                let waiting = model.as_ref(ctx).inventory().needs_me;
                if waiting != me.fleet_waiting {
                    me.fleet_waiting = waiting;
                    ctx.notify();
                }
            }
        });
        let fleet_waiting = CockpitModel::as_ref(ctx).inventory().needs_me;
        ctx.subscribe_to_view(&ssh_manager_view, |_me, _, event, ctx| {
            use crate::ssh_manager::SshManagerPanelEvent;
            match event {
                SshManagerPanelEvent::OpenServerEditor { node_id } => {
                    ctx.emit(LeftPanelEvent::OpenSshServerEditor {
                        node_id: node_id.clone(),
                    });
                }
                SshManagerPanelEvent::OpenSshTerminal { node_id, server } => {
                    ctx.emit(LeftPanelEvent::OpenSshTerminal {
                        node_id: node_id.clone(),
                        server: server.clone(),
                    });
                }
                SshManagerPanelEvent::OpenSftpPane { node_id, server } => {
                    ctx.emit(LeftPanelEvent::OpenSftpPane {
                        node_id: node_id.clone(),
                        server: server.clone(),
                    });
                }
                SshManagerPanelEvent::AdoptDaemonSession {
                    server,
                    pty_session_id,
                    pty_generation,
                    daemon_route,
                    expected_host_id,
                    expected_daemon_runtime,
                } => {
                    ctx.emit(LeftPanelEvent::AdoptDaemonSession {
                        server: server.clone(),
                        pty_session_id: pty_session_id.clone(),
                        pty_generation: *pty_generation,
                        daemon_route: daemon_route.clone(),
                        expected_host_id: expected_host_id.clone(),
                        expected_daemon_runtime: expected_daemon_runtime.clone(),
                    });
                }
                SshManagerPanelEvent::OpenMultiplexerSession {
                    node_id,
                    server,
                    mode,
                    target,
                    session_name,
                    window_count,
                } => {
                    ctx.emit(LeftPanelEvent::OpenMultiplexerSession {
                        node_id: node_id.clone(),
                        server: server.clone(),
                        mode: *mode,
                        target: target.clone(),
                        session_name: session_name.clone(),
                        window_count: *window_count,
                    });
                }
                SshManagerPanelEvent::PersistenceError(msg) => {
                    log::error!("ssh_manager persistence error: {msg}");
                }
            }
        });
        ctx.subscribe_to_view(&skill_manager_view, |_me, _, event, ctx| match event {
            SkillManagerPanelEvent::OpenSkillFile { path } => {
                let reference = SkillManager::as_ref(ctx).reference_for_skill_path(path);
                ctx.emit(LeftPanelEvent::OpenSkillFile {
                    source: CodeSource::Skill {
                        reference,
                        path: path.clone(),
                        origin: SkillOpenOrigin::SkillManager,
                    },
                });
            }
        });

        ctx.subscribe_to_view(&warp_drive_view, |_me, _, event, ctx| {
            ctx.emit(LeftPanelEvent::ZaplexDrive(event.clone()));
        });
        ctx.subscribe_to_view(&server_file_browser_view, |_me, _, event, ctx| {
            ctx.emit(LeftPanelEvent::ServerFileBrowser(event.clone()));
        });

        ctx.subscribe_to_view(&conversation_list_view, |_me, _, event, ctx| match event {
            ConversationListViewEvent::NewConversationInNewTab => {
                ctx.emit(LeftPanelEvent::NewConversationInNewTab);
            }
            ConversationListViewEvent::ShowDeleteConfirmationDialog {
                conversation_id,
                conversation_title,
                terminal_view_id,
            } => {
                ctx.emit(LeftPanelEvent::ShowDeleteConfirmationDialog {
                    conversation_id: *conversation_id,
                    conversation_title: conversation_title.clone(),
                    terminal_view_id: *terminal_view_id,
                });
            }
        });

        let active_view = views.first().copied().unwrap_or(ToolPanelView::SshManager);
        let toolbelt_buttons = views
            .iter()
            .map(|view| Self::create_toolbelt_button_config(view, ctx))
            .collect();

        ctx.subscribe_to_model(
            &KeybindingChangedNotifier::handle(ctx),
            |me, _, event, ctx| match event {
                KeybindingChangedEvent::BindingChanged { .. } => {
                    for button in &mut me.toolbelt_buttons {
                        button.tooltip_keybinding =
                            toolbelt_tooltip_keybinding(&button.tooltip_keybinding_names, ctx);
                    }

                    ctx.notify();
                }
            },
        );

        ctx.subscribe_to_model(&working_directories_model, |me, _, event, ctx| {
            if let WorkingDirectoriesEvent::DirectoriesChanged {
                pane_group_id,
                directories,
            } = event
            {
                let Some(active_pane_group) = &me.active_pane_group else {
                    return;
                };
                let Some(active_pane_group) = active_pane_group.upgrade(ctx) else {
                    return;
                };
                if active_pane_group.id() != *pane_group_id {
                    return;
                }
                let has_terminal_session = directories.iter().any(|dir| dir.terminal_id.is_some());

                // Update GlobalSearchView root directories based on all working directories
                let roots: Vec<PathBuf> = directories.iter().map(|d| d.path.clone()).collect();

                let global_search_view =
                    me.get_or_create_global_search_view_for_pane_group(active_pane_group.id(), ctx);
                global_search_view.update(ctx, |view, view_ctx| {
                    view.set_root_directories(roots, view_ctx);
                });

                let directories: Vec<PathBuf> =
                    directories.iter().map(|dir| dir.path.clone()).collect();

                // Directories are already in display order (most recent first) from the model
                let directories = deduplicate_by_directory_name(directories);
                let file_tree_view =
                    me.get_or_create_file_tree_view_for_pane_group(active_pane_group.id(), ctx);

                let is_visible =
                    active_pane_group.as_ref(ctx).left_panel_open && me.is_file_tree_active();
                file_tree_view.update(ctx, |view, ctx| {
                    view.set_root_directories(directories, ctx);
                    view.set_has_terminal_session(has_terminal_session, ctx);
                    view.set_is_active(is_visible, ctx);

                    if is_visible {
                        view.auto_expand_to_most_recent_directory(ctx);
                    }
                });
                ctx.notify();
            }
        });

        let mut view = Self {
            resizable_state_handle,
            mouse_state_handles: Default::default(),
            close_button_mouse_state: Default::default(),
            secondary_back_button,
            warp_drive_view,
            conversation_list_view,
            ssh_manager_view,
            server_file_browser_view,
            skill_manager_view,
            cockpit_view,
            cockpit_accounts_view,
            fleet_waiting,
            active_view: active_view_state::new(active_view),
            available_views: views,
            toolbelt_buttons,
            active_pane_group: None,
            working_directories_model,
            is_agent_management_view_open: false,
            panel_position: super::PanelPosition::Left,
        };
        view.update_button_active_states();

        view
    }

    pub fn set_agent_management_view_open(&mut self, is_open: bool, ctx: &mut ViewContext<Self>) {
        self.is_agent_management_view_open = is_open;
        ctx.notify();
    }

    pub fn set_panel_position(
        &mut self,
        position: super::PanelPosition,
        ctx: &mut ViewContext<Self>,
    ) {
        self.panel_position = position;
        ctx.notify();
    }

    /// Updates the available tool panel views.
    /// If the currently active view is no longer available, switches to the first available view.
    pub fn update_available_views(
        &mut self,
        views: Vec<ToolPanelView>,
        ctx: &mut ViewContext<Self>,
    ) {
        // Check if the current active view is still available
        let current_view = self.active_view.get();
        let is_current_view_available = view_remains_available(current_view, &views);

        // Rebuild toolbelt buttons
        self.toolbelt_buttons = views
            .iter()
            .map(|view| Self::create_toolbelt_button_config(view, ctx))
            .collect();

        // If current view is no longer available, switch to the first available view
        if !is_current_view_available {
            if let Some(first_view) = views.first().copied() {
                active_view_state::set(self, first_view, ctx);
            }
        } else {
            self.update_button_active_states();
        }
        self.available_views = views;

        ctx.notify();
    }

    fn create_toolbelt_button_config(
        view: &ToolPanelView,
        ctx: &ViewContext<Self>,
    ) -> ToolbeltButtonConfig {
        match view {
            ToolPanelView::ProjectExplorer => {
                let tooltip_keybinding_names = vec![
                    LEFT_PANEL_PROJECT_EXPLORER_BINDING_NAME,
                    TOGGLE_PROJECT_EXPLORER_BINDING_NAME,
                ];

                ToolbeltButtonConfig {
                    group: view.toolbelt_group(),
                    icon: Icon::Code1,
                    active_icon: None,
                    tooltip_text: crate::t!("workspace-left-panel-project-explorer"),
                    action: LeftPanelAction::ProjectExplorer,
                    render_with_active_state: false,
                    tooltip_keybinding: toolbelt_tooltip_keybinding(&tooltip_keybinding_names, ctx),
                    tooltip_keybinding_names,
                }
            }
            ToolPanelView::GlobalSearch { .. } => {
                let tooltip_keybinding_names = vec![
                    LEFT_PANEL_GLOBAL_SEARCH_BINDING_NAME,
                    OPEN_GLOBAL_SEARCH_BINDING_NAME,
                ];

                ToolbeltButtonConfig {
                    group: view.toolbelt_group(),
                    icon: Icon::Search,
                    active_icon: None,
                    tooltip_text: crate::t!("workspace-left-panel-global-search"),
                    action: LeftPanelAction::GlobalSearch {
                        entry_focus: GlobalSearchEntryFocus::QueryEditor,
                    },
                    render_with_active_state: false,
                    tooltip_keybinding: toolbelt_tooltip_keybinding(&tooltip_keybinding_names, ctx),
                    tooltip_keybinding_names,
                }
            }
            ToolPanelView::ZaplexDrive => {
                let tooltip_keybinding_names = vec![
                    LEFT_PANEL_ZAPLEX_DRIVE_BINDING_NAME,
                    TOGGLE_ZAPLEX_DRIVE_BINDING_NAME,
                ];

                ToolbeltButtonConfig {
                    group: view.toolbelt_group(),
                    icon: Icon::ZaplexDrive,
                    active_icon: None,
                    tooltip_text: crate::t!("workspace-left-panel-warp-drive"),
                    action: LeftPanelAction::ZaplexDrive,
                    render_with_active_state: false,
                    tooltip_keybinding: toolbelt_tooltip_keybinding(&tooltip_keybinding_names, ctx),
                    tooltip_keybinding_names,
                }
            }
            ToolPanelView::ConversationListView => {
                let tooltip_keybinding_names = vec![
                    LEFT_PANEL_AGENT_CONVERSATIONS_BINDING_NAME,
                    TOGGLE_CONVERSATION_LIST_VIEW_BINDING_NAME,
                ];

                ToolbeltButtonConfig {
                    group: view.toolbelt_group(),
                    icon: Icon::Conversation,
                    active_icon: Some(Icon::Conversation),
                    tooltip_text: crate::t!("workspace-left-panel-agent-conversations"),
                    action: LeftPanelAction::ConversationListView,
                    render_with_active_state: false,
                    tooltip_keybinding: toolbelt_tooltip_keybinding(&tooltip_keybinding_names, ctx),
                    tooltip_keybinding_names,
                }
            }
            ToolPanelView::SshManager => {
                let tooltip_keybinding_names = vec![LEFT_PANEL_SSH_MANAGER_BINDING_NAME];
                ToolbeltButtonConfig {
                    group: view.toolbelt_group(),
                    icon: Icon::Server01,
                    active_icon: None,
                    tooltip_text: crate::t!("workspace-left-panel-ssh-manager"),
                    action: LeftPanelAction::SshManager,
                    render_with_active_state: false,
                    tooltip_keybinding: toolbelt_tooltip_keybinding(&tooltip_keybinding_names, ctx),
                    tooltip_keybinding_names,
                }
            }
            ToolPanelView::ServerFileBrowser => {
                let tooltip_keybinding_names = Vec::new();
                ToolbeltButtonConfig {
                    group: view.toolbelt_group(),
                    icon: Icon::Folder,
                    active_icon: None,
                    tooltip_text: crate::t!("workspace-left-panel-server-file-browser"),
                    action: LeftPanelAction::ServerFileBrowser,
                    render_with_active_state: false,
                    tooltip_keybinding: None,
                    tooltip_keybinding_names,
                }
            }
            ToolPanelView::SkillManager => {
                let tooltip_keybinding_names = vec![LEFT_PANEL_SKILL_MANAGER_BINDING_NAME];
                ToolbeltButtonConfig {
                    group: view.toolbelt_group(),
                    icon: Icon::BookOpen,
                    active_icon: None,
                    tooltip_text: crate::t!("workspace-left-panel-skill-manager"),
                    action: LeftPanelAction::SkillManager,
                    render_with_active_state: false,
                    tooltip_keybinding: toolbelt_tooltip_keybinding(&tooltip_keybinding_names, ctx),
                    tooltip_keybinding_names,
                }
            }
            ToolPanelView::Cockpit => {
                let tooltip_keybinding_names = Vec::new();
                ToolbeltButtonConfig {
                    group: view.toolbelt_group(),
                    icon: Icon::Agent,
                    active_icon: None,
                    tooltip_text: crate::t!("workspace-left-panel-cockpit"),
                    action: LeftPanelAction::Cockpit,
                    render_with_active_state: false,
                    tooltip_keybinding: None,
                    tooltip_keybinding_names,
                }
            }
            ToolPanelView::CockpitAccounts => {
                let tooltip_keybinding_names = Vec::new();
                ToolbeltButtonConfig {
                    group: view.toolbelt_group(),
                    icon: Icon::Users,
                    active_icon: None,
                    tooltip_text: crate::t!("workspace-left-panel-cockpit-accounts"),
                    action: LeftPanelAction::CockpitAccounts,
                    render_with_active_state: false,
                    tooltip_keybinding: None,
                    tooltip_keybinding_names,
                }
            }
        }
    }

    fn get_or_create_global_search_view_for_pane_group(
        &mut self,
        pane_group_id: warpui::EntityId,
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<GlobalSearchView> {
        if let Some(view) = self
            .working_directories_model
            .as_ref(ctx)
            .get_global_search_view(pane_group_id)
        {
            return view;
        }

        let global_search_view = ctx.add_typed_action_view(GlobalSearchView::new);

        ctx.subscribe_to_view(&global_search_view, |me, _, event, ctx| {
            me.handle_global_search_event(event, ctx);
        });

        self.working_directories_model.update(ctx, |model, _ctx| {
            model.store_global_search_view(pane_group_id, global_search_view.clone());
        });

        global_search_view
    }

    fn get_or_create_file_tree_view_for_pane_group(
        &mut self,
        pane_group_id: warpui::EntityId,
        ctx: &mut ViewContext<Self>,
    ) -> ViewHandle<FileTreeView> {
        if let Some(view) = self
            .working_directories_model
            .as_ref(ctx)
            .get_file_tree_view(pane_group_id)
        {
            return view;
        }

        let file_tree_view = ctx.add_typed_action_view(FileTreeView::new);

        #[cfg(feature = "local_fs")]
        ctx.subscribe_to_view(&file_tree_view, |me, _, event, ctx| {
            me.handle_file_tree_event(event, ctx);
        });

        self.working_directories_model.update(ctx, |model, _ctx| {
            model.store_file_tree_view(pane_group_id, file_tree_view.clone());
        });

        file_tree_view
    }

    pub fn active_global_search_view(
        &self,
        app: &AppContext,
    ) -> Option<ViewHandle<GlobalSearchView>> {
        let pane_group_id = self
            .active_pane_group
            .as_ref()
            .and_then(|pane_group| pane_group.upgrade(app))
            .map(|pane_group| pane_group.id())?;
        self.working_directories_model
            .as_ref(app)
            .get_global_search_view(pane_group_id)
    }

    fn active_file_tree_view(&self, app: &AppContext) -> Option<ViewHandle<FileTreeView>> {
        let pane_group_id = self
            .active_pane_group
            .as_ref()
            .and_then(|pane_group| pane_group.upgrade(app))
            .map(|pane_group| pane_group.id())?;
        self.working_directories_model
            .as_ref(app)
            .get_file_tree_view(pane_group_id)
    }

    pub fn set_server_file_browser_root(
        &mut self,
        host_id: HostId,
        path: String,
        session_id: Option<SessionId>,
        session: Option<Arc<Session>>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.server_file_browser_view.update(ctx, |view, ctx| {
            view.set_remote_root(host_id, path, session_id, session, ctx);
        });
    }

    pub fn navigate_server_file_browser(
        &mut self,
        host_id: HostId,
        path: String,
        ctx: &mut ViewContext<Self>,
    ) {
        self.server_file_browser_view.update(ctx, |view, ctx| {
            view.navigate_to_remote_path(host_id, path, ctx);
        });
    }

    pub fn active_view(&self) -> ToolPanelView {
        self.active_view.get()
    }

    pub fn is_warp_drive_active(&self) -> bool {
        self.active_view.get() == ToolPanelView::ZaplexDrive
    }

    pub fn is_file_tree_active(&self) -> bool {
        self.active_view.get() == ToolPanelView::ProjectExplorer
    }

    pub fn warp_drive_view(&self) -> &ViewHandle<DrivePanel> {
        &self.warp_drive_view
    }

    pub(crate) fn auto_expand_active_file_tree_to_most_recent_directory(
        &mut self,
        ctx: &mut ViewContext<Self>,
    ) {
        if let Some(file_tree_view) = self.active_file_tree_view(ctx) {
            file_tree_view.update(ctx, |view, ctx| {
                view.auto_expand_to_most_recent_directory(ctx);
            });
        }
    }

    pub fn restore_active_view_from_snapshot(
        &mut self,
        view: ToolPanelView,
        ctx: &mut ViewContext<Self>,
    ) {
        active_view_state::set(self, view, ctx);
    }

    /// Updates the active pane group ID so we filter events correctly.
    pub fn set_active_pane_group(
        &mut self,
        pane_group: ViewHandle<PaneGroup>,
        working_directories_model: &ModelHandle<WorkingDirectoriesModel>,
        ctx: &mut ViewContext<Self>,
    ) {
        let pane_group_id = pane_group.id();

        let previous_pane_group_id = self
            .active_pane_group
            .as_ref()
            .and_then(|pane_group| pane_group.upgrade(ctx))
            .map(|pane_group| pane_group.id());

        self.active_pane_group = Some(pane_group.downgrade());

        if let Some(previous_pane_group_id) = previous_pane_group_id {
            if previous_pane_group_id != pane_group_id {
                self.deactivate_file_tree_view_for_pane_group(previous_pane_group_id, ctx);
            }
        }

        // Query the current state from the model
        let active_directories: Vec<WorkingDirectory> =
            working_directories_model.read(ctx, |model, _| {
                model
                    .most_recent_directories_for_pane_group(pane_group_id)
                    .map(|dirs| dirs.collect())
                    .unwrap_or_default()
            });
        let has_terminal_session = active_directories
            .iter()
            .any(|dir| dir.terminal_id.is_some());

        // Update GlobalSearchView root directories based on all working directories
        let roots: Vec<PathBuf> = active_directories.iter().map(|d| d.path.clone()).collect();
        let global_search_view =
            self.get_or_create_global_search_view_for_pane_group(pane_group_id, ctx);
        global_search_view.update(ctx, |view, view_ctx| {
            view.set_root_directories(roots, view_ctx);
        });

        let directories: Vec<PathBuf> = active_directories
            .iter()
            .map(|dir| dir.path.clone())
            .collect();
        let directories = deduplicate_by_directory_name(directories);
        let active_file_model = pane_group.as_ref(ctx).active_file_model().clone();

        let file_tree_view = self.get_or_create_file_tree_view_for_pane_group(pane_group_id, ctx);
        let left_panel_open = pane_group.as_ref(ctx).left_panel_open;
        let is_visible = left_panel_open && self.is_file_tree_active();
        file_tree_view.update(ctx, |view, ctx| {
            view.set_root_directories(directories, ctx);
            view.set_has_terminal_session(has_terminal_session, ctx);
            view.set_active_file_model(active_file_model, ctx);
            view.set_is_active(is_visible, ctx);

            if is_visible {
                view.auto_expand_to_most_recent_directory(ctx);
            }
        });

        self.on_left_panel_visibility_changed(left_panel_open, ctx);

        ctx.notify();
    }

    pub fn update_coding_panel_enablement(
        &mut self,
        enablement: CodingPanelEnablementState,
        ctx: &mut ViewContext<Self>,
    ) {
        #[cfg(feature = "local_fs")]
        {
            if let Some(file_tree_view) = self.active_file_tree_view(ctx) {
                file_tree_view.update(ctx, |view, ctx| {
                    view.set_enablement_state(enablement, ctx);
                });
            }
        }

        if let Some(global_search_view) = self.active_global_search_view(ctx) {
            global_search_view.update(ctx, |view, view_ctx| {
                view.set_enablement_state(enablement, view_ctx);
            });
        }
    }

    pub fn focus_active_view_on_entry(&mut self, ctx: &mut ViewContext<Self>) {
        match self.active_view.get() {
            ToolPanelView::ProjectExplorer => {
                if let Some(file_tree_view) = self.active_file_tree_view(ctx) {
                    file_tree_view.update(ctx, |view, ctx| {
                        view.on_left_panel_focused(ctx);
                    });
                    ctx.focus(&file_tree_view);
                }
            }
            ToolPanelView::GlobalSearch { entry_focus } => {
                if let Some(global_search_view) = self.active_global_search_view(ctx) {
                    global_search_view.update(ctx, |view, ctx| {
                        view.on_left_panel_focused(entry_focus, ctx);
                    });
                }

                active_view_state::set(
                    self,
                    ToolPanelView::GlobalSearch {
                        entry_focus: GlobalSearchEntryFocus::Results,
                    },
                    ctx,
                );
            }
            ToolPanelView::ZaplexDrive => {
                ctx.focus(&self.warp_drive_view);
                self.warp_drive_view.update(ctx, |view, ctx| {
                    view.reset_focused_index_in_warp_drive(true, ctx);
                });
            }
            ToolPanelView::ConversationListView => {
                self.conversation_list_view.update(ctx, |view, ctx| {
                    view.on_left_panel_focused(ctx);
                });
            }
            ToolPanelView::SshManager => {
                ctx.focus(&self.ssh_manager_view);
            }
            ToolPanelView::ServerFileBrowser => {
                ctx.focus(&self.server_file_browser_view);
                self.server_file_browser_view.update(ctx, |view, ctx| {
                    view.on_left_panel_focused(ctx);
                });
            }
            ToolPanelView::SkillManager => {
                ctx.focus(&self.skill_manager_view);
            }
            ToolPanelView::Cockpit => {
                ctx.focus(&self.cockpit_view);
            }
            ToolPanelView::CockpitAccounts => {
                ctx.focus(&self.cockpit_accounts_view);
            }
        }
    }

    #[cfg(not(feature = "local_fs"))]
    fn handle_global_search_event(
        &mut self,
        _event: &GlobalSearchViewEvent,
        _ctx: &mut ViewContext<Self>,
    ) {
    }

    #[cfg(feature = "local_fs")]
    fn handle_global_search_event(
        &mut self,
        event: &GlobalSearchViewEvent,
        ctx: &mut ViewContext<Self>,
    ) {
        match event {
            GlobalSearchViewEvent::OpenMatch {
                path,
                line_number,
                column_num,
            } => {
                let line_col = LineAndColumnArg {
                    line_num: *line_number as usize,
                    column_num: *column_num,
                };

                let settings = EditorSettings::as_ref(ctx);
                let target = resolve_file_target_with_editor_choice(
                    path,
                    *settings.open_code_panels_file_editor,
                    *settings.prefer_markdown_viewer,
                    *settings.open_file_layout,
                    None,
                );

                send_telemetry_from_ctx!(
                    TelemetryEvent::CodePanelsFileOpened {
                        entrypoint: CodePanelsFileOpenEntrypoint::GlobalSearch,
                        target: target.clone(),
                    },
                    ctx
                );

                ctx.emit(LeftPanelEvent::OpenFileWithTarget {
                    path: path.clone(),
                    target,
                    line_col: Some(line_col),
                });
            }
        }
    }

    #[cfg(feature = "local_fs")]
    fn handle_file_tree_event(&mut self, event: &FileTreeEvent, ctx: &mut ViewContext<Self>) {
        match event {
            FileTreeEvent::FileRenamed { old_path, new_path } => {
                ctx.emit(LeftPanelEvent::FileTree(pane_group::Event::FileRenamed {
                    old_path: old_path.clone(),
                    new_path: new_path.clone(),
                }));
            }
            FileTreeEvent::FileDeleted { path } => {
                ctx.emit(LeftPanelEvent::FileTree(pane_group::Event::FileDeleted {
                    path: path.clone(),
                }));
            }
            FileTreeEvent::AttachAsContext { path } => {
                ctx.emit(LeftPanelEvent::FileTree(
                    pane_group::Event::AttachPathAsContext { path: path.clone() },
                ));
            }
            FileTreeEvent::OpenFile {
                path,
                target,
                line_col,
            } => {
                ctx.emit(LeftPanelEvent::OpenFileWithTarget {
                    path: path.clone(),
                    target: target.clone(),
                    line_col: *line_col,
                });
            }
            FileTreeEvent::CDToDirectory { path } => {
                ctx.emit(LeftPanelEvent::FileTree(pane_group::Event::CDToDirectory {
                    path: path.clone(),
                }));
            }
            FileTreeEvent::OpenDirectoryInNewTab { path } => {
                ctx.emit(LeftPanelEvent::FileTree(
                    pane_group::Event::OpenDirectoryInNewTab { path: path.clone() },
                ));
            }
            FileTreeEvent::OpenRemoteFile { remote_path } => {
                #[cfg(feature = "local_tty")]
                ctx.emit(LeftPanelEvent::OpenRemoteFile {
                    remote_path: remote_path.clone(),
                });
                #[cfg(not(feature = "local_tty"))]
                let _ = remote_path;
            }
            FileTreeEvent::OpenRemoteImage { remote_path } => {
                #[cfg(feature = "local_tty")]
                ctx.emit(LeftPanelEvent::OpenRemoteImage {
                    remote_path: remote_path.clone(),
                });
                #[cfg(not(feature = "local_tty"))]
                let _ = remote_path;
            }
        }
    }
}

impl Entity for LeftPanelView {
    type Event = LeftPanelEvent;
}

impl LeftPanelView {
    fn close_button(&self, appearance: &Appearance, app: &AppContext) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder().clone();
        let tooltip_keybinding =
            keybinding_name_to_display_string("workspace:toggle_left_panel", app);

        let tooltip = if let Some(keybinding) = tooltip_keybinding {
            ui_builder
                .tool_tip_with_sublabel(crate::t!("workspace-left-panel-close-panel"), keybinding)
                .build()
                .finish()
        } else {
            ui_builder
                .tool_tip(crate::t!("workspace-left-panel-close-panel"))
                .build()
                .finish()
        };

        let icon_color = appearance
            .theme()
            .sub_text_color(appearance.theme().background());
        icon_button_with_color(
            appearance,
            icons::Icon::X,
            false,
            self.close_button_mouse_state.clone(),
            icon_color,
        )
        .with_tooltip(move || tooltip)
        .build()
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(WorkspaceAction::ToggleLeftPanel);
        })
        .with_cursor(Cursor::PointingHand)
        .finish()
    }

    fn update_button_active_states(&mut self) {
        for button in &mut self.toolbelt_buttons {
            button.render_with_active_state = match &button.action {
                LeftPanelAction::ProjectExplorer => {
                    self.active_view.get() == ToolPanelView::ProjectExplorer
                }
                LeftPanelAction::GlobalSearch { .. } => {
                    matches!(self.active_view.get(), ToolPanelView::GlobalSearch { .. })
                }
                LeftPanelAction::ZaplexDrive => {
                    self.active_view.get() == ToolPanelView::ZaplexDrive
                }
                LeftPanelAction::ConversationListView => {
                    self.active_view.get() == ToolPanelView::ConversationListView
                }
                LeftPanelAction::SshManager => self.active_view.get() == ToolPanelView::SshManager,
                LeftPanelAction::ServerFileBrowser => {
                    self.active_view.get() == ToolPanelView::ServerFileBrowser
                }
                LeftPanelAction::SkillManager => {
                    self.active_view.get() == ToolPanelView::SkillManager
                }
                LeftPanelAction::Cockpit => self.active_view.get() == ToolPanelView::Cockpit,
                LeftPanelAction::CockpitAccounts => {
                    self.active_view.get() == ToolPanelView::CockpitAccounts
                }
                LeftPanelAction::ReturnFromSecondaryView => false,
            };
        }
    }

    /// The hairline between two toolbelt groups.
    fn render_group_separator(appearance: &Appearance) -> Box<dyn Element> {
        Container::new(
            ConstrainedBox::new(Empty::new().finish())
                .with_width(1.)
                .with_height(TOOLBELT_SEPARATOR_HEIGHT)
                .finish(),
        )
        .with_background(internal_colors::fg_overlay_3(appearance.theme()))
        .with_horizontal_margin(2.)
        .finish()
    }

    fn render_button(
        button_config: &ToolbeltButtonConfig,
        mouse_state: MouseStateHandle,
        tooltip_text: String,
        appearance: &Appearance,
    ) -> Box<dyn Element> {
        let action = button_config.action.clone();
        let ui_builder = appearance.ui_builder().clone();
        let tooltip_keybinding = button_config.tooltip_keybinding.clone();

        let icon_color = if button_config.render_with_active_state {
            appearance.theme().foreground().into_solid()
        } else {
            appearance
                .theme()
                .sub_text_color(appearance.theme().background())
                .into_solid()
        };

        let tooltip = if let Some(keybinding) = tooltip_keybinding {
            ui_builder
                .tool_tip_with_sublabel(tooltip_text, keybinding)
                .build()
                .finish()
        } else {
            ui_builder.tool_tip(tooltip_text).build().finish()
        };

        let icon = if button_config.render_with_active_state {
            button_config.active_icon.unwrap_or(button_config.icon)
        } else {
            button_config.icon
        };

        icon_button(
            appearance,
            icon,
            button_config.render_with_active_state,
            mouse_state.clone(),
        )
        .with_tooltip(move || tooltip)
        .with_style(UiComponentStyles {
            font_color: Some(icon_color),
            height: Some(24.),
            width: Some(24.),
            padding: Some(Coords::uniform(4.)),
            ..Default::default()
        })
        .with_active_styles(UiComponentStyles {
            font_color: Some(icon_color),
            height: Some(24.),
            width: Some(24.),
            padding: Some(Coords::uniform(4.)),
            background: Some(internal_colors::fg_overlay_3(appearance.theme()).into()),
            ..Default::default()
        })
        .build()
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(action.clone());
        })
        .with_cursor(Cursor::PointingHand)
        .finish()
    }

    /// A small static amber dot on a toolbelt button's corner: the theme's one
    /// attention role, no text and no change to the button's geometry.
    fn with_attention_mark(button: Box<dyn Element>, appearance: &Appearance) -> Box<dyn Element> {
        let diameter = 6.;
        let styles = UiComponentStyles {
            width: Some(diameter),
            height: Some(diameter),
            border_radius: Some(CornerRadius::with_all(Radius::Percentage(50.))),
            background: Some(ElementFill::Solid(attention_coloru(appearance))),
            ..Default::default()
        };
        RedNotificationDot::render_with_offset(button, &styles, (-diameter / 2., diameter / 2.))
    }
}

impl LeftPanelView {
    pub fn handle_action_with_force_open(
        &mut self,
        action: &LeftPanelAction,
        force_open: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        match action {
            LeftPanelAction::ProjectExplorer => {
                active_view_state::set(self, ToolPanelView::ProjectExplorer, ctx);
                if force_open {
                    send_telemetry_from_ctx!(
                        TelemetryEvent::FileTreeToggled {
                            source: FileTreeSource::ForceOpened,
                            is_code_mode_v2: true,
                            cli_agent: None,
                        },
                        ctx
                    );
                } else {
                    send_telemetry_from_ctx!(
                        TelemetryEvent::FileTreeToggled {
                            source: FileTreeSource::LeftPanelToolbelt,
                            is_code_mode_v2: true,
                            cli_agent: None,
                        },
                        ctx
                    );
                }
            }
            LeftPanelAction::GlobalSearch { entry_focus } => {
                let was_active = self.active_view.get()
                    == ToolPanelView::GlobalSearch {
                        entry_focus: *entry_focus,
                    };
                active_view_state::set(
                    self,
                    ToolPanelView::GlobalSearch {
                        entry_focus: *entry_focus,
                    },
                    ctx,
                );
                if !was_active {
                    send_telemetry_from_ctx!(TelemetryEvent::GlobalSearchOpened, ctx);
                }
            }
            LeftPanelAction::ZaplexDrive => {
                active_view_state::set(self, ToolPanelView::ZaplexDrive, ctx);
                if force_open {
                    send_telemetry_from_ctx!(
                        TelemetryEvent::WarpDriveOpened {
                            source: WarpDriveSource::ForceOpened,
                            is_code_mode_v2: true
                        },
                        ctx
                    );
                } else {
                    send_telemetry_from_ctx!(
                        TelemetryEvent::WarpDriveOpened {
                            source: WarpDriveSource::LeftPanelToolbelt,
                            is_code_mode_v2: true
                        },
                        ctx
                    );
                }
            }
            LeftPanelAction::ConversationListView => {
                active_view_state::set(self, ToolPanelView::ConversationListView, ctx);
                send_telemetry_from_ctx!(TelemetryEvent::ConversationListViewOpened, ctx);
            }
            LeftPanelAction::SshManager => {
                active_view_state::set(self, ToolPanelView::SshManager, ctx);
            }
            LeftPanelAction::ServerFileBrowser => {
                active_view_state::set(self, ToolPanelView::ServerFileBrowser, ctx);
            }
            LeftPanelAction::SkillManager => {
                active_view_state::set(self, ToolPanelView::SkillManager, ctx);
            }
            LeftPanelAction::Cockpit => {
                active_view_state::set(self, ToolPanelView::Cockpit, ctx);
            }
            LeftPanelAction::CockpitAccounts => {
                active_view_state::set(self, ToolPanelView::CockpitAccounts, ctx);
            }
            LeftPanelAction::ReturnFromSecondaryView => {
                if let Some(return_target) =
                    secondary_return_target(self.active_view.get(), &self.available_views)
                {
                    active_view_state::set(self, return_target, ctx);
                    self.focus_active_view_on_entry(ctx);
                }
            }
        }
    }

    pub fn on_left_panel_visibility_changed(&self, is_now_open: bool, ctx: &mut ViewContext<Self>) {
        if ToolPanelView::ConversationListView == self.active_view.get() {
            self.on_conversation_list_view_visibility_changed(is_now_open, ctx);
        }

        self.update_active_file_tree_subscription_state(ctx);
    }

    fn deactivate_file_tree_view_for_pane_group(
        &self,
        pane_group_id: warpui::EntityId,
        ctx: &mut ViewContext<Self>,
    ) {
        if let Some(view) = self
            .working_directories_model
            .as_ref(ctx)
            .get_file_tree_view(pane_group_id)
        {
            view.update(ctx, |view, ctx| {
                view.set_is_active(false, ctx);
            });
        }
    }

    fn update_active_file_tree_subscription_state(&self, ctx: &mut ViewContext<Self>) {
        let Some(active_pane_group) = self
            .active_pane_group
            .as_ref()
            .and_then(|pane_group| pane_group.upgrade(ctx))
        else {
            return;
        };

        let is_visible = active_pane_group.as_ref(ctx).left_panel_open
            && self.active_view.get() == ToolPanelView::ProjectExplorer;

        if let Some(file_tree_view) = self
            .working_directories_model
            .as_ref(ctx)
            .get_file_tree_view(active_pane_group.id())
        {
            file_tree_view.update(ctx, |view, ctx| {
                view.set_is_active(is_visible, ctx);
            });
        }
    }

    /// When the conversation list view's visibility changes,
    /// we need to update the conversation and tasks model to reflect the new state
    /// (this information is used to decide whether or not we should poll for new tasks).
    fn on_conversation_list_view_visibility_changed(
        &self,
        is_now_open: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let window_id = ctx.window_id();
        let view_id = self.conversation_list_view.id();
        AgentConversationsModel::handle(ctx).update(ctx, |model, ctx| {
            if is_now_open {
                model.register_view_open(window_id, view_id, ctx);
            } else {
                model.register_view_closed(window_id, view_id, ctx);
            }
        });
    }
}

impl TypedActionView for LeftPanelView {
    type Action = LeftPanelAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        self.handle_action_with_force_open(action, false, ctx);
    }
}

impl View for LeftPanelView {
    fn ui_name() -> &'static str {
        "LeftPanelView"
    }

    fn on_focus(&mut self, focus_ctx: &FocusContext, ctx: &mut ViewContext<Self>) {
        // Focus the active tool panel view on-left-panel-focus.
        if focus_ctx.is_self_focused() {
            match self.active_view.get() {
                ToolPanelView::ProjectExplorer => {
                    if let Some(view) = self.active_file_tree_view(ctx) {
                        ctx.focus(&view);
                    }
                }
                ToolPanelView::GlobalSearch { .. } => {
                    if let Some(view) = self.active_global_search_view(ctx) {
                        ctx.focus(&view);
                    }
                }
                ToolPanelView::ZaplexDrive => ctx.focus(&self.warp_drive_view),
                ToolPanelView::ConversationListView => ctx.focus(&self.conversation_list_view),
                ToolPanelView::SshManager => ctx.focus(&self.ssh_manager_view),
                ToolPanelView::ServerFileBrowser => ctx.focus(&self.server_file_browser_view),
                ToolPanelView::SkillManager => ctx.focus(&self.skill_manager_view),
                ToolPanelView::Cockpit => ctx.focus(&self.cockpit_view),
                ToolPanelView::CockpitAccounts => ctx.focus(&self.cockpit_accounts_view),
            }
        }
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);

        let sessions_attention =
            sessions_entry_shows_attention(self.active_view.get(), self.fleet_waiting > 0);

        // If there is only one button in the toolbelt row,
        // there is no need to show it as it's a bit redundant.
        let toolbelt_button_row = if self.toolbelt_buttons.len() > 1 {
            let groups: Vec<ToolbeltGroup> = self
                .toolbelt_buttons
                .iter()
                .map(|button_config| button_config.group)
                .collect();
            let mut row = Flex::row()
                .with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_spacing(4.0);
            for (button_config, separated) in self
                .toolbelt_buttons
                .iter()
                .zip(toolbelt_separators(&groups))
            {
                if separated {
                    row.add_child(Self::render_group_separator(appearance));
                }
                let mouse_state = self.mouse_state_handles.for_action(&button_config.action);
                let button = if sessions_attention
                    && matches!(button_config.action, LeftPanelAction::Cockpit)
                {
                    // The mark is never colour alone: the tooltip
                    // names how many agents wait.
                    let tooltip = crate::t!(
                        "workspace-left-panel-cockpit-waiting",
                        count = (self.fleet_waiting as i64)
                    );
                    Self::with_attention_mark(
                        Self::render_button(
                            button_config,
                            mouse_state.clone(),
                            tooltip,
                            appearance,
                        ),
                        appearance,
                    )
                } else {
                    Self::render_button(
                        button_config,
                        mouse_state.clone(),
                        button_config.tooltip_text.clone(),
                        appearance,
                    )
                };
                row.add_child(button);
            }
            Some(row.with_main_axis_size(MainAxisSize::Min).finish())
        } else {
            None
        };

        let content_area: Box<dyn Element> = match self.active_view.get() {
            ToolPanelView::ProjectExplorer => {
                if let Some(file_tree_view) = self.active_file_tree_view(app) {
                    Shrinkable::new(
                        1.0,
                        Container::new(ChildView::new(&file_tree_view).finish())
                            .with_padding_left(2.)
                            .with_padding_right(2.)
                            .finish(),
                    )
                    .finish()
                } else {
                    Shrinkable::new(1.0, Container::new(Empty::new().finish()).finish()).finish()
                }
            }
            ToolPanelView::GlobalSearch { .. } => {
                if let Some(global_search_view) = self.active_global_search_view(app) {
                    Shrinkable::new(
                        1.0,
                        Container::new(ChildView::new(&global_search_view).finish()).finish(),
                    )
                    .finish()
                } else {
                    Shrinkable::new(1.0, Container::new(Empty::new().finish()).finish()).finish()
                }
            }
            ToolPanelView::ZaplexDrive => Shrinkable::new(
                1.0,
                Container::new(ChildView::new(&self.warp_drive_view).finish())
                    .with_padding_left(2.)
                    .with_padding_right(2.)
                    .finish(),
            )
            .finish(),
            ToolPanelView::ConversationListView => {
                Shrinkable::new(1.0, ChildView::new(&self.conversation_list_view).finish()).finish()
            }
            ToolPanelView::SshManager => Shrinkable::new(
                1.0,
                Container::new(ChildView::new(&self.ssh_manager_view).finish())
                    .with_padding_left(2.)
                    .with_padding_right(2.)
                    .finish(),
            )
            .finish(),
            ToolPanelView::ServerFileBrowser => Shrinkable::new(
                1.0,
                Container::new(ChildView::new(&self.server_file_browser_view).finish())
                    .with_padding_left(2.)
                    .with_padding_right(2.)
                    .finish(),
            )
            .finish(),
            ToolPanelView::SkillManager => Shrinkable::new(
                1.0,
                Container::new(ChildView::new(&self.skill_manager_view).finish())
                    .with_padding_left(2.)
                    .with_padding_right(2.)
                    .finish(),
            )
            .finish(),
            ToolPanelView::Cockpit => Shrinkable::new(
                1.0,
                Container::new(ChildView::new(&self.cockpit_view).finish())
                    .with_padding_left(2.)
                    .with_padding_right(2.)
                    .finish(),
            )
            .finish(),
            ToolPanelView::CockpitAccounts => Shrinkable::new(
                1.0,
                Container::new(ChildView::new(&self.cockpit_accounts_view).finish())
                    .with_padding_left(2.)
                    .with_padding_right(2.)
                    .finish(),
            )
            .finish(),
        };

        let panel_content = Container::new({
            let column = Flex::column();

            let header_left =
                if secondary_return_target(self.active_view.get(), &self.available_views).is_some()
                {
                    ChildView::new(&self.secondary_back_button).finish()
                } else if let Some(row) = toolbelt_button_row {
                    row
                } else {
                    Flex::row().finish()
                };

            let header_row = Container::new(
                ConstrainedBox::new(
                    Flex::row()
                        .with_main_axis_size(MainAxisSize::Max)
                        .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                        .with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .with_child(Shrinkable::new(1.0, header_left).finish())
                        .with_child(self.close_button(appearance, app))
                        .finish(),
                )
                .with_height(PANE_HEADER_HEIGHT)
                .finish(),
            )
            .with_padding_left(10.)
            .with_padding_right(HEADER_EDGE_PADDING)
            .finish();

            column
                .with_child(header_row)
                .with_child(Shrinkable::new(1.0, content_area).finish())
                .with_main_axis_size(MainAxisSize::Max)
                .finish()
        })
        .finish();

        if warpui::platform::is_mobile_device() {
            return panel_content;
        }

        let drag_side = match self.panel_position {
            super::PanelPosition::Left => DragBarSide::Right,
            super::PanelPosition::Right => DragBarSide::Left,
        };
        Resizable::new(self.resizable_state_handle.clone(), panel_content)
            .with_dragbar_side(drag_side)
            .on_resize(move |ctx, _| {
                ctx.notify();
            })
            .with_bounds_callback(Box::new(move |window_size| {
                let min_width = MIN_SIDEBAR_WIDTH;
                let max_width = window_size.x() * MAX_SIDEBAR_WIDTH_RATIO;
                (min_width, max_width.max(min_width))
            }))
            .finish()
    }
}

fn deduplicate_by_directory_name(directories: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen_paths: HashSet<PathBuf> = HashSet::new();
    directories
        .into_iter()
        .filter(|path| seen_paths.insert(path.clone()))
        .collect()
}

#[cfg(test)]
#[path = "left_panel_tests.rs"]
mod tests;
