use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::{Local, TimeZone};
use pathfinder_geometry::rect::RectF;
use pathfinder_geometry::vector::{vec2f, Vector2F};
use remote_server::client::RemoteServerClient;
use remote_server::proto::{
    create_directory_response, list_directory_response, resolve_path_response,
    run_command_response, safe_file_request, safe_file_response, write_file_chunk_response,
    FileSystemEntryKind, SafeFileBeginUploadBatch, SafeFileCleanupUploadBatch, SafeFileEntryKind,
    SafeFileFlushHandle, SafeFileIdentity, SafeFileInspectHandle, SafeFileMutationState,
    SafeFileOpenExisting, SafeFileReadHandle, SafeFileRename, SafeFileRenameMode, SafeFileRequest,
    SafeFileRetryRecovery, SafeFileUploadEntry, SafeFileWriteHandle,
};
use uuid::Uuid;
use walkdir::WalkDir;
use warp_completer::completer::CommandExitStatus;
use warp_core::{HostId, SessionId};
use warp_util::standardized_path::StandardizedPath;
use warpui::clipboard::ClipboardContent;
use warpui::elements::{
    Border, ChildAnchor, ChildView, Clipped, ConstrainedBox, Container, CornerRadius,
    CrossAxisAlignment, Dismiss, DispatchEventResult, Element, Empty, EventHandler, Flex,
    Hoverable, MainAxisAlignment, MainAxisSize, MouseStateHandle, OffsetPositioning, ParentAnchor,
    ParentElement, ParentOffsetBounds, Radius, SavePosition, ScrollStateHandle, Scrollable,
    ScrollableElement, ScrollbarWidth, Shrinkable, Stack, Text, UniformList, UniformListState,
};
use warpui::modals::{AlertDialogWithCallbacks, ModalButton, ViewModalCallback};
use warpui::platform::{Cursor, FilePickerConfiguration, SaveFilePickerConfiguration};
use warpui::r#async::{SpawnedFutureHandle, Timer};
use warpui::ui_components::components::{Coords, UiComponent, UiComponentStyles};
use warpui::{
    AppContext, BlurContext, Entity, FocusContext, SingletonEntity, TypedActionView, View,
    ViewContext, ViewHandle, WeakViewHandle,
};
use zaplex_remote_session::types::FEATURE_SAFE_FILE_TRANSACTIONS_V1;

use crate::appearance::Appearance;
use crate::code::buffer_location::RemotePath;
use crate::editor::{
    EditorView, Event as EditorEvent, PropagateAndNoOpNavigationKeys,
    PropagateHorizontalNavigationKeys, SingleLineEditorOptions, TextOptions,
};
use crate::menu::{
    Event as MenuEvent, Menu, MenuItem, MenuItemFields, SubMenu,
    DEFAULT_WIDTH as MENU_DEFAULT_WIDTH, MENU_ITEM_VERTICAL_PADDING, SUBMENU_OVERLAP,
};
use crate::remote_server::manager::RemoteServerManager;
use crate::terminal::model::session::{ExecuteCommandOptions, Session};
use crate::ui_components::icons::Icon;
use crate::ui_components::item_highlight::ItemHighlightState;

const TOOLBAR_BUTTON_SIZE: f32 = 26.0;
const TOOLBAR_ICON_SIZE: f32 = 14.0;
const ITEM_ICON_SIZE: f32 = 14.0;
const ITEM_PADDING_VERTICAL: f32 = 5.0;
const ITEM_PADDING_HORIZONTAL: f32 = 8.0;

/// Row and menu text follow the UI font setting like the other sidebar views.
fn item_font_size(appearance: &crate::appearance::Appearance) -> f32 {
    appearance.ui_font_subheading()
}
const ITEM_ICON_TEXT_SPACING: f32 = 8.0;
const PANEL_HORIZONTAL_PADDING: f32 = 8.0;
const INPUT_HEIGHT: f32 = 30.0;
const CONTEXT_MENU_POSITION_ID: &str = "server_file_browser_panel_root";
const CONTEXT_MENU_WIDTH: f32 = MENU_DEFAULT_WIDTH;
const UPLOAD_PROGRESS_PANEL_POSITION: &str = "server_file_browser_upload_panel_anchor";
const TRANSFER_CHUNK_BYTES: u64 = 1024 * 1024;
const UPLOAD_PROGRESS_POLL_MS: u64 = 100;
const UPLOAD_PROGRESS_PANEL_TOP_OFFSET: f32 = 46.0;
const UPLOAD_PROGRESS_PANEL_MAX_HEIGHT: f32 = 240.0;
const UPLOAD_STAGING_DIR_NAME: &str = ".zap-upload-staging";

#[derive(Clone, Debug)]
pub enum ServerFileBrowserAction {
    Refresh,
    JumpToPath,
    ClickEntry(usize),
    OpenEntry(usize),
    ToggleDirectory(String),
    SelectPreviousItem,
    SelectNextItem,
    ExpandSelectedItem,
    CollapseSelectedItem,
    ExecuteSelectedItem,
    OpenContextMenu { index: usize, position: Vector2F },
    DismissContextMenu,
    CopyPath(String),
    CopyName(String),
    CdToTerminal(String),
    Download(String),
    UploadFiles(String),
    UploadFolder(String),
    CreateFile(String),
    CreateFolder(String),
    RenameEntry(usize),
    DeleteEntry(usize),
    CommitRename,
    CancelRename,
    DismissRenameEditor,
    ToggleUploadProgressPanel,
    DismissUploadProgressPanel,
    ClearCompletedUploads,
}

#[derive(Clone, Debug)]
pub enum ServerFileBrowserEvent {
    OpenRemoteFile { remote_path: RemotePath },
    CdToDirectory { path: String },
}

#[derive(Clone, Debug)]
struct ServerFileBrowserEntry {
    name: String,
    path: String,
    kind: FileSystemEntryKind,
    size_bytes: Option<u64>,
    modified_epoch_millis: Option<u64>,
    depth: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UploadConflictPolicy {
    Proceed,
    SkipExisting,
    OverwriteAll,
}

#[derive(Clone, Debug)]
struct UploadConflict {
    path: String,
    display_name: String,
    kind: FileSystemEntryKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UploadBatchPhase {
    Uploading,
    Verifying,
    Promoting,
}

#[derive(Clone, Debug)]
enum UploadTaskStatus {
    Pending,
    Uploading,
    Completed,
    Failed(String),
    Skipped,
}

struct ServerFileUploadTask {
    local_path: PathBuf,
    file_name: String,
    final_remote_path: String,
    staging_remote_path: String,
    total_bytes: u64,
    uploaded_bytes: Arc<AtomicU64>,
    status: UploadTaskStatus,
}

struct ServerFileUploadBatch {
    staging_root: String,
    staging_batch_handle: Option<Arc<SafeRemoteUploadBatchHandle>>,
    staging_handles: HashMap<String, Arc<SafeRemoteFileHandle>>,
    remote_directory: String,
    conflict_policy: UploadConflictPolicy,
    directory_roots: Vec<String>,
    phase: UploadBatchPhase,
    tasks: Vec<ServerFileUploadTask>,
    next_task_index: usize,
}

#[derive(Clone, Debug)]
enum DownloadTaskStatus {
    Pending,
    Downloading,
    Completed,
    Overwritten,
    Skipped,
    Failed(String),
}

#[derive(Clone, Debug)]
enum DownloadConflictPolicy {
    NoReplace,
    Overwrite(LocalDownloadTargetIdentity),
}

struct ServerFileDownloadTask {
    remote_path: String,
    local_path: PathBuf,
    file_name: String,
    total_bytes: u64,
    downloaded_bytes: Arc<AtomicU64>,
    conflict_policy: DownloadConflictPolicy,
    status: DownloadTaskStatus,
}

struct ServerFileDownloadBatch {
    client: Arc<RemoteServerClient>,
    tasks: Vec<ServerFileDownloadTask>,
    next_task_index: usize,
}

#[derive(Clone)]
struct PendingDownloadFile {
    remote_path: String,
    local_path: PathBuf,
    display_name: String,
    total_bytes: u64,
}

#[derive(Clone, Default)]
struct PendingDownloadPlan {
    files: Vec<PendingDownloadFile>,
    directories: Vec<PathBuf>,
}

#[derive(Clone, Debug)]
struct DownloadConflict {
    local_path: PathBuf,
    display_name: String,
    identity: LocalDownloadTargetIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LocalDownloadTargetIdentity {
    kind: LocalDownloadTargetKind,
    length: u64,
    modified: Option<std::time::SystemTime>,
    #[cfg(unix)]
    device: u64,
    #[cfg(unix)]
    inode: u64,
    #[cfg(windows)]
    volume_serial_number: Option<u32>,
    #[cfg(windows)]
    file_index: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LocalDownloadTargetKind {
    File,
    Directory,
    Symlink,
    Other,
}

#[derive(Clone)]
struct PendingUploadFile {
    local_path: PathBuf,
    final_remote_path: String,
    /// Shown in the upload progress panel (includes folder-relative path for directory uploads).
    display_name: String,
    total_bytes: u64,
}

#[derive(Clone, Debug)]
struct PendingPromotion {
    staging_path: String,
    final_path: String,
    kind: SafeFileEntryKind,
    expected_size: Option<u64>,
}

struct PendingUploadStart {
    client: Arc<RemoteServerClient>,
    remote_directory: String,
    pending_files: Vec<PendingUploadFile>,
    directory_roots: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NewRemoteEntryKind {
    File,
    Directory,
}

pub struct ServerFileBrowserView {
    host_id: Option<HostId>,
    session_id: Option<SessionId>,
    /// Fallback session for executing remote commands when the
    /// remote server daemon is not yet installed / connected.
    session: Option<Arc<Session>>,
    current_path: String,
    path_editor: ViewHandle<EditorView>,
    rename_editor: ViewHandle<EditorView>,
    pending_rename_index: Option<usize>,
    pending_rename_path_after_reload: Option<String>,
    entries: Vec<ServerFileBrowserEntry>,
    expanded_directories: HashSet<String>,
    loaded_directories: HashMap<String, Vec<ServerFileBrowserEntry>>,
    selected_index: Option<usize>,
    list_state: UniformListState,
    scroll_state: ScrollStateHandle,
    loading: bool,
    status: Option<String>,
    refresh_button: MouseStateHandle,
    upload_file_button: MouseStateHandle,
    upload_folder_button: MouseStateHandle,
    row_states: HashMap<String, MouseStateHandle>,
    context_menu: ViewHandle<Menu<ServerFileBrowserAction>>,
    context_menu_position: Option<Vector2F>,
    upload_batches: Vec<ServerFileUploadBatch>,
    active_upload_batch_index: Option<usize>,
    /// Only one upload pipeline (staging + upload + promote) runs at a time.
    upload_pipeline_claimed: bool,
    pending_upload_starts: VecDeque<PendingUploadStart>,
    upload_progress_panel_open: bool,
    upload_progress_button: MouseStateHandle,
    clear_completed_uploads_button: MouseStateHandle,
    download_batches: Vec<ServerFileDownloadBatch>,
    active_download_batch_index: Option<usize>,
    transfer_progress_poll_handle: Option<SpawnedFutureHandle>,
    view_handle: WeakViewHandle<Self>,
}

impl ServerFileBrowserView {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let context_menu = ctx.add_typed_action_view(|_| {
            Menu::new()
                .prevent_interaction_with_other_elements()
                .with_drop_shadow()
                .with_width(CONTEXT_MENU_WIDTH)
                .with_safe_triangle()
                .with_ignore_hover_when_covered()
        });
        ctx.subscribe_to_view(&context_menu, |me, _, event, ctx| {
            me.handle_menu_event(event, ctx);
        });

        let path_editor = ctx.add_typed_action_view(|ctx| {
            let appearance = crate::appearance::Appearance::as_ref(ctx);
            let mut editor = EditorView::single_line(
                SingleLineEditorOptions {
                    text: TextOptions::ui_text(Some(item_font_size(appearance)), appearance),
                    select_all_on_focus: true,
                    clear_selections_on_blur: true,
                    propagate_and_no_op_vertical_navigation_keys:
                        PropagateAndNoOpNavigationKeys::Always,
                    propagate_horizontal_navigation_keys: PropagateHorizontalNavigationKeys::Always,
                    ..Default::default()
                },
                ctx,
            );
            editor.set_placeholder_text(crate::t!("server-file-browser-path-placeholder"), ctx);
            editor
        });

        ctx.subscribe_to_view(&path_editor, |me, _, event, ctx| match event {
            EditorEvent::Enter => me.jump_to_editor_path(ctx),
            EditorEvent::Escape => me.sync_editor_to_current_path(ctx),
            _ => {}
        });

        let rename_editor = ctx.add_typed_action_view(|ctx| {
            let appearance = crate::appearance::Appearance::as_ref(ctx);
            let mut editor = EditorView::single_line(
                SingleLineEditorOptions {
                    text: TextOptions::ui_text(Some(item_font_size(appearance)), appearance),
                    select_all_on_focus: true,
                    clear_selections_on_blur: false,
                    propagate_and_no_op_vertical_navigation_keys:
                        PropagateAndNoOpNavigationKeys::Always,
                    propagate_horizontal_navigation_keys: PropagateHorizontalNavigationKeys::Always,
                    ..Default::default()
                },
                ctx,
            );
            editor.set_placeholder_text(crate::t!("server-file-browser-menu-rename"), ctx);
            editor
        });

        ctx.subscribe_to_view(&rename_editor, |me, _, event, ctx| match event {
            EditorEvent::Enter => me.commit_rename(ctx),
            EditorEvent::Escape => me.cancel_rename(ctx),
            EditorEvent::Blurred => me.commit_rename(ctx),
            _ => {}
        });

        Self {
            host_id: None,
            session_id: None,
            session: None,
            current_path: String::new(),
            path_editor,
            rename_editor,
            pending_rename_index: None,
            pending_rename_path_after_reload: None,
            entries: Vec::new(),
            expanded_directories: HashSet::new(),
            loaded_directories: HashMap::new(),
            selected_index: None,
            list_state: UniformListState::new(),
            scroll_state: ScrollStateHandle::default(),
            loading: false,
            status: Some(crate::t!("server-file-browser-empty")),
            refresh_button: Default::default(),
            upload_file_button: Default::default(),
            upload_folder_button: Default::default(),
            row_states: HashMap::new(),
            context_menu,
            context_menu_position: None,
            upload_batches: Vec::new(),
            active_upload_batch_index: None,
            upload_pipeline_claimed: false,
            pending_upload_starts: VecDeque::new(),
            upload_progress_panel_open: false,
            upload_progress_button: Default::default(),
            clear_completed_uploads_button: Default::default(),
            download_batches: Vec::new(),
            active_download_batch_index: None,
            transfer_progress_poll_handle: None,
            view_handle: ctx.handle(),
        }
    }

    /// Updates host/path after remote navigation (e.g. terminal `cd`) without
    /// clearing the bound SSH session.
    pub fn navigate_to_remote_path(
        &mut self,
        host_id: HostId,
        path: String,
        ctx: &mut ViewContext<Self>,
    ) {
        let should_load = self.host_id.as_ref() != Some(&host_id) || self.current_path != path;
        self.host_id = Some(host_id);
        if should_load {
            self.current_path = path;
            self.sync_editor_to_current_path(ctx);
            self.load_current_directory(ctx);
        }
    }

    pub fn set_remote_root(
        &mut self,
        host_id: HostId,
        path: String,
        session_id: Option<SessionId>,
        session: Option<Arc<Session>>,
        ctx: &mut ViewContext<Self>,
    ) {
        let session_changed = match (&self.session, &session) {
            (Some(a), Some(b)) => !Arc::ptr_eq(a, b),
            (None, None) => false,
            _ => true,
        };
        let session_id_changed = self.session_id != session_id;
        let host_changed = self.host_id.as_ref() != Some(&host_id);
        let should_load =
            host_changed || self.current_path != path || session_changed || session_id_changed;
        // When host or session switches, the old progress poll is unrelated to the new connection;
        // stop it first to avoid spurious timer callbacks. If new upload/download tasks are created
        // during subsequent loading, `schedule_progress_poll` will be restarted.
        if host_changed || session_changed || session_id_changed {
            self.stop_progress_poll();
        }
        self.host_id = Some(host_id);
        self.session_id = session_id;
        self.session = session;
        if should_load {
            self.current_path = path;
            self.sync_editor_to_current_path(ctx);
            self.load_current_directory(ctx);
        }
    }

    pub fn on_left_panel_focused(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.focus_self();
        if self.selected_index.is_none() && !self.entries.is_empty() {
            self.selected_index = Some(0);
        }
        if self.is_remote_unavailable(&*ctx) {
            if !self.entries.is_empty() {
                self.set_listing_error(crate::t!("server-file-browser-connection-lost"), ctx);
            } else {
                self.status = Some(crate::t!("server-file-browser-connection-lost"));
                ctx.notify();
            }
        } else if self.entries.is_empty()
            && self.status.is_some()
            && self.client(&*ctx).is_some()
            && !self.loading
        {
            self.status = None;
            self.load_current_directory(ctx);
        }
        ctx.notify();
    }

    fn sync_editor_to_current_path(&mut self, ctx: &mut ViewContext<Self>) {
        self.path_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(&self.current_path, ctx);
        });
    }

    fn jump_to_editor_path(&mut self, ctx: &mut ViewContext<Self>) {
        let path = self
            .path_editor
            .as_ref(ctx)
            .buffer_text(ctx)
            .trim()
            .to_string();
        if path.is_empty() {
            return;
        }
        self.resolve_and_open(path, ctx);
    }

    fn client(&self, ctx: &AppContext) -> Option<Arc<RemoteServerClient>> {
        let host_id = self.host_id.as_ref()?;
        RemoteServerManager::as_ref(ctx)
            .client_for_host(host_id)
            .cloned()
    }

    fn transfer_client(&self, ctx: &AppContext) -> Result<Arc<RemoteServerClient>, String> {
        let session_id = self
            .session_id
            .ok_or_else(|| crate::t!("server-file-browser-transfer-safe-file-required"))?;
        let manager = RemoteServerManager::as_ref(ctx);
        if !manager.session_supports_feature(session_id, FEATURE_SAFE_FILE_TRANSACTIONS_V1) {
            return Err(crate::t!("server-file-browser-transfer-safe-file-required"));
        }
        manager
            .client_for_session(session_id)
            .cloned()
            .ok_or_else(|| crate::t!("server-file-browser-no-session"))
    }

    fn remote_session_id(&self, ctx: &AppContext) -> Option<SessionId> {
        let manager = RemoteServerManager::as_ref(ctx);
        bound_remote_session_id(self.session_id, |session_id| {
            manager.client_for_session(session_id).is_some()
        })
    }

    fn set_error(&mut self, message: impl Into<String>, ctx: &mut ViewContext<Self>) {
        let message = message.into();
        if Self::is_session_unavailable_error(&message) {
            self.set_listing_error(message, ctx);
            return;
        }
        self.loading = false;
        self.status = Some(message);
        ctx.notify();
    }

    fn is_session_unavailable_error(error: &str) -> bool {
        Self::is_remote_connection_error(error)
            || error == crate::t!("server-file-browser-no-session")
            || error == crate::t!("server-file-browser-connection-lost")
            || error == crate::t!("server-file-browser-delete-requires-session")
            || error == crate::t!("server-file-browser-rename-requires-session")
            || error == crate::t!("server-file-browser-create-requires-session")
    }

    fn apply_operation_error(&mut self, error: String, ctx: &mut ViewContext<Self>) {
        if Self::is_session_unavailable_error(&error) {
            self.set_listing_error(error, ctx);
            return;
        }
        self.loading = false;
        self.status = Some(crate::t!(
            "server-file-browser-operation-failed",
            error = error
        ));
        ctx.notify();
    }

    fn clear_listing_state(&mut self, ctx: &mut ViewContext<Self>) {
        self.reset_tree_state();
        self.entries.clear();
        self.pending_rename_index = None;
        self.pending_rename_path_after_reload = None;
        self.dismiss_context_menu(ctx);
    }

    fn set_listing_error(&mut self, message: impl Into<String>, ctx: &mut ViewContext<Self>) {
        self.loading = false;
        self.clear_listing_state(ctx);
        let message = message.into();
        if Self::is_remote_connection_error(&message) {
            self.session = None;
            self.session_id = None;
            self.status = Some(crate::t!("server-file-browser-connection-lost"));
        } else {
            self.status = Some(message);
        }
        ctx.notify();
    }

    fn is_remote_connection_error(error: &str) -> bool {
        error.contains("Connection was dropped")
            || error.contains("channel closed")
            || error.contains("Response channel closed")
            || error.contains("connection reset")
            || error.contains("broken pipe")
    }

    fn is_remote_unavailable(&self, app: &AppContext) -> bool {
        self.host_id.is_some() && self.client(app).is_none() && self.session.is_none()
    }

    fn load_current_directory(&mut self, ctx: &mut ViewContext<Self>) {
        self.reload_directory(ctx, true);
    }

    /// Reloads the current directory listing. When `reset_tree` is false, keeps
    /// expanded folders and scroll position (used after upload/rename/delete).
    fn reload_directory(&mut self, ctx: &mut ViewContext<Self>, reset_tree: bool) {
        let path = if self.current_path.is_empty() {
            "~".to_string()
        } else {
            self.current_path.clone()
        };

        let expanded_directories = if reset_tree {
            HashSet::new()
        } else {
            self.expanded_directories.clone()
        };
        let depth_by_path: HashMap<String, usize> = expanded_directories
            .iter()
            .map(|directory_path| {
                (
                    directory_path.clone(),
                    self.depth_for_directory(directory_path),
                )
            })
            .collect();
        let selected_path = self
            .selected_index
            .and_then(|index| self.entries.get(index))
            .map(|entry| entry.path.clone());

        if let Some(client) = self.client(ctx) {
            self.loading = true;
            if reset_tree {
                self.status = None;
            }
            ctx.notify();
            ctx.spawn(
                async move {
                    reload_directory_tree(
                        DirectoryListingSource::Client(client),
                        path,
                        expanded_directories,
                        depth_by_path,
                    )
                    .await
                },
                move |me, result, ctx| {
                    me.finish_directory_reload(result, selected_path, reset_tree, ctx);
                },
            );
        } else if let Some(session) = self.session.clone() {
            self.loading = true;
            if reset_tree {
                self.status = None;
            }
            ctx.notify();
            ctx.spawn(
                async move {
                    reload_directory_tree(
                        DirectoryListingSource::Session(session),
                        path,
                        expanded_directories,
                        depth_by_path,
                    )
                    .await
                },
                move |me, result, ctx| {
                    me.finish_directory_reload(result, selected_path, reset_tree, ctx);
                },
            );
        } else {
            self.set_listing_error(crate::t!("server-file-browser-no-session"), ctx);
        }
    }

    fn refresh_directory_tree(&mut self, ctx: &mut ViewContext<Self>) {
        self.reload_directory(ctx, false);
    }

    fn depth_for_directory(&self, path: &str) -> usize {
        if self.directory_listing_matches_current(path) {
            return 0;
        }
        self.entries
            .iter()
            .find(|entry| entry.path == path)
            .map(|entry| entry.depth + 1)
            .unwrap_or(1)
    }

    fn finish_directory_reload(
        &mut self,
        result: Result<DirectoryTreeReload, String>,
        selected_path: Option<String>,
        reset_tree: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        self.loading = false;
        match result {
            Ok(reloaded) => {
                self.current_path = reloaded.current_path;
                self.sync_editor_to_current_path(ctx);
                if reset_tree {
                    self.reset_tree_state();
                } else {
                    self.expanded_directories = reloaded.expanded_directories;
                }
                self.entries = reloaded.root_entries;
                self.loaded_directories = reloaded.loaded_directories;
                self.rebuild_entries();
                self.selected_index = selected_index_after_rebuild(
                    &self.entries,
                    selected_path.as_deref(),
                    self.selected_index,
                );
                self.sync_row_states();
                if let Some(path) = self.pending_rename_path_after_reload.take() {
                    if let Some(index) = self.entries.iter().position(|entry| entry.path == path) {
                        self.start_rename(index, ctx);
                    }
                }
            }
            Err(error) => {
                self.pending_rename_path_after_reload = None;
                self.set_listing_error(error, ctx);
                return;
            }
        }
        ctx.notify();
    }

    fn resolve_and_open(&mut self, path: String, ctx: &mut ViewContext<Self>) {
        let host_id = self.host_id.clone();
        let path_for_spawn = path.clone();

        if let Some(client) = self.client(ctx) {
            self.loading = true;
            self.status = None;
            ctx.notify();
            ctx.spawn(
                async move { resolve_path(client, path_for_spawn).await },
                move |me, result, ctx| {
                    me.finish_resolve_and_open(result, host_id, ctx);
                },
            );
        } else if let Some(session) = self.session.clone() {
            self.loading = true;
            self.status = None;
            ctx.notify();
            ctx.spawn(
                async move { resolve_path_via_session(session, path_for_spawn).await },
                move |me, result, ctx| {
                    me.finish_resolve_and_open(result, host_id, ctx);
                },
            );
        } else {
            self.set_error(crate::t!("server-file-browser-no-session"), ctx);
        }
    }

    fn finish_resolve_and_open(
        &mut self,
        result: Result<ResolvedRemotePath, String>,
        host_id: Option<HostId>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.loading = false;
        match result {
            Ok(resolved) if resolved.kind == FileSystemEntryKind::Directory => {
                self.current_path = resolved.canonical_path;
                self.sync_editor_to_current_path(ctx);
                self.load_current_directory(ctx);
            }
            Ok(resolved) if resolved.kind == FileSystemEntryKind::File => {
                if let (Some(host_id), Ok(path)) = (
                    host_id.clone(),
                    StandardizedPath::try_new(&resolved.canonical_path),
                ) {
                    ctx.emit(ServerFileBrowserEvent::OpenRemoteFile {
                        remote_path: RemotePath::new(host_id, path),
                    });
                }
                if let Some(parent) = remote_parent(&resolved.canonical_path) {
                    self.current_path = parent;
                    self.sync_editor_to_current_path(ctx);
                    self.load_current_directory(ctx);
                }
            }
            Ok(_) => {
                self.status = Some(crate::t!("server-file-browser-unsupported-path"));
            }
            Err(error) => {
                if Self::is_remote_connection_error(&error) {
                    self.set_listing_error(error, ctx);
                    return;
                }
                self.status = Some(error);
            }
        }
        ctx.notify();
    }

    fn reset_tree_state(&mut self) {
        self.expanded_directories.clear();
        self.loaded_directories.clear();
        self.selected_index = None;
        self.list_state = UniformListState::new();
        self.scroll_state = ScrollStateHandle::default();
        self.context_menu_position = None;
        self.row_states.clear();
    }

    fn sync_row_states(&mut self) {
        let active_paths: HashSet<String> = self
            .entries
            .iter()
            .map(|entry| entry.path.clone())
            .collect();
        for path in &active_paths {
            self.row_states.entry(path.clone()).or_default();
        }
        self.row_states
            .retain(|path, _| active_paths.contains(path));
    }

    fn toggle_directory(&mut self, path: String, ctx: &mut ViewContext<Self>) {
        if self.expanded_directories.remove(&path) {
            self.rebuild_entries();
            ctx.notify();
            return;
        }

        let child_depth = self
            .entries
            .iter()
            .find(|entry| entry.path == path)
            .map(|entry| entry.depth + 1)
            .unwrap_or(1);
        self.expanded_directories.insert(path.clone());
        if self.loaded_directories.contains_key(&path) {
            self.rebuild_entries();
            ctx.notify();
            return;
        }

        let path_for_spawn = path.clone();
        if let Some(client) = self.client(ctx) {
            self.loading = true;
            ctx.notify();
            ctx.spawn(
                async move { list_directory(client, path_for_spawn).await },
                move |me, result, ctx| {
                    me.loading = false;
                    match result {
                        Ok((path, entries)) => {
                            let entries = entries_with_depth(entries, child_depth);
                            me.loaded_directories.insert(path, entries);
                            me.rebuild_entries();
                        }
                        Err(error) => {
                            if ServerFileBrowserView::is_remote_connection_error(&error) {
                                me.set_listing_error(error, ctx);
                                return;
                            }
                            me.status = Some(error);
                        }
                    }
                    ctx.notify();
                },
            );
        } else if let Some(session) = self.session.clone() {
            self.loading = true;
            ctx.notify();
            ctx.spawn(
                async move { list_directory_via_session(session, path_for_spawn).await },
                move |me, result, ctx| {
                    me.loading = false;
                    match result {
                        Ok((path, entries)) => {
                            let entries = entries_with_depth(entries, child_depth);
                            me.loaded_directories.insert(path, entries);
                            me.rebuild_entries();
                        }
                        Err(error) => {
                            if ServerFileBrowserView::is_remote_connection_error(&error) {
                                me.set_listing_error(error, ctx);
                                return;
                            }
                            me.status = Some(error);
                        }
                    }
                    ctx.notify();
                },
            );
        } else {
            self.set_listing_error(crate::t!("server-file-browser-no-session"), ctx);
        }
    }

    fn rebuild_entries(&mut self) {
        let selected_path = self
            .selected_index
            .and_then(|index| self.entries.get(index))
            .map(|entry| entry.path.clone());
        let roots = self
            .entries
            .iter()
            .filter(|entry| entry.depth == 0)
            .cloned()
            .collect();
        self.entries =
            rebuild_entries_from(roots, &self.expanded_directories, &self.loaded_directories);
        self.selected_index = selected_index_after_rebuild(
            &self.entries,
            selected_path.as_deref(),
            self.selected_index,
        );
        self.sync_row_states();
    }

    fn select_index(&mut self, index: usize, ctx: &mut ViewContext<Self>) {
        if index < self.entries.len() {
            self.selected_index = Some(index);
            ctx.notify();
        }
    }

    fn click_entry(&mut self, index: usize, ctx: &mut ViewContext<Self>) {
        if self.pending_rename_index.is_some() {
            self.commit_rename(ctx);
        }
        let Some(entry) = self.entries.get(index).cloned() else {
            return;
        };
        self.selected_index = Some(index);
        if entry.kind == FileSystemEntryKind::Directory {
            self.toggle_directory(entry.path, ctx);
        } else {
            ctx.notify();
        }
    }

    fn open_index(&mut self, index: usize, ctx: &mut ViewContext<Self>) {
        let Some(entry) = self.entries.get(index).cloned() else {
            return;
        };
        self.selected_index = Some(index);
        match entry.kind {
            FileSystemEntryKind::Directory => self.toggle_directory(entry.path, ctx),
            FileSystemEntryKind::File => {
                if let (Some(host_id), Ok(path)) = (
                    self.host_id.clone(),
                    StandardizedPath::try_new(entry.path.as_str()),
                ) {
                    ctx.emit(ServerFileBrowserEvent::OpenRemoteFile {
                        remote_path: RemotePath::new(host_id, path),
                    });
                }
                ctx.notify();
            }
            FileSystemEntryKind::Symlink
            | FileSystemEntryKind::Other
            | FileSystemEntryKind::Unspecified => {
                self.resolve_and_open(entry.path, ctx);
            }
        }
    }

    fn open_context_menu(&mut self, index: usize, position: Vector2F, ctx: &mut ViewContext<Self>) {
        let Some(entry) = self.entries.get(index).cloned() else {
            return;
        };
        self.selected_index = Some(index);
        self.context_menu_position = Some(position);
        let menu_items = self.context_menu_items(index, &entry, ctx);
        let menu_origin = ctx
            .element_position_by_id(CONTEXT_MENU_POSITION_ID)
            .map(|bounds| bounds.origin() + position);
        self.context_menu.update(ctx, move |menu, menu_ctx| {
            menu.set_origin(menu_origin);
            menu.set_items(menu_items, menu_ctx);
            menu_ctx.notify();
        });
        ctx.focus(&self.context_menu);
        ctx.notify();
    }

    fn dismiss_context_menu(&mut self, ctx: &mut ViewContext<Self>) {
        let mut empty_items: Vec<MenuItem<ServerFileBrowserAction>> = Vec::new();
        clear_context_menu_state(&mut self.context_menu_position, &mut empty_items);
        self.context_menu.update(ctx, |menu, ctx| {
            menu.set_safe_zone_target(None);
            menu.set_submenu_being_shown_for_item_index(None);
            menu.set_items(Vec::new(), ctx);
        });
        ctx.notify();
    }

    fn handle_menu_event(&mut self, event: &MenuEvent, ctx: &mut ViewContext<Self>) {
        match event {
            MenuEvent::ItemHovered | MenuEvent::ItemSelected => {
                self.update_context_menu_safe_triangle(ctx);
            }
            MenuEvent::Close { .. } => {
                let mut empty_items: Vec<MenuItem<ServerFileBrowserAction>> = Vec::new();
                clear_context_menu_state(&mut self.context_menu_position, &mut empty_items);
                self.context_menu.update(ctx, |menu, _| {
                    menu.set_safe_zone_target(None);
                    menu.set_submenu_being_shown_for_item_index(None);
                });
            }
        }
        ctx.notify();
    }

    fn update_context_menu_safe_triangle(&mut self, ctx: &mut ViewContext<Self>) {
        let window_id = ctx.window_id();
        let submenu_parent = self.context_menu.read(ctx, |menu, _| {
            let index = menu.selected_index()?;
            match menu.items().get(index)? {
                MenuItem::Submenu { .. } => Some((index, menu.submenu_row_save_position_id(index))),
                MenuItem::Item(_) => None,
                MenuItem::Separator => None,
                MenuItem::ItemsRow { .. } => None,
                MenuItem::Header { .. } => None,
            }
        });

        let Some((parent_index, anchor_id)) = submenu_parent else {
            self.context_menu.update(ctx, |menu, _| {
                menu.set_safe_zone_target(None);
                menu.set_submenu_being_shown_for_item_index(None);
            });
            return;
        };

        let font_size = item_font_size(crate::appearance::Appearance::as_ref(ctx));
        let submenu_height = self.context_menu.read(ctx, |menu, _| {
            let MenuItem::Submenu { menu: submenu, .. } = menu.items().get(parent_index)? else {
                return None;
            };
            let row_count = submenu
                .items()
                .iter()
                .filter(|item| matches!(item, MenuItem::Item(_)))
                .count();
            let row_height = MENU_ITEM_VERTICAL_PADDING * 2.0 + font_size;
            Some(row_count as f32 * row_height + 18.0)
        });
        let submenu_rect = ctx
            .element_position_by_id_at_last_frame(window_id, &anchor_id)
            .map(|anchor_rect| {
                let height = submenu_height
                    .unwrap_or(anchor_rect.height())
                    .max(anchor_rect.height());
                RectF::new(
                    vec2f(anchor_rect.max_x() - SUBMENU_OVERLAP, anchor_rect.min_y()),
                    vec2f(CONTEXT_MENU_WIDTH + SUBMENU_OVERLAP, height),
                )
            });
        self.context_menu.update(ctx, |menu, _| {
            menu.set_safe_zone_target(submenu_rect);
            menu.set_submenu_being_shown_for_item_index(Some(parent_index));
        });
    }

    fn copy_path(&mut self, path: String, ctx: &mut ViewContext<Self>) {
        ctx.clipboard()
            .write(ClipboardContent::plain_text(path.clone()));
        self.status = Some(crate::t!("server-file-browser-copied-path"));
        self.dismiss_context_menu(ctx);
    }

    fn copy_name(&mut self, name: String, ctx: &mut ViewContext<Self>) {
        ctx.clipboard()
            .write(ClipboardContent::plain_text(name.clone()));
        self.status = Some(crate::t!("server-file-browser-copied-name"));
        self.dismiss_context_menu(ctx);
    }

    fn select_previous_item(&mut self, ctx: &mut ViewContext<Self>) {
        self.selected_index = previous_index(self.selected_index, self.entries.len());
        ctx.notify();
    }

    fn select_next_item(&mut self, ctx: &mut ViewContext<Self>) {
        self.selected_index = next_index(self.selected_index, self.entries.len());
        ctx.notify();
    }

    fn expand_selected_item(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(entry) = self
            .selected_index
            .and_then(|index| self.entries.get(index))
            .cloned()
        else {
            return;
        };
        if entry.kind == FileSystemEntryKind::Directory
            && !self.expanded_directories.contains(&entry.path)
        {
            self.toggle_directory(entry.path, ctx);
        }
    }

    fn collapse_selected_item(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(entry) = self
            .selected_index
            .and_then(|index| self.entries.get(index))
            .cloned()
        else {
            return;
        };
        if entry.kind == FileSystemEntryKind::Directory
            && self.expanded_directories.contains(&entry.path)
        {
            self.toggle_directory(entry.path, ctx);
        }
    }

    fn execute_selected_item(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(index) = self.selected_index {
            self.open_index(index, ctx);
        }
    }

    fn context_menu_items(
        &self,
        index: usize,
        target: &ServerFileBrowserEntry,
        ctx: &AppContext,
    ) -> Vec<MenuItem<ServerFileBrowserAction>> {
        let target_is_directory = target.kind == FileSystemEntryKind::Directory;
        let upload_target = if target_is_directory {
            target.path.clone()
        } else {
            remote_parent(&target.path).unwrap_or_else(|| self.current_path.clone())
        };
        let cd_target = if target_is_directory {
            target.path.clone()
        } else {
            remote_parent(&target.path).unwrap_or_else(|| self.current_path.clone())
        };
        let delete_color = Appearance::as_ref(ctx).theme().ansi_fg_red();

        vec![
            MenuItemFields::new(crate::t!("server-file-browser-menu-refresh"))
                .with_icon(Icon::Refresh)
                .with_on_select_action(ServerFileBrowserAction::Refresh)
                .into_item(),
            MenuItem::Separator,
            context_menu_submenu(
                crate::t!("server-file-browser-menu-upload"),
                Icon::UploadCloud,
                vec![
                    MenuItemFields::new(crate::t!("server-file-browser-menu-upload-file"))
                        .with_icon(Icon::UploadCloud)
                        .with_on_select_action(ServerFileBrowserAction::UploadFiles(
                            upload_target.clone(),
                        ))
                        .into_item(),
                    MenuItemFields::new(crate::t!("server-file-browser-menu-upload-folder"))
                        .with_icon(Icon::Folder)
                        .with_on_select_action(ServerFileBrowserAction::UploadFolder(
                            upload_target.clone(),
                        ))
                        .into_item(),
                ],
            ),
            context_menu_submenu(
                crate::t!("server-file-browser-menu-new"),
                Icon::Plus,
                vec![
                    MenuItemFields::new(crate::t!("server-file-browser-menu-new-file"))
                        .with_icon(Icon::File)
                        .with_on_select_action(ServerFileBrowserAction::CreateFile(
                            upload_target.clone(),
                        ))
                        .into_item(),
                    MenuItemFields::new(crate::t!("server-file-browser-menu-new-folder"))
                        .with_icon(Icon::Folder)
                        .with_on_select_action(ServerFileBrowserAction::CreateFolder(upload_target))
                        .into_item(),
                ],
            ),
            MenuItem::Separator,
            MenuItemFields::new(crate::t!("server-file-browser-menu-download"))
                .with_icon(Icon::Download)
                .with_on_select_action(ServerFileBrowserAction::Download(target.path.clone()))
                .into_item(),
            MenuItemFields::new(crate::t!("server-file-browser-menu-copy-path"))
                .with_icon(Icon::Copy)
                .with_on_select_action(ServerFileBrowserAction::CopyPath(target.path.clone()))
                .into_item(),
            MenuItem::Separator,
            context_menu_submenu(
                crate::t!("server-file-browser-menu-terminal"),
                Icon::Terminal,
                vec![
                    MenuItemFields::new(crate::t!("server-file-browser-menu-cd-to-terminal"))
                        .with_icon(Icon::Terminal)
                        .with_on_select_action(ServerFileBrowserAction::CdToTerminal(cd_target))
                        .into_item(),
                ],
            ),
            context_menu_submenu(
                crate::t!("server-file-browser-menu-other"),
                Icon::DotsHorizontal,
                vec![
                    MenuItemFields::new(crate::t!("server-file-browser-menu-rename"))
                        .with_icon(Icon::Rename)
                        .with_on_select_action(ServerFileBrowserAction::RenameEntry(index))
                        .into_item(),
                    MenuItemFields::new(crate::t!("server-file-browser-menu-copy-filename"))
                        .with_icon(Icon::Copy)
                        .with_on_select_action(ServerFileBrowserAction::CopyName(
                            target.name.clone(),
                        ))
                        .into_item(),
                ],
            ),
            MenuItem::Separator,
            MenuItemFields::new(crate::t!("server-file-browser-menu-delete"))
                .with_icon(Icon::Trash)
                .with_override_icon_color(delete_color.into())
                .with_override_text_color(delete_color)
                .with_on_select_action(ServerFileBrowserAction::DeleteEntry(index))
                .into_item(),
        ]
    }

    fn create_new_entry(
        &mut self,
        remote_directory: String,
        kind: NewRemoteEntryKind,
        ctx: &mut ViewContext<Self>,
    ) {
        self.dismiss_context_menu(ctx);
        let Some(client) = self.client(ctx) else {
            self.set_listing_error(
                crate::t!("server-file-browser-create-requires-session"),
                ctx,
            );
            return;
        };

        self.loading = true;
        self.status = None;
        ctx.notify();
        ctx.spawn(
            async move { create_remote_entry(client, remote_directory, kind).await },
            move |me, result, ctx| {
                me.loading = false;
                match result {
                    Ok(entry) => {
                        me.status = Some(match kind {
                            NewRemoteEntryKind::File => {
                                crate::t!("server-file-browser-created-file")
                            }
                            NewRemoteEntryKind::Directory => {
                                crate::t!("server-file-browser-created-folder")
                            }
                        });
                        me.pending_rename_path_after_reload = Some(entry.path);
                        me.reload_directory(ctx, false);
                    }
                    Err(error) => me.apply_operation_error(error, ctx),
                }
            },
        );
    }

    fn start_rename(&mut self, index: usize, ctx: &mut ViewContext<Self>) {
        let Some(entry) = self.entries.get(index).cloned() else {
            return;
        };
        self.dismiss_context_menu(ctx);
        self.pending_rename_index = Some(index);
        self.selected_index = Some(index);
        self.rename_editor.update(ctx, |editor, ctx| {
            editor.set_buffer_text(&entry.name, ctx);
        });
        ctx.focus(&self.rename_editor);
        ctx.notify();
    }

    fn cancel_rename(&mut self, ctx: &mut ViewContext<Self>) {
        if self.pending_rename_index.is_none() {
            return;
        }
        self.pending_rename_index = None;
        self.rename_editor.update(ctx, |editor, ctx| {
            editor.clear_buffer(ctx);
        });
        ctx.focus_self();
        ctx.notify();
    }

    fn commit_rename(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(index) = self.pending_rename_index.take() else {
            return;
        };
        let Some(entry) = self.entries.get(index).cloned() else {
            return;
        };
        let new_name = self
            .rename_editor
            .as_ref(ctx)
            .buffer_text(ctx)
            .trim()
            .to_string();
        self.rename_editor.update(ctx, |editor, ctx| {
            editor.clear_buffer(ctx);
        });
        if new_name.is_empty() {
            self.status = Some(crate::t!("server-file-browser-rename-empty"));
            ctx.focus_self();
            ctx.notify();
            return;
        }
        if new_name == entry.name {
            self.status = Some(crate::t!("server-file-browser-rename-unchanged"));
            ctx.focus_self();
            ctx.notify();
            return;
        }
        if validate_remote_entry_name(&new_name).is_err() {
            self.status = Some(crate::t!("server-file-browser-rename-invalid-name"));
            ctx.focus_self();
            ctx.notify();
            return;
        }

        let client = match self.transfer_client(ctx) {
            Ok(client) => client,
            Err(error) => {
                self.apply_operation_error(error, ctx);
                ctx.focus_self();
                return;
            }
        };
        let safe_kind = match safe_file_kind_for_entry(entry.kind, &entry.path) {
            Ok(kind) => kind,
            Err(error) => {
                self.apply_operation_error(error, ctx);
                ctx.focus_self();
                return;
            }
        };

        let from_path = entry.path.clone();
        let is_directory = entry.kind == FileSystemEntryKind::Directory;
        let from_path_for_rename = from_path.clone();
        let new_name_for_rename = new_name.clone();
        self.loading = true;
        self.status = None;
        ctx.notify();
        ctx.spawn(
            async move {
                rename_remote_path_with_safe_file(
                    client,
                    from_path_for_rename,
                    new_name_for_rename,
                    safe_kind,
                )
                .await
            },
            move |me, result, ctx| {
                me.loading = false;
                match result {
                    Ok(()) => {
                        let new_path = remote_parent(&from_path)
                            .map(|parent| join_remote_path(&parent, &new_name))
                            .unwrap_or_else(|| from_path.clone());
                        me.apply_rename_to_local_tree_state(
                            &from_path,
                            &new_path,
                            &new_name,
                            is_directory,
                        );
                        me.rebuild_entries();
                        me.status = Some(crate::t!("server-file-browser-renamed"));
                        ctx.notify();
                    }
                    Err(error) => me.apply_operation_error(error, ctx),
                }
            },
        );
        ctx.focus_self();
    }

    /// Updates cached tree paths after `mv` so we do not re-list every expanded folder
    /// (each `ListDirectory` stats every child on the remote host).
    fn apply_rename_to_local_tree_state(
        &mut self,
        from_path: &str,
        new_path: &str,
        new_name: &str,
        is_directory: bool,
    ) {
        remap_loaded_directories_after_rename(
            &mut self.loaded_directories,
            from_path,
            new_path,
            new_name,
            is_directory,
        );

        if is_directory {
            self.expanded_directories = self
                .expanded_directories
                .iter()
                .map(|path| remap_path_after_rename(path, from_path, new_path))
                .collect();
        }

        for entry in &mut self.entries {
            if entry.path == from_path {
                entry.path = new_path.to_string();
                entry.name = new_name.to_string();
            } else if is_directory {
                entry.path = remap_path_after_rename(&entry.path, from_path, new_path);
            }
        }
    }

    fn confirm_delete(&mut self, index: usize, ctx: &mut ViewContext<Self>) {
        let Some(entry) = self.entries.get(index).cloned() else {
            return;
        };
        self.dismiss_context_menu(ctx);
        self.selected_index = Some(index);

        let dialog = delete_entry_dialog(&entry);
        ctx.show_native_platform_modal(dialog);
    }

    fn delete_entry_confirmed(
        &mut self,
        path: String,
        is_directory: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        let client = self.client(ctx);
        let session = self.session.clone();
        let remote_session_id = self.remote_session_id(ctx);
        self.loading = true;
        self.status = None;
        ctx.notify();
        let path_for_cleanup = path.clone();
        ctx.spawn(
            async move {
                delete_remote_path(client, session, remote_session_id, path, is_directory).await
            },
            move |me, result, ctx| {
                me.loading = false;
                match result {
                    Ok(()) => {
                        me.remove_deleted_entry(&path_for_cleanup);
                        me.status = Some(crate::t!("server-file-browser-deleted"));
                        ctx.notify();
                    }
                    Err(error) => me.apply_operation_error(error, ctx),
                }
            },
        );
    }

    fn remove_path_from_tree_state(&mut self, path: &str) {
        let child_prefix = child_path_prefix(path);
        self.expanded_directories.retain(|key| {
            key != path
                && child_prefix
                    .as_ref()
                    .is_none_or(|prefix| !key.starts_with(prefix))
        });
        self.loaded_directories.retain(|key, _| {
            key != path
                && child_prefix
                    .as_ref()
                    .is_none_or(|prefix| !key.starts_with(prefix))
        });
        self.row_states.retain(|key, _| {
            key != path
                && child_prefix
                    .as_ref()
                    .is_none_or(|prefix| !key.starts_with(prefix))
        });
    }

    fn remove_deleted_entry(&mut self, path: &str) {
        let child_prefix = child_path_prefix(path);
        self.remove_path_from_tree_state(path);
        if let Some(parent) = remote_parent(path) {
            if let Some(children) = self.loaded_directories.get_mut(&parent) {
                children.retain(|entry| {
                    entry.path != path
                        && child_prefix
                            .as_ref()
                            .is_none_or(|prefix| !entry.path.starts_with(prefix))
                });
            }
        }
        self.entries.retain(|entry| {
            entry.path != path
                && child_prefix
                    .as_ref()
                    .is_none_or(|prefix| !entry.path.starts_with(prefix))
        });
        self.rebuild_entries();
        self.sync_row_states();
    }

    fn depth_for_directory_path(&self, directory_path: &str) -> usize {
        if self.directory_listing_matches_current(directory_path) {
            return 0;
        }
        self.entries
            .iter()
            .find(|entry| entry.path == directory_path)
            .map(|entry| entry.depth + 1)
            .unwrap_or(1)
    }

    fn directories_to_refresh_for_paths(&self, changed_paths: &[String]) -> HashSet<String> {
        let mut directories = HashSet::new();
        for changed_path in changed_paths {
            let mut parent = remote_parent(changed_path);
            while let Some(directory) = parent {
                let is_current = self.directory_listing_matches_current(&directory);
                if is_current || self.expanded_directories.contains(&directory) {
                    directories.insert(directory.clone());
                }
                if is_current {
                    break;
                }
                parent = remote_parent(&directory);
            }
        }
        directories
    }

    fn directory_listing_matches_current(&self, directory_path: &str) -> bool {
        let current = self.current_path.trim_end_matches('/');
        let directory = directory_path.trim_end_matches('/');
        if current.is_empty() {
            directory == "~" || directory.is_empty()
        } else {
            current == directory
        }
    }

    fn collect_directories_to_refresh_for_completed_uploads(&self) -> HashSet<String> {
        let Some(batch) = self.active_upload_batch() else {
            return HashSet::new();
        };
        let final_paths: Vec<String> = batch
            .tasks
            .iter()
            .filter(|task| matches!(task.status, UploadTaskStatus::Completed))
            .map(|task| task.final_remote_path.clone())
            .chain(batch.directory_roots.iter().cloned())
            .collect();
        self.directories_to_refresh_for_paths(&final_paths)
    }

    fn apply_directory_listing_update(
        &mut self,
        canonical_path: String,
        children: Vec<ServerFileBrowserEntry>,
        depth: usize,
    ) {
        let depth = if self.directory_listing_matches_current(&canonical_path) {
            0
        } else {
            depth
        };
        let children = entries_with_depth(children, depth);
        if self.directory_listing_matches_current(&canonical_path) {
            self.entries = children;
        } else {
            self.loaded_directories.insert(canonical_path, children);
        }
    }

    fn reload_directories_selective(
        &mut self,
        directories: HashSet<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        if directories.is_empty() {
            ctx.notify();
            return;
        }

        let depth_by_path: HashMap<String, usize> = directories
            .iter()
            .map(|directory| (directory.clone(), self.depth_for_directory_path(directory)))
            .collect();
        let selected_path = self
            .selected_index
            .and_then(|index| self.entries.get(index))
            .map(|entry| entry.path.clone());

        if let Some(client) = self.client(ctx) {
            self.loading = true;
            ctx.notify();
            ctx.spawn(
                async move {
                    fetch_directory_listings_selective(
                        DirectoryListingSource::Client(client),
                        directories,
                        depth_by_path,
                    )
                    .await
                },
                move |me, result, ctx| {
                    me.loading = false;
                    match result {
                        Ok(updates) => {
                            for (canonical_path, children, depth) in updates {
                                me.apply_directory_listing_update(canonical_path, children, depth);
                            }
                            me.rebuild_entries();
                            me.selected_index = selected_index_after_rebuild(
                                &me.entries,
                                selected_path.as_deref(),
                                me.selected_index,
                            );
                            me.sync_row_states();
                        }
                        Err(error) => {
                            if ServerFileBrowserView::is_remote_connection_error(&error) {
                                me.set_listing_error(error, ctx);
                                return;
                            }
                            me.status = Some(error);
                        }
                    }
                    ctx.notify();
                },
            );
        } else if let Some(session) = self.session.clone() {
            self.loading = true;
            ctx.notify();
            ctx.spawn(
                async move {
                    fetch_directory_listings_selective(
                        DirectoryListingSource::Session(session),
                        directories,
                        depth_by_path,
                    )
                    .await
                },
                move |me, result, ctx| {
                    me.loading = false;
                    match result {
                        Ok(updates) => {
                            for (canonical_path, children, depth) in updates {
                                me.apply_directory_listing_update(canonical_path, children, depth);
                            }
                            me.rebuild_entries();
                            me.selected_index = selected_index_after_rebuild(
                                &me.entries,
                                selected_path.as_deref(),
                                me.selected_index,
                            );
                            me.sync_row_states();
                        }
                        Err(error) => {
                            if ServerFileBrowserView::is_remote_connection_error(&error) {
                                me.set_listing_error(error, ctx);
                                return;
                            }
                            me.status = Some(error);
                        }
                    }
                    ctx.notify();
                },
            );
        } else {
            ctx.notify();
        }
    }

    fn active_upload_batch(&self) -> Option<&ServerFileUploadBatch> {
        self.active_upload_batch_index
            .and_then(|index| self.upload_batches.get(index))
    }

    fn active_upload_batch_mut(&mut self) -> Option<&mut ServerFileUploadBatch> {
        self.active_upload_batch_index
            .and_then(|index| self.upload_batches.get_mut(index))
    }

    fn has_active_upload(&self) -> bool {
        self.upload_pipeline_claimed
            || !self.pending_upload_starts.is_empty()
            || self.active_upload_batch().is_some_and(|batch| {
                matches!(
                    batch.phase,
                    UploadBatchPhase::Verifying | UploadBatchPhase::Promoting
                ) || batch.tasks.iter().any(|task| {
                    matches!(
                        task.status,
                        UploadTaskStatus::Pending | UploadTaskStatus::Uploading
                    )
                })
            })
    }

    fn release_upload_pipeline_and_continue(&mut self, ctx: &mut ViewContext<Self>) {
        self.upload_pipeline_claimed = false;
        self.start_next_pending_upload(ctx);
    }

    fn start_next_pending_upload(&mut self, ctx: &mut ViewContext<Self>) {
        let Some(next) = self.pending_upload_starts.pop_front() else {
            return;
        };
        self.start_upload_after_conflict_scan(
            next.client,
            next.remote_directory,
            next.pending_files,
            next.directory_roots,
            ctx,
        );
    }

    fn reserved_upload_destination_paths(&self) -> HashSet<String> {
        let mut paths = HashSet::new();
        if let Some(batch) = self.active_upload_batch() {
            for task in &batch.tasks {
                if !matches!(task.status, UploadTaskStatus::Failed(_)) {
                    paths.insert(task.final_remote_path.clone());
                }
            }
        }
        for start in &self.pending_upload_starts {
            for file in &start.pending_files {
                paths.insert(file.final_remote_path.clone());
            }
        }
        paths
    }

    fn enqueue_upload_start(
        &mut self,
        client: Arc<RemoteServerClient>,
        remote_directory: String,
        pending_files: Vec<PendingUploadFile>,
        directory_roots: Vec<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.pending_upload_starts.push_back(PendingUploadStart {
            client,
            remote_directory,
            pending_files,
            directory_roots,
        });
        self.upload_progress_panel_open = true;
        self.status = Some(crate::t!("server-file-browser-upload-queued"));
        ctx.notify();
    }

    fn active_upload_count(&self) -> usize {
        let Some(batch) = self.active_upload_batch() else {
            return 0;
        };
        let in_flight = batch
            .tasks
            .iter()
            .filter(|task| {
                matches!(
                    task.status,
                    UploadTaskStatus::Pending | UploadTaskStatus::Uploading
                )
            })
            .count();
        if in_flight > 0 {
            return in_flight;
        }
        if matches!(
            batch.phase,
            UploadBatchPhase::Verifying | UploadBatchPhase::Promoting
        ) {
            return 1;
        }
        0
    }

    fn has_completed_upload_tasks(&self) -> bool {
        self.upload_batches.iter().any(|batch| {
            batch
                .tasks
                .iter()
                .any(|task| matches!(task.status, UploadTaskStatus::Completed))
        })
    }

    fn stop_progress_poll(&mut self) {
        if let Some(handle) = self.transfer_progress_poll_handle.take() {
            handle.abort();
        }
    }

    fn schedule_progress_poll(&mut self, ctx: &mut ViewContext<Self>) {
        if !self.has_active_upload() && !self.has_active_download() {
            self.stop_progress_poll();
            return;
        }
        let handle = ctx.spawn_abortable(
            Timer::after(Duration::from_millis(UPLOAD_PROGRESS_POLL_MS)),
            |me, _, ctx| {
                ctx.notify();
                me.schedule_progress_poll(ctx);
            },
            |_, _| {},
        );
        self.transfer_progress_poll_handle = Some(handle);
    }

    #[allow(clippy::too_many_arguments)]
    fn begin_upload_batch(
        &mut self,
        client: Arc<RemoteServerClient>,
        remote_directory: String,
        pending_files: Vec<PendingUploadFile>,
        directory_roots: Vec<String>,
        conflict_policy: UploadConflictPolicy,
        conflicts: Vec<UploadConflict>,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.upload_pipeline_claimed {
            self.enqueue_upload_start(
                client,
                remote_directory,
                pending_files,
                directory_roots,
                ctx,
            );
            return;
        }
        self.begin_upload_batch_impl(
            client,
            remote_directory,
            pending_files,
            directory_roots,
            conflict_policy,
            conflicts,
            ctx,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn begin_upload_batch_impl(
        &mut self,
        client: Arc<RemoteServerClient>,
        remote_directory: String,
        pending_files: Vec<PendingUploadFile>,
        directory_roots: Vec<String>,
        conflict_policy: UploadConflictPolicy,
        conflicts: Vec<UploadConflict>,
        ctx: &mut ViewContext<Self>,
    ) {
        self.upload_pipeline_claimed = true;

        let conflict_paths: HashSet<String> = conflicts.iter().map(|c| c.path.clone()).collect();
        let pending_files =
            filter_upload_tasks_by_policy(pending_files, conflict_policy, &conflict_paths);
        let directory_roots = filter_upload_directory_roots_by_policy(
            directory_roots,
            conflict_policy,
            &conflict_paths,
        );
        if pending_files.is_empty() && directory_roots.is_empty() {
            self.status = Some(crate::t!("server-file-browser-upload-all-skipped"));
            self.release_upload_pipeline_and_continue(ctx);
            ctx.notify();
            return;
        }

        let batch_id = Uuid::new_v4().as_simple().to_string();
        let staging_parent = join_remote_path(&remote_directory, UPLOAD_STAGING_DIR_NAME);
        let staging_root = join_remote_path(&staging_parent, &batch_id);

        let tasks: Vec<ServerFileUploadTask> = pending_files
            .into_iter()
            .map(|file| {
                let relative =
                    relative_remote_path_from_base(&remote_directory, &file.final_remote_path);
                let staging_remote_path = if relative.is_empty() {
                    staging_root.clone()
                } else {
                    join_remote_path(&staging_root, &relative)
                };
                ServerFileUploadTask {
                    local_path: file.local_path,
                    file_name: file.display_name,
                    final_remote_path: file.final_remote_path,
                    staging_remote_path,
                    total_bytes: file.total_bytes,
                    uploaded_bytes: Arc::new(AtomicU64::new(0)),
                    status: UploadTaskStatus::Pending,
                }
            })
            .collect();

        let mut upload_entries = directory_roots
            .iter()
            .map(|directory| SafeFileUploadEntry {
                relative_path: relative_remote_path_from_base(&remote_directory, directory),
                kind: SafeFileEntryKind::Directory as i32,
            })
            .collect::<Vec<_>>();
        upload_entries.extend(tasks.iter().map(|task| SafeFileUploadEntry {
            relative_path: relative_remote_path_from_base(
                &remote_directory,
                &task.final_remote_path,
            ),
            kind: SafeFileEntryKind::Regular as i32,
        }));

        let client_for_staging = client.clone();
        let remote_directory_for_staging = remote_directory.clone();
        ctx.spawn(
            async move {
                begin_safe_upload_batch(
                    client_for_staging,
                    remote_directory_for_staging,
                    batch_id,
                    upload_entries,
                )
                .await
            },
            move |me, result, ctx| match result {
                Ok(staging) => {
                    if staging.root_path != staging_root {
                        me.release_upload_pipeline_and_continue(ctx);
                        me.set_error("Remote upload staging root changed unexpectedly", ctx);
                        return;
                    }
                    me.start_upload_batch_after_staging_ready(
                        client,
                        remote_directory,
                        staging_root,
                        staging.handle,
                        staging.entries,
                        conflict_policy,
                        directory_roots,
                        tasks,
                        ctx,
                    );
                }
                Err(error) => {
                    me.release_upload_pipeline_and_continue(ctx);
                    me.set_error(error, ctx);
                }
            },
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn start_upload_batch_after_staging_ready(
        &mut self,
        client: Arc<RemoteServerClient>,
        remote_directory: String,
        staging_root: String,
        staging_batch_handle: Arc<SafeRemoteUploadBatchHandle>,
        staging_handles: HashMap<String, Arc<SafeRemoteFileHandle>>,
        conflict_policy: UploadConflictPolicy,
        directory_roots: Vec<String>,
        tasks: Vec<ServerFileUploadTask>,
        ctx: &mut ViewContext<Self>,
    ) {
        if self.active_upload_batch_index.is_some() {
            log::warn!(
                "server file browser: upload batch ready while another batch is still active; \
                 queueing is handled at begin_upload_batch"
            );
        }
        self.upload_batches.push(ServerFileUploadBatch {
            staging_root,
            staging_batch_handle: Some(staging_batch_handle),
            staging_handles,
            remote_directory,
            conflict_policy,
            directory_roots,
            phase: UploadBatchPhase::Uploading,
            tasks,
            next_task_index: 0,
        });
        self.active_upload_batch_index = Some(self.upload_batches.len() - 1);
        self.upload_progress_panel_open = true;
        self.upload_next_task(client, ctx);
        ctx.notify();
    }

    fn upload_next_task(&mut self, client: Arc<RemoteServerClient>, ctx: &mut ViewContext<Self>) {
        let Some(batch_index) = self.active_upload_batch_index else {
            return;
        };
        if self
            .upload_batches
            .get(batch_index)
            .is_some_and(|batch| batch.next_task_index >= batch.tasks.len())
        {
            self.stop_progress_poll();
            self.verify_and_promote_batch(client, ctx);
            return;
        }

        let index = self
            .upload_batches
            .get(batch_index)
            .map(|batch| batch.next_task_index)
            .unwrap_or(0);
        if let Some(batch) = self.upload_batches.get_mut(batch_index) {
            batch.tasks[index].status = UploadTaskStatus::Uploading;
            batch.tasks[index]
                .uploaded_bytes
                .store(0, Ordering::Relaxed);
            batch.next_task_index += 1;
        }

        let (local_path, staging_remote_path, staging_handle, total_bytes, uploaded_bytes) = {
            let batch = self
                .upload_batches
                .get(batch_index)
                .expect("active upload batch exists");
            let task = &batch.tasks[index];
            let staging_handle = batch
                .staging_handles
                .get(&task.staging_remote_path)
                .cloned();
            (
                task.local_path.clone(),
                task.staging_remote_path.clone(),
                staging_handle,
                task.total_bytes,
                task.uploaded_bytes.clone(),
            )
        };

        self.schedule_progress_poll(ctx);
        let client_for_next = client.clone();
        ctx.spawn(
            async move {
                let staging_handle = staging_handle.ok_or_else(|| {
                    format!("Missing safe upload handle for {staging_remote_path}")
                })?;
                upload_file_with_progress(staging_handle, local_path, total_bytes, uploaded_bytes)
                    .await
            },
            move |me, result, ctx| {
                if let Some(batch) = me.upload_batches.get_mut(batch_index) {
                    batch.tasks[index].status = match result {
                        Ok(()) => UploadTaskStatus::Completed,
                        Err(error) => UploadTaskStatus::Failed(error),
                    };
                }
                if !me.has_active_upload() && !me.has_active_download() {
                    me.stop_progress_poll();
                }
                me.upload_next_task(client_for_next, ctx);
            },
        );
        ctx.notify();
    }

    fn verify_and_promote_batch(
        &mut self,
        client: Arc<RemoteServerClient>,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(batch) = self.active_upload_batch() else {
            return;
        };
        if batch
            .tasks
            .iter()
            .any(|task| matches!(task.status, UploadTaskStatus::Failed(_)))
        {
            self.finish_upload_batch_failed(ctx);
            return;
        }

        if let Some(batch) = self.active_upload_batch_mut() {
            batch.phase = UploadBatchPhase::Verifying;
        }
        ctx.notify();

        let verify_tasks: Vec<(String, u64, Arc<SafeRemoteFileHandle>)> = self
            .active_upload_batch()
            .map(|batch| {
                batch
                    .tasks
                    .iter()
                    .filter(|task| matches!(task.status, UploadTaskStatus::Completed))
                    .filter_map(|task| {
                        batch
                            .staging_handles
                            .get(&task.staging_remote_path)
                            .cloned()
                            .map(|handle| {
                                (task.staging_remote_path.clone(), task.total_bytes, handle)
                            })
                    })
                    .collect()
            })
            .unwrap_or_default();

        let completed_task_count = self
            .active_upload_batch()
            .map(|batch| {
                batch
                    .tasks
                    .iter()
                    .filter(|task| matches!(task.status, UploadTaskStatus::Completed))
                    .count()
            })
            .unwrap_or_default();
        if verify_tasks.len() != completed_task_count {
            self.fail_upload_batch_with_cleanup(
                "Safe upload handles are incomplete".to_string(),
                ctx,
            );
            return;
        }

        ctx.spawn(
            async move { verify_staging_files(verify_tasks).await },
            move |me, result, ctx| match result {
                Ok(()) => me.promote_staging_batch(client, ctx),
                Err(error) => {
                    me.fail_upload_batch_with_cleanup(error, ctx);
                }
            },
        );
    }

    fn promote_staging_batch(
        &mut self,
        client: Arc<RemoteServerClient>,
        ctx: &mut ViewContext<Self>,
    ) {
        let Some(batch_snapshot) = self.active_upload_batch().map(|batch| {
            (
                batch.conflict_policy,
                batch.directory_roots.clone(),
                build_pending_promotions(batch),
                batch.staging_handles.clone(),
            )
        }) else {
            return;
        };

        if let Some(batch) = self.active_upload_batch_mut() {
            batch.phase = UploadBatchPhase::Promoting;
        }
        ctx.notify();

        let (conflict_policy, directories, promotions, staging_handles) = batch_snapshot;
        let client_for_promote = client.clone();
        let staging_batch_handle = self
            .active_upload_batch()
            .and_then(|batch| batch.staging_batch_handle.clone());

        ctx.spawn(
            async move {
                promote_staging_files(
                    client_for_promote,
                    conflict_policy,
                    directories,
                    promotions,
                    staging_handles,
                )
                .await
            },
            move |me, result, ctx| match result {
                Ok(()) => {
                    if let Some(handle) = staging_batch_handle.clone() {
                        me.spawn_cleanup_staging(handle, ctx);
                    }
                    me.finish_upload_batch_success(ctx);
                }
                Err(error) => {
                    me.fail_upload_batch_preserving_staging(
                        format_upload_promote_error(&error),
                        ctx,
                    );
                }
            },
        );
    }

    fn spawn_cleanup_staging(
        &mut self,
        staging_batch_handle: Arc<SafeRemoteUploadBatchHandle>,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.spawn(
            async move { cleanup_staging_root(staging_batch_handle).await },
            |_, _result, _ctx| {},
        );
    }

    fn reset_upload_batch_phase(&mut self) {
        if let Some(batch) = self.active_upload_batch_mut() {
            batch.phase = UploadBatchPhase::Uploading;
        }
    }

    fn finish_active_upload_batch(&mut self) {
        self.active_upload_batch_index = None;
    }

    fn finish_upload_batch_success(&mut self, ctx: &mut ViewContext<Self>) {
        self.reset_upload_batch_phase();
        let directories_to_reload = self.collect_directories_to_refresh_for_completed_uploads();
        self.finish_active_upload_batch();
        self.release_upload_pipeline_and_continue(ctx);
        self.status = Some(crate::t!("server-file-browser-transfer-complete"));
        self.reload_directories_selective(directories_to_reload, ctx);
    }

    fn finish_upload_batch_failed(&mut self, ctx: &mut ViewContext<Self>) {
        let (error, staging_batch_handle) = {
            let batch = self.active_upload_batch();
            let error = batch.and_then(|b| {
                b.tasks.iter().find_map(|task| {
                    if let UploadTaskStatus::Failed(error) = &task.status {
                        Some(error.clone())
                    } else {
                        None
                    }
                })
            });
            let staging_batch_handle = batch.and_then(|batch| batch.staging_batch_handle.clone());
            (error, staging_batch_handle)
        };
        if let Some(staging_batch_handle) = staging_batch_handle {
            self.spawn_cleanup_staging(staging_batch_handle, ctx);
        }
        self.reset_upload_batch_phase();
        self.finish_active_upload_batch();
        self.release_upload_pipeline_and_continue(ctx);
        if let Some(error) = error {
            self.apply_operation_error(error, ctx);
            return;
        }
        ctx.notify();
    }

    fn fail_upload_batch_with_cleanup(&mut self, error: String, ctx: &mut ViewContext<Self>) {
        if let Some(staging_batch_handle) = self
            .active_upload_batch()
            .and_then(|batch| batch.staging_batch_handle.clone())
        {
            self.spawn_cleanup_staging(staging_batch_handle, ctx);
        }
        self.reset_upload_batch_phase();
        self.finish_active_upload_batch();
        self.release_upload_pipeline_and_continue(ctx);
        self.apply_operation_error(error, ctx);
    }

    fn fail_upload_batch_preserving_staging(&mut self, error: String, ctx: &mut ViewContext<Self>) {
        if let Some(batch) = self.active_upload_batch_mut() {
            for task in &mut batch.tasks {
                if matches!(task.status, UploadTaskStatus::Completed) {
                    task.status = UploadTaskStatus::Failed(error.clone());
                }
            }
        }
        let staging_root = self
            .active_upload_batch()
            .map(|batch| batch.staging_root.clone())
            .unwrap_or_default();
        self.reset_upload_batch_phase();
        self.finish_active_upload_batch();
        self.release_upload_pipeline_and_continue(ctx);
        self.apply_operation_error(
            crate::t!(
                "server-file-browser-upload-promote-recovery",
                error = error,
                path = staging_root
            ),
            ctx,
        );
    }

    fn confirm_upload_conflicts(
        &mut self,
        client: Arc<RemoteServerClient>,
        remote_directory: String,
        pending_files: Vec<PendingUploadFile>,
        directory_roots: Vec<String>,
        conflicts: Vec<UploadConflict>,
        ctx: &mut ViewContext<Self>,
    ) {
        let conflict_summary = format_upload_conflict_summary(&conflicts);
        let pending_files_for_skip = pending_files.clone();
        let pending_files_for_overwrite = pending_files;
        let directory_roots_for_skip = directory_roots.clone();
        let directory_roots_for_overwrite = directory_roots;
        let conflicts_for_skip = conflicts.clone();
        let conflicts_for_overwrite = conflicts;
        let client_for_overwrite = client.clone();
        let client_for_skip = client;
        let remote_directory_for_overwrite = remote_directory.clone();
        let remote_directory_for_skip = remote_directory;

        let dialog = AlertDialogWithCallbacks::for_view(
            crate::t!("server-file-browser-upload-conflict-title"),
            conflict_summary,
            vec![
                // Skipping comes first: the native alert makes its first button the
                // Return-key default, and Return must never overwrite existing files.
                ModalButton::for_view(
                    crate::t!("server-file-browser-upload-conflict-skip"),
                    move |me: &mut ServerFileBrowserView, ctx| {
                        me.begin_upload_batch(
                            client_for_skip,
                            remote_directory_for_skip,
                            pending_files_for_skip,
                            directory_roots_for_skip,
                            UploadConflictPolicy::SkipExisting,
                            conflicts_for_skip,
                            ctx,
                        );
                    },
                ),
                ModalButton::for_view(
                    crate::t!("server-file-browser-upload-conflict-overwrite"),
                    move |me: &mut ServerFileBrowserView, ctx| {
                        me.begin_upload_batch(
                            client_for_overwrite,
                            remote_directory_for_overwrite,
                            pending_files_for_overwrite,
                            directory_roots_for_overwrite,
                            UploadConflictPolicy::OverwriteAll,
                            conflicts_for_overwrite,
                            ctx,
                        );
                    },
                ),
                ModalButton::for_view(
                    crate::t!("common-cancel"),
                    |_: &mut ServerFileBrowserView, _| {},
                ),
            ],
            |_, _| {},
        );
        ctx.show_native_platform_modal(dialog);
    }

    fn start_upload_after_conflict_scan(
        &mut self,
        client: Arc<RemoteServerClient>,
        remote_directory: String,
        pending_files: Vec<PendingUploadFile>,
        directory_roots: Vec<String>,
        ctx: &mut ViewContext<Self>,
    ) {
        if pending_files.is_empty() && directory_roots.is_empty() {
            return;
        }
        if self.upload_pipeline_claimed {
            self.enqueue_upload_start(
                client,
                remote_directory,
                pending_files,
                directory_roots,
                ctx,
            );
            return;
        }
        let reserved_paths = self.reserved_upload_destination_paths();
        let client_for_scan = client.clone();
        let pending_files_for_scan = pending_files.clone();
        let directory_roots_for_scan = directory_roots.clone();
        let directory_roots_for_begin = directory_roots.clone();
        ctx.spawn(
            async move {
                let mut conflicts = scan_upload_conflicts(
                    &client_for_scan,
                    &pending_files_for_scan,
                    &directory_roots_for_scan,
                )
                .await?;
                append_reserved_path_conflicts(
                    &mut conflicts,
                    &pending_files_for_scan,
                    &reserved_paths,
                );
                Ok::<_, String>((pending_files, conflicts))
            },
            move |me, scan_result, ctx| match scan_result {
                Ok((files, conflicts)) if conflicts.is_empty() => {
                    me.begin_upload_batch(
                        client.clone(),
                        remote_directory.clone(),
                        files,
                        directory_roots_for_begin,
                        UploadConflictPolicy::Proceed,
                        Vec::new(),
                        ctx,
                    );
                }
                Ok((files, conflicts)) => {
                    me.confirm_upload_conflicts(
                        client,
                        remote_directory,
                        files,
                        directory_roots_for_begin,
                        conflicts,
                        ctx,
                    );
                }
                Err(error) => {
                    me.release_upload_pipeline_and_continue(ctx);
                    me.set_error(error, ctx);
                }
            },
        );
    }

    fn handle_collected_upload_tasks(
        &mut self,
        client: Arc<RemoteServerClient>,
        remote_directory: String,
        result: Result<(Vec<PendingUploadFile>, Vec<String>), String>,
        ctx: &mut ViewContext<Self>,
    ) {
        match result {
            Ok((pending_files, directory_roots))
                if pending_files.is_empty() && directory_roots.is_empty() => {}
            Ok((pending_files, directory_roots)) => {
                self.start_upload_after_conflict_scan(
                    client,
                    remote_directory,
                    pending_files,
                    directory_roots,
                    ctx,
                );
            }
            Err(error) => self.set_error(error, ctx),
        }
    }

    fn toggle_upload_progress_panel(&mut self, ctx: &mut ViewContext<Self>) {
        self.upload_progress_panel_open = !self.upload_progress_panel_open;
        ctx.notify();
    }

    fn dismiss_upload_progress_panel(&mut self, ctx: &mut ViewContext<Self>) {
        self.upload_progress_panel_open = false;
        ctx.notify();
    }

    fn can_clear_completed_transfers(&self) -> bool {
        !self.upload_pipeline_claimed
            && self.active_upload_batch_index.is_none()
            && self.active_download_batch_index.is_none()
    }

    fn clear_completed_uploads(&mut self, ctx: &mut ViewContext<Self>) {
        // In-flight callbacks retain task/batch indices until the pipeline finishes.
        if !self.can_clear_completed_transfers() {
            return;
        }
        for batch in &mut self.upload_batches {
            batch
                .tasks
                .retain(|task| !matches!(task.status, UploadTaskStatus::Completed));
        }
        self.upload_batches.retain(|batch| !batch.tasks.is_empty());
        for batch in &mut self.download_batches {
            batch.tasks.retain(|task| {
                !matches!(
                    task.status,
                    DownloadTaskStatus::Completed
                        | DownloadTaskStatus::Overwritten
                        | DownloadTaskStatus::Skipped
                )
            });
        }
        self.download_batches
            .retain(|batch| !batch.tasks.is_empty());
        if self.upload_batches.is_empty() {
            self.active_upload_batch_index = None;
        } else if let Some(active_index) = self.active_upload_batch_index {
            if active_index >= self.upload_batches.len() {
                self.active_upload_batch_index = None;
            }
        }
        if self.download_batches.is_empty() {
            self.active_download_batch_index = None;
        } else if let Some(active_index) = self.active_download_batch_index {
            if active_index >= self.download_batches.len() {
                self.active_download_batch_index = None;
            }
        }
        if self.upload_batches.is_empty() && self.download_batches.is_empty() {
            self.upload_progress_panel_open = false;
            self.stop_progress_poll();
        }
        ctx.notify();
    }

    fn active_download_batch(&self) -> Option<&ServerFileDownloadBatch> {
        self.active_download_batch_index
            .and_then(|index| self.download_batches.get(index))
    }

    fn active_download_batch_mut(&mut self) -> Option<&mut ServerFileDownloadBatch> {
        self.active_download_batch_index
            .and_then(|index| self.download_batches.get_mut(index))
    }

    fn has_active_download(&self) -> bool {
        self.active_download_batch().is_some_and(|batch| {
            batch.tasks.iter().any(|task| {
                matches!(
                    task.status,
                    DownloadTaskStatus::Pending | DownloadTaskStatus::Downloading
                )
            })
        })
    }

    fn active_download_count(&self) -> usize {
        let Some(batch) = self.active_download_batch() else {
            return 0;
        };
        batch
            .tasks
            .iter()
            .filter(|task| {
                matches!(
                    task.status,
                    DownloadTaskStatus::Pending | DownloadTaskStatus::Downloading
                )
            })
            .count()
    }

    fn has_completed_download_tasks(&self) -> bool {
        self.download_batches.iter().any(|batch| {
            batch.tasks.iter().any(|task| {
                matches!(
                    task.status,
                    DownloadTaskStatus::Completed
                        | DownloadTaskStatus::Overwritten
                        | DownloadTaskStatus::Skipped
                )
            })
        })
    }

    fn begin_download_batch(
        &mut self,
        client: Arc<RemoteServerClient>,
        tasks: Vec<ServerFileDownloadTask>,
        ctx: &mut ViewContext<Self>,
    ) {
        if tasks.is_empty() {
            return;
        }
        self.download_batches.push(ServerFileDownloadBatch {
            client: client.clone(),
            tasks,
            next_task_index: 0,
        });
        self.upload_progress_panel_open = true;
        if !self.has_active_download() {
            self.active_download_batch_index = Some(self.download_batches.len() - 1);
            self.download_next_task(client, ctx);
        }
        ctx.notify();
    }

    fn download_next_task(&mut self, client: Arc<RemoteServerClient>, ctx: &mut ViewContext<Self>) {
        let Some(batch_index) = self.active_download_batch_index else {
            return;
        };
        if let Some(batch) = self.download_batches.get_mut(batch_index) {
            while batch
                .tasks
                .get(batch.next_task_index)
                .is_some_and(|task| matches!(task.status, DownloadTaskStatus::Skipped))
            {
                batch.next_task_index += 1;
            }
        }
        if self
            .download_batches
            .get(batch_index)
            .is_some_and(|batch| batch.next_task_index >= batch.tasks.len())
        {
            self.finish_download_batch(ctx);
            return;
        }

        let index = self
            .download_batches
            .get(batch_index)
            .map(|batch| batch.next_task_index)
            .unwrap_or(0);
        if let Some(batch) = self.download_batches.get_mut(batch_index) {
            batch.tasks[index].status = DownloadTaskStatus::Downloading;
            batch.tasks[index]
                .downloaded_bytes
                .store(0, Ordering::Relaxed);
            batch.next_task_index += 1;
        }

        let (remote_path, local_path, downloaded_bytes, total_bytes, conflict_policy) = {
            let batch = self
                .download_batches
                .get(batch_index)
                .expect("active download batch exists");
            let task = &batch.tasks[index];
            (
                task.remote_path.clone(),
                task.local_path.clone(),
                task.downloaded_bytes.clone(),
                task.total_bytes,
                task.conflict_policy.clone(),
            )
        };

        self.schedule_progress_poll(ctx);
        let client_for_next = client.clone();
        let overwrites_target = matches!(&conflict_policy, DownloadConflictPolicy::Overwrite(_));
        ctx.spawn(
            async move {
                download_file_with_progress(
                    client,
                    remote_path,
                    local_path,
                    downloaded_bytes,
                    total_bytes,
                    conflict_policy,
                )
                .await
            },
            move |me, result, ctx| {
                if let Some(batch) = me.download_batches.get_mut(batch_index) {
                    batch.tasks[index].status = match result {
                        Ok(()) if overwrites_target => DownloadTaskStatus::Overwritten,
                        Ok(()) => DownloadTaskStatus::Completed,
                        Err(error) => DownloadTaskStatus::Failed(error),
                    };
                }
                if !me.has_active_upload() && !me.has_active_download() {
                    me.stop_progress_poll();
                }
                me.download_next_task(client_for_next, ctx);
            },
        );
        ctx.notify();
    }

    fn finish_download_batch(&mut self, ctx: &mut ViewContext<Self>) {
        self.active_download_batch_index = None;
        if let Some(index) = self.download_batches.iter().position(|batch| {
            batch.tasks.iter().any(|task| {
                matches!(
                    task.status,
                    DownloadTaskStatus::Pending | DownloadTaskStatus::Downloading
                )
            })
        }) {
            let client = self.download_batches[index].client.clone();
            self.active_download_batch_index = Some(index);
            self.download_next_task(client, ctx);
            return;
        }
        if !self.has_active_upload() {
            self.stop_progress_poll();
        }
        if !self.download_batches.is_empty() {
            let overwritten = self
                .download_batches
                .iter()
                .flat_map(|batch| &batch.tasks)
                .filter(|task| matches!(task.status, DownloadTaskStatus::Overwritten))
                .count();
            let skipped = self
                .download_batches
                .iter()
                .flat_map(|batch| &batch.tasks)
                .filter(|task| matches!(task.status, DownloadTaskStatus::Skipped))
                .count();
            let failed = self
                .download_batches
                .iter()
                .flat_map(|batch| &batch.tasks)
                .filter(|task| matches!(task.status, DownloadTaskStatus::Failed(_)))
                .count();
            let overwritten = i32::try_from(overwritten).unwrap_or(i32::MAX);
            let skipped = i32::try_from(skipped).unwrap_or(i32::MAX);
            let failed = i32::try_from(failed).unwrap_or(i32::MAX);
            self.status = Some(crate::t!(
                "server-file-browser-download-summary",
                overwritten = overwritten,
                skipped = skipped,
                failed = failed
            ));
        }
        ctx.notify();
    }

    fn start_download_after_conflict_scan(
        &mut self,
        client: Arc<RemoteServerClient>,
        plan: PendingDownloadPlan,
        ctx: &mut ViewContext<Self>,
    ) {
        let conflicts = match scan_local_download_conflicts(&plan.files) {
            Ok(conflicts) => conflicts,
            Err(error) => {
                self.set_error(error, ctx);
                return;
            }
        };
        if conflicts.is_empty() {
            self.begin_download_plan(client, plan, &conflicts, false, ctx);
            return;
        }

        let summary = format_download_conflict_summary(&conflicts);
        let overwrite_plan = plan.clone();
        let skip_plan = plan;
        let overwrite_conflicts = conflicts.clone();
        let skip_conflicts = conflicts;
        let overwrite_client = client.clone();
        let dialog = AlertDialogWithCallbacks::for_view(
            crate::t!("server-file-browser-download-conflict-title"),
            summary,
            vec![
                // Skipping comes first: the native alert makes its first button the
                // Return-key default, and Return must never overwrite existing files.
                ModalButton::for_view(
                    crate::t!("server-file-browser-download-conflict-skip"),
                    move |me: &mut ServerFileBrowserView, ctx| {
                        me.begin_download_plan(client, skip_plan, &skip_conflicts, false, ctx);
                    },
                ),
                ModalButton::for_view(
                    crate::t!("server-file-browser-download-conflict-overwrite"),
                    move |me: &mut ServerFileBrowserView, ctx| {
                        me.begin_download_plan(
                            overwrite_client,
                            overwrite_plan,
                            &overwrite_conflicts,
                            true,
                            ctx,
                        );
                    },
                ),
                ModalButton::for_view(
                    crate::t!("common-cancel"),
                    |_: &mut ServerFileBrowserView, _| {},
                ),
            ],
            |_, _| {},
        );
        ctx.show_native_platform_modal(dialog);
    }

    fn begin_download_plan(
        &mut self,
        client: Arc<RemoteServerClient>,
        plan: PendingDownloadPlan,
        conflicts: &[DownloadConflict],
        overwrite: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        // Enumeration and conflict prompts must not create anything locally.
        if let Err(error) = prepare_download_directories(&plan.directories) {
            self.set_error(error, ctx);
            return;
        }
        let tasks = build_download_tasks(plan.files, conflicts, overwrite);
        if tasks.is_empty() {
            self.status = Some(crate::t!("server-file-browser-transfer-complete"));
            ctx.notify();
            return;
        }
        self.begin_download_batch(client, tasks, ctx);
    }

    fn start_download_from_entry(
        &mut self,
        entry: ServerFileBrowserEntry,
        client: Arc<RemoteServerClient>,
        ctx: &mut ViewContext<Self>,
    ) {
        match entry.kind {
            FileSystemEntryKind::Directory => {
                let root_name = remote_basename(&entry.path).unwrap_or_else(|| entry.name.clone());
                if let Err(error) = validate_download_entry_name(&root_name) {
                    self.set_error(error, ctx);
                    return;
                }
                ctx.open_file_picker(
                    move |result, ctx| match result {
                        Ok(paths) if !paths.is_empty() => {
                            let destination = PathBuf::from(&paths[0]);
                            let local_root = destination.join(&root_name);
                            let remote_path = entry.path.clone();
                            let client_for_batch = client.clone();
                            let display_root = root_name;
                            ctx.spawn(
                                async move {
                                    collect_download_files(
                                        client,
                                        remote_path,
                                        local_root,
                                        display_root,
                                    )
                                    .await
                                },
                                move |me, result, ctx| match result {
                                    Ok(plan) => {
                                        me.start_download_after_conflict_scan(
                                            client_for_batch,
                                            plan,
                                            ctx,
                                        );
                                    }
                                    Err(error) => me.set_error(error, ctx),
                                },
                            );
                        }
                        Ok(_) => {}
                        Err(error) => {
                            log::warn!("server file browser download picker failed: {error}");
                        }
                    },
                    FilePickerConfiguration::new().folders_only(),
                );
            }
            FileSystemEntryKind::File => {
                let default_filename =
                    remote_basename(&entry.path).unwrap_or_else(|| entry.name.clone());
                let picker_filename = default_filename.clone();
                let remote_path = entry.path.clone();
                let total_bytes = entry.size_bytes.unwrap_or(0);
                ctx.open_save_file_picker(
                    move |path, me, ctx| {
                        if let Some(path) = path {
                            let file = PendingDownloadFile {
                                remote_path,
                                local_path: PathBuf::from(path),
                                display_name: default_filename,
                                total_bytes,
                            };
                            me.start_download_after_conflict_scan(
                                client,
                                PendingDownloadPlan {
                                    files: vec![file],
                                    directories: Vec::new(),
                                },
                                ctx,
                            );
                        }
                    },
                    SaveFilePickerConfiguration::new().with_default_filename(picker_filename),
                );
            }
            FileSystemEntryKind::Symlink
            | FileSystemEntryKind::Other
            | FileSystemEntryKind::Unspecified => {
                self.set_error(unsupported_transfer_entry(&entry.path), ctx);
            }
        }
    }

    fn choose_and_upload_files(&mut self, remote_directory: String, ctx: &mut ViewContext<Self>) {
        let client = match self.transfer_client(ctx) {
            Ok(client) => client,
            Err(error) => {
                self.set_error(error, ctx);
                return;
            }
        };
        ctx.spawn(async {}, move |me, _, ctx| {
            me.open_upload_files_picker(client, remote_directory, ctx);
        });
    }

    fn open_upload_files_picker(
        &mut self,
        client: Arc<RemoteServerClient>,
        remote_directory: String,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.open_file_picker(
            move |result, ctx| match result {
                Ok(paths) if !paths.is_empty() => {
                    let local_paths = paths.into_iter().map(PathBuf::from).collect();
                    let client_for_batch = client.clone();
                    let remote_directory_for_collect = remote_directory.clone();
                    let remote_directory_for_handler = remote_directory.clone();
                    ctx.spawn(
                        async move {
                            collect_upload_tasks(local_paths, remote_directory_for_collect, false)
                        },
                        move |me, result, ctx| {
                            me.handle_collected_upload_tasks(
                                client_for_batch,
                                remote_directory_for_handler,
                                result,
                                ctx,
                            );
                        },
                    );
                }
                Ok(_) => {}
                Err(error) => {
                    log::warn!("server file browser file picker failed: {error}");
                }
            },
            FilePickerConfiguration::new().allow_multi_select(),
        );
    }

    fn choose_and_upload_folder(&mut self, remote_directory: String, ctx: &mut ViewContext<Self>) {
        let client = match self.transfer_client(ctx) {
            Ok(client) => client,
            Err(error) => {
                self.set_error(error, ctx);
                return;
            }
        };
        ctx.spawn(async {}, move |me, _, ctx| {
            me.open_upload_folder_picker(client, remote_directory, ctx);
        });
    }

    fn open_upload_folder_picker(
        &mut self,
        client: Arc<RemoteServerClient>,
        remote_directory: String,
        ctx: &mut ViewContext<Self>,
    ) {
        ctx.open_file_picker(
            move |result, ctx| match result {
                Ok(paths) if !paths.is_empty() => {
                    let local_paths = paths.into_iter().map(PathBuf::from).collect();
                    let client_for_batch = client.clone();
                    let remote_directory_for_collect = remote_directory.clone();
                    let remote_directory_for_handler = remote_directory.clone();
                    ctx.spawn(
                        async move {
                            collect_upload_tasks(local_paths, remote_directory_for_collect, true)
                        },
                        move |me, result, ctx| {
                            me.handle_collected_upload_tasks(
                                client_for_batch,
                                remote_directory_for_handler,
                                result,
                                ctx,
                            );
                        },
                    );
                }
                Ok(_) => {}
                Err(error) => {
                    log::warn!("server file browser folder picker failed: {error}");
                }
            },
            FilePickerConfiguration::new().folders_only(),
        );
    }

    fn choose_download_destination(&mut self, remote_path: String, ctx: &mut ViewContext<Self>) {
        let Some(entry) = self
            .entries
            .iter()
            .find(|entry| entry.path == remote_path)
            .cloned()
        else {
            return;
        };
        let client = match self.transfer_client(ctx) {
            Ok(client) => client,
            Err(error) => {
                self.set_error(error, ctx);
                return;
            }
        };
        self.start_download_from_entry(entry, client, ctx);
    }

    fn transfer_overall_summary(&self) -> Option<(usize, usize)> {
        let upload_total: usize = self
            .upload_batches
            .iter()
            .map(|batch| batch.tasks.len())
            .sum();
        let download_total: usize = self
            .download_batches
            .iter()
            .map(|batch| batch.tasks.len())
            .sum();
        let total = upload_total + download_total;
        if total == 0 {
            return None;
        }
        let upload_done = self
            .upload_batches
            .iter()
            .flat_map(|batch| &batch.tasks)
            .filter(|task| {
                matches!(
                    task.status,
                    UploadTaskStatus::Completed | UploadTaskStatus::Failed(_)
                )
            })
            .count();
        let download_done = self
            .download_batches
            .iter()
            .flat_map(|batch| &batch.tasks)
            .filter(|task| {
                matches!(
                    task.status,
                    DownloadTaskStatus::Completed
                        | DownloadTaskStatus::Overwritten
                        | DownloadTaskStatus::Skipped
                        | DownloadTaskStatus::Failed(_)
                )
            })
            .count();
        Some((upload_done + download_done, total))
    }

    fn render_upload_progress_button(
        &self,
        appearance: &crate::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let has_active_transfer = self.has_active_upload() || self.has_active_download();
        let icon_color = if has_active_transfer {
            theme.accent()
        } else {
            theme.sub_text_color(theme.background())
        };
        let icon_el = ConstrainedBox::new(Icon::ListOpen.to_warpui_icon(icon_color).finish())
            .with_width(TOOLBAR_ICON_SIZE)
            .with_height(TOOLBAR_ICON_SIZE)
            .finish();
        Hoverable::new(self.upload_progress_button.clone(), move |_| {
            Container::new(
                ConstrainedBox::new(icon_el)
                    .with_width(TOOLBAR_BUTTON_SIZE)
                    .with_height(TOOLBAR_BUTTON_SIZE)
                    .finish(),
            )
            .with_uniform_padding(2.0)
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)))
            .finish()
        })
        .with_cursor(Cursor::PointingHand)
        .on_click(|ctx, _, _| {
            ctx.dispatch_typed_action(ServerFileBrowserAction::ToggleUploadProgressPanel);
        })
        .finish()
    }

    fn render_upload_progress_panel(
        &self,
        appearance: &crate::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        let sub_text = theme.sub_text_color(theme.background());

        let title = Text::new(
            crate::t!("server-file-browser-transfer-progress-title"),
            appearance.ui_font_family(),
            13.0,
        )
        .with_color(theme.main_text_color(theme.background()).into())
        .finish();

        let mut header_row = Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(Shrinkable::new(1.0, Clipped::new(title).finish()).finish());

        if self.can_clear_completed_transfers()
            && (self.has_completed_upload_tasks() || self.has_completed_download_tasks())
        {
            let clear_label = crate::t!("server-file-browser-upload-clear-completed");
            header_row.add_child(
                Hoverable::new(self.clear_completed_uploads_button.clone(), move |_| {
                    Text::new_inline(clear_label.clone(), appearance.ui_font_family(), 11.0)
                        .with_color(theme.accent().into())
                        .finish()
                })
                .with_cursor(Cursor::PointingHand)
                .on_click(|ctx, _, _| {
                    ctx.dispatch_typed_action(ServerFileBrowserAction::ClearCompletedUploads);
                })
                .finish(),
            );
        }

        let mut column = Flex::column()
            .with_main_axis_size(MainAxisSize::Min)
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_child(header_row.finish());

        if let Some((done, total)) = self.transfer_overall_summary() {
            column.add_child(
                Container::new(
                    Text::new_inline(
                        crate::t!(
                            "server-file-browser-transfer-overall",
                            done = done,
                            total = total
                        ),
                        appearance.ui_font_family(),
                        11.0,
                    )
                    .with_color(sub_text.into())
                    .finish(),
                )
                .with_padding_top(4.0)
                .finish(),
            );
        }

        if let Some(batch) = self.active_upload_batch() {
            if batch.phase != UploadBatchPhase::Uploading {
                column.add_child(
                    Container::new(
                        Text::new_inline(
                            upload_batch_phase_label(batch.phase),
                            appearance.ui_font_family(),
                            11.0,
                        )
                        .with_color(sub_text.into())
                        .finish(),
                    )
                    .with_padding_top(4.0)
                    .finish(),
                );
            }
        }

        let upload_task_count: usize = self
            .upload_batches
            .iter()
            .map(|batch| batch.tasks.len())
            .sum();
        let download_task_count: usize = self
            .download_batches
            .iter()
            .map(|batch| batch.tasks.len())
            .sum();
        let total_tasks = upload_task_count + download_task_count;
        if total_tasks == 0 {
            column.add_child(
                Container::new(
                    Text::new_inline(
                        crate::t!("server-file-browser-transfer-progress-empty"),
                        appearance.ui_font_family(),
                        item_font_size(appearance),
                    )
                    .with_color(sub_text.into())
                    .finish(),
                )
                .with_padding_top(8.0)
                .finish(),
            );
        } else {
            let mut list = Flex::column().with_spacing(8.0);
            for batch in self.upload_batches.iter().rev() {
                for task in &batch.tasks {
                    list.add_child(render_transfer_task_row(
                        task.file_name.clone(),
                        upload_task_status_label(task, batch.phase),
                        upload_task_progress(task),
                        appearance,
                    ));
                }
            }
            for batch in self.download_batches.iter().rev() {
                for task in &batch.tasks {
                    list.add_child(render_transfer_task_row(
                        task.file_name.clone(),
                        download_task_status_label(task),
                        download_task_progress(task),
                        appearance,
                    ));
                }
            }
            column.add_child(
                Container::new(
                    ConstrainedBox::new(list.finish())
                        .with_max_height(UPLOAD_PROGRESS_PANEL_MAX_HEIGHT)
                        .finish(),
                )
                .with_padding_top(8.0)
                .finish(),
            );
        }

        let panel_body = Container::new(column.finish())
            .with_uniform_padding(12.0)
            .with_background(warpui::elements::Fill::Solid(
                theme.surface_2().into_solid(),
            ))
            .with_border(Border::all(1.0).with_border_color(theme.outline().into()))
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(6.0)))
            .finish();

        Dismiss::new(panel_body)
            .prevent_interaction_with_other_elements()
            .on_dismiss(|ctx, _app| {
                ctx.dispatch_typed_action(ServerFileBrowserAction::DismissUploadProgressPanel);
            })
            .finish()
    }

    fn render_toolbar(&self, appearance: &crate::appearance::Appearance) -> Box<dyn Element> {
        let theme = appearance.theme();
        let icon_color = theme.sub_text_color(theme.background());
        let make_btn = |icon: Icon,
                        state: MouseStateHandle,
                        action: ServerFileBrowserAction|
         -> Box<dyn Element> {
            let icon_el = ConstrainedBox::new(icon.to_warpui_icon(icon_color).finish())
                .with_width(TOOLBAR_ICON_SIZE)
                .with_height(TOOLBAR_ICON_SIZE)
                .finish();
            Hoverable::new(state, move |_| {
                Container::new(
                    ConstrainedBox::new(icon_el)
                        .with_width(TOOLBAR_BUTTON_SIZE)
                        .with_height(TOOLBAR_BUTTON_SIZE)
                        .finish(),
                )
                .with_uniform_padding(2.0)
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)))
                .finish()
            })
            .with_cursor(Cursor::PointingHand)
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(action.clone());
            })
            .finish()
        };

        Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(6.0)
            .with_child(
                Shrinkable::new(
                    1.0,
                    appearance
                        .ui_builder()
                        .text_input(self.path_editor.clone())
                        .with_style(UiComponentStyles {
                            height: Some(INPUT_HEIGHT),
                            padding: Some(Coords::uniform(6.0)),
                            background: Some(theme.surface_2().into()),
                            border_color: Some(theme.nonactive_ui_detail().into()),
                            border_width: Some(1.0),
                            border_radius: Some(CornerRadius::with_all(Radius::Pixels(4.0))),
                            font_size: Some(item_font_size(appearance)),
                            ..Default::default()
                        })
                        .build()
                        .finish(),
                )
                .finish(),
            )
            .with_child(make_btn(
                Icon::Refresh,
                self.refresh_button.clone(),
                ServerFileBrowserAction::Refresh,
            ))
            .with_child(make_btn(
                Icon::UploadCloud,
                self.upload_file_button.clone(),
                ServerFileBrowserAction::UploadFiles(self.current_path.clone()),
            ))
            .with_child(make_btn(
                Icon::Folder,
                self.upload_folder_button.clone(),
                ServerFileBrowserAction::UploadFolder(self.current_path.clone()),
            ))
            .with_child(self.render_upload_progress_button(appearance))
            .finish()
    }

    fn render_entries(
        &self,
        app: &AppContext,
        appearance: &crate::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        if self.host_id.is_none() {
            return self
                .render_status_text(crate::t!("server-file-browser-no-session"), appearance);
        } else if self.loading && self.entries.is_empty() {
            return self.render_status_text(crate::t!("server-file-browser-loading"), appearance);
        } else if self.entries.is_empty() {
            if self.is_remote_unavailable(app) {
                return self.render_status_text(
                    crate::t!("server-file-browser-connection-lost"),
                    appearance,
                );
            }
            if let Some(status) = &self.status {
                return self.render_status_text(status.clone(), appearance);
            }
            return self
                .render_status_text(crate::t!("server-file-browser-empty-directory"), appearance);
        }

        let entries = self.entries.clone();
        let selected_index = self.selected_index;
        let expanded_directories = self.expanded_directories.clone();
        let row_states = self.row_states.clone();
        let pending_rename_index = self.pending_rename_index;
        let rename_editor = self.rename_editor.clone();
        let uniform_list =
            UniformList::new(self.list_state.clone(), entries.len(), move |range, app| {
                let appearance = crate::appearance::Appearance::as_ref(app);
                range
                    .filter_map(|index| {
                        let entry = entries.get(index)?;
                        let state = row_states.get(&entry.path).cloned().unwrap_or_default();
                        Some(render_entry_row(
                            index,
                            entry,
                            selected_index == Some(index),
                            expanded_directories.contains(&entry.path),
                            pending_rename_index == Some(index),
                            &rename_editor,
                            state,
                            appearance,
                        ))
                    })
                    .collect::<Vec<_>>()
                    .into_iter()
            })
            .finish_scrollable();

        let scrollable = Shrinkable::new(
            1.0,
            Scrollable::vertical(
                self.scroll_state.clone(),
                uniform_list,
                ScrollbarWidth::Auto,
                theme.nonactive_ui_detail().into(),
                theme.active_ui_detail().into(),
                warpui::elements::Fill::None,
            )
            .with_overlayed_scrollbar()
            .finish(),
        )
        .finish();

        let mut col = Flex::column()
            .with_main_axis_size(MainAxisSize::Max)
            .with_child(scrollable);
        if let Some(status) = &self.status {
            col.add_child(
                Container::new(
                    Text::new_inline(status.clone(), appearance.ui_font_family(), 12.0)
                        .with_color(theme.sub_text_color(theme.background()).into())
                        .finish(),
                )
                .with_padding_top(10.0)
                .with_padding_left(ITEM_PADDING_HORIZONTAL)
                .with_padding_right(ITEM_PADDING_HORIZONTAL)
                .finish(),
            );
        }

        let content = Container::new(
            col.with_cross_axis_alignment(CrossAxisAlignment::Stretch)
                .finish(),
        )
        .with_horizontal_padding(PANEL_HORIZONTAL_PADDING - ITEM_PADDING_HORIZONTAL);

        content.finish()
    }

    fn render_status_text(
        &self,
        text: String,
        appearance: &crate::appearance::Appearance,
    ) -> Box<dyn Element> {
        let theme = appearance.theme();
        Container::new(
            Text::new_inline(
                text,
                appearance.ui_font_family(),
                item_font_size(appearance),
            )
            .with_color(theme.sub_text_color(theme.background()).into())
            .finish(),
        )
        .with_padding_top(20.0)
        .with_padding_bottom(20.0)
        .with_padding_left(ITEM_PADDING_HORIZONTAL)
        .with_padding_right(ITEM_PADDING_HORIZONTAL)
        .finish()
    }
}

#[allow(clippy::too_many_arguments)]
fn render_entry_row(
    index: usize,
    entry: &ServerFileBrowserEntry,
    is_selected: bool,
    is_expanded: bool,
    is_renaming: bool,
    rename_editor: &ViewHandle<EditorView>,
    state: MouseStateHandle,
    appearance: &crate::appearance::Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let icon_color = theme.sub_text_color(theme.background());
    let is_directory = entry.kind == FileSystemEntryKind::Directory;

    let chevron: Box<dyn Element> = if is_directory {
        let icon = if is_expanded {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        ConstrainedBox::new(icon.to_warpui_icon(icon_color).finish())
            .with_width(ITEM_ICON_SIZE)
            .with_height(ITEM_ICON_SIZE)
            .finish()
    } else {
        ConstrainedBox::new(Empty::new().finish())
            .with_width(ITEM_ICON_SIZE)
            .finish()
    };
    let icon = if is_directory {
        Icon::Folder
    } else {
        Icon::File
    };
    let icon_el = ConstrainedBox::new(icon.to_warpui_icon(icon_color).finish())
        .with_width(ITEM_ICON_SIZE)
        .with_height(ITEM_ICON_SIZE)
        .finish();
    let text_column = if is_renaming {
        Shrinkable::new(
            1.0,
            Dismiss::new(Clipped::new(ChildView::new(rename_editor).finish()).finish())
                .on_dismiss(|ctx, _app| {
                    ctx.dispatch_typed_action(ServerFileBrowserAction::DismissRenameEditor);
                })
                .finish(),
        )
        .finish()
    } else {
        let label = Text::new_inline(
            entry.name.clone(),
            appearance.ui_font_family(),
            item_font_size(appearance),
        )
        .with_color(theme.main_text_color(theme.background()).into())
        .finish();

        let mut metadata_parts = Vec::new();
        if let Some(size) = entry.size_bytes {
            metadata_parts.push(format_file_size(size));
        }
        if let Some(epoch_millis) = entry.modified_epoch_millis {
            if let Some(formatted) = format_modified_epoch_millis(epoch_millis) {
                metadata_parts.push(formatted);
            }
        }
        let metadata = (!metadata_parts.is_empty()).then(|| {
            Text::new_inline(
                metadata_parts.join(" · "),
                appearance.ui_font_family(),
                11.0,
            )
            .with_color(theme.sub_text_color(theme.background()).into())
            .finish()
        });

        let mut col = Flex::column()
            .with_main_axis_size(MainAxisSize::Min)
            .with_child(label);
        if let Some(metadata) = metadata {
            col.add_child(metadata);
        }
        col.finish()
    };

    let row = Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(ITEM_ICON_TEXT_SPACING)
        .with_child(
            ConstrainedBox::new(Empty::new().finish())
                .with_width(entry.depth as f32 * 16.0)
                .finish(),
        )
        .with_child(chevron)
        .with_child(icon_el)
        .with_child(Shrinkable::new(1.0, text_column).finish())
        .finish();

    let mut hoverable = Hoverable::new(state, move |_| {
        let mut container = Container::new(row)
            .with_padding_top(ITEM_PADDING_VERTICAL)
            .with_padding_bottom(ITEM_PADDING_VERTICAL)
            .with_padding_left(ITEM_PADDING_HORIZONTAL)
            .with_padding_right(ITEM_PADDING_HORIZONTAL)
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)));
        if let Some(fill) =
            ItemHighlightState::from_flags(is_selected, false).background_color(appearance)
        {
            container = container.with_background(fill);
        }
        container.finish()
    });
    if !is_renaming {
        hoverable = hoverable
            .with_cursor(Cursor::PointingHand)
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(ServerFileBrowserAction::ClickEntry(index));
            })
            .on_double_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(ServerFileBrowserAction::OpenEntry(index));
            })
            .on_right_click(move |ctx, _, position| {
                let offset = match ctx.element_position_by_id(CONTEXT_MENU_POSITION_ID) {
                    Some(bounds) => position - bounds.origin(),
                    None => position,
                };
                ctx.dispatch_typed_action(ServerFileBrowserAction::OpenContextMenu {
                    index,
                    position: offset,
                });
            });
    }
    let hoverable = hoverable.finish();

    Container::new(hoverable).finish()
}

impl Entity for ServerFileBrowserView {
    type Event = ServerFileBrowserEvent;
}

impl TypedActionView for ServerFileBrowserView {
    type Action = ServerFileBrowserAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            ServerFileBrowserAction::Refresh => self.refresh_directory_tree(ctx),
            ServerFileBrowserAction::JumpToPath => self.jump_to_editor_path(ctx),
            ServerFileBrowserAction::ClickEntry(index) => {
                ctx.focus_self();
                self.click_entry(*index, ctx);
            }
            ServerFileBrowserAction::OpenEntry(index) => {
                ctx.focus_self();
                self.open_index(*index, ctx);
            }
            ServerFileBrowserAction::ToggleDirectory(path) => {
                self.toggle_directory(path.clone(), ctx)
            }
            ServerFileBrowserAction::SelectPreviousItem => self.select_previous_item(ctx),
            ServerFileBrowserAction::SelectNextItem => self.select_next_item(ctx),
            ServerFileBrowserAction::ExpandSelectedItem => self.expand_selected_item(ctx),
            ServerFileBrowserAction::CollapseSelectedItem => self.collapse_selected_item(ctx),
            ServerFileBrowserAction::ExecuteSelectedItem => self.execute_selected_item(ctx),
            ServerFileBrowserAction::OpenContextMenu { index, position } => {
                self.open_context_menu(*index, *position, ctx);
            }
            ServerFileBrowserAction::DismissContextMenu => self.dismiss_context_menu(ctx),
            ServerFileBrowserAction::CopyPath(path) => self.copy_path(path.clone(), ctx),
            ServerFileBrowserAction::CopyName(name) => self.copy_name(name.clone(), ctx),
            ServerFileBrowserAction::CdToTerminal(path) => {
                self.dismiss_context_menu(ctx);
                ctx.emit(ServerFileBrowserEvent::CdToDirectory { path: path.clone() });
            }
            ServerFileBrowserAction::Download(path) => {
                self.dismiss_context_menu(ctx);
                self.choose_download_destination(path.clone(), ctx);
            }
            ServerFileBrowserAction::UploadFiles(path) => {
                self.dismiss_context_menu(ctx);
                self.choose_and_upload_files(path.clone(), ctx);
            }
            ServerFileBrowserAction::UploadFolder(path) => {
                self.dismiss_context_menu(ctx);
                self.choose_and_upload_folder(path.clone(), ctx);
            }
            ServerFileBrowserAction::CreateFile(path) => {
                self.create_new_entry(path.clone(), NewRemoteEntryKind::File, ctx);
            }
            ServerFileBrowserAction::CreateFolder(path) => {
                self.create_new_entry(path.clone(), NewRemoteEntryKind::Directory, ctx);
            }
            ServerFileBrowserAction::RenameEntry(index) => self.start_rename(*index, ctx),
            ServerFileBrowserAction::DeleteEntry(index) => self.confirm_delete(*index, ctx),
            ServerFileBrowserAction::CommitRename => self.commit_rename(ctx),
            ServerFileBrowserAction::CancelRename => self.cancel_rename(ctx),
            ServerFileBrowserAction::DismissRenameEditor => self.commit_rename(ctx),
            ServerFileBrowserAction::ToggleUploadProgressPanel => {
                self.toggle_upload_progress_panel(ctx)
            }
            ServerFileBrowserAction::DismissUploadProgressPanel => {
                self.dismiss_upload_progress_panel(ctx)
            }
            ServerFileBrowserAction::ClearCompletedUploads => self.clear_completed_uploads(ctx),
        }
    }
}

impl View for ServerFileBrowserView {
    fn ui_name() -> &'static str {
        "ServerFileBrowserView"
    }

    fn on_focus(&mut self, focus_ctx: &FocusContext, ctx: &mut ViewContext<Self>) {
        if focus_ctx.is_self_focused() {
            if self.selected_index.is_none() && !self.entries.is_empty() {
                self.selected_index = Some(0);
            }
            ctx.notify();
        }
    }

    fn on_blur(&mut self, blur_ctx: &BlurContext, ctx: &mut ViewContext<Self>) {
        if blur_ctx.is_self_blurred() {
            ctx.notify();
        }
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = crate::appearance::Appearance::as_ref(app);
        let toolbar = Container::new(self.render_toolbar(appearance))
            .with_uniform_padding(8.0)
            .finish();
        let entries = Shrinkable::new(1.0, self.render_entries(app, appearance)).finish();
        let panel = SavePosition::new(
            Container::new(
                Flex::column()
                    .with_main_axis_size(MainAxisSize::Max)
                    .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .with_child(toolbar)
                    .with_child(entries)
                    .finish(),
            )
            .finish(),
            CONTEXT_MENU_POSITION_ID,
        )
        .finish();

        let mut stack = Stack::new();
        stack.add_child(panel);
        if let Some(position) = self.context_menu_position {
            stack.add_positioned_overlay_child(
                ChildView::new(&self.context_menu).finish(),
                OffsetPositioning::offset_from_parent(
                    position,
                    ParentOffsetBounds::WindowByPosition,
                    ParentAnchor::TopLeft,
                    ChildAnchor::TopLeft,
                ),
            );
        }
        if self.upload_progress_panel_open {
            stack.add_positioned_overlay_child(
                SavePosition::new(
                    self.render_upload_progress_panel(appearance),
                    UPLOAD_PROGRESS_PANEL_POSITION,
                )
                .finish(),
                OffsetPositioning::offset_from_parent(
                    Vector2F::new(0.0, UPLOAD_PROGRESS_PANEL_TOP_OFFSET),
                    ParentOffsetBounds::ParentBySize,
                    ParentAnchor::TopLeft,
                    ChildAnchor::TopLeft,
                ),
            );
        }
        let context_menu_open = self.context_menu_position.is_some();
        let mut root = EventHandler::new(stack.finish());
        // Non-keybound KeyDown events are dispatched on the full element tree. Only handle
        // navigation keys when this panel has focus (e.g. not while typing in the terminal).
        let is_focused = self
            .view_handle
            .upgrade(app)
            .is_some_and(|handle| handle.is_focused(app));
        if is_focused {
            root = root.on_keydown(move |ctx, _app, keystroke| {
                if context_menu_open {
                    return DispatchEventResult::PropagateToParent;
                }
                match keystroke.normalized().as_str() {
                    "up" => {
                        ctx.dispatch_typed_action(ServerFileBrowserAction::SelectPreviousItem);
                        DispatchEventResult::StopPropagation
                    }
                    "down" => {
                        ctx.dispatch_typed_action(ServerFileBrowserAction::SelectNextItem);
                        DispatchEventResult::StopPropagation
                    }
                    "right" => {
                        ctx.dispatch_typed_action(ServerFileBrowserAction::ExpandSelectedItem);
                        DispatchEventResult::StopPropagation
                    }
                    "left" => {
                        ctx.dispatch_typed_action(ServerFileBrowserAction::CollapseSelectedItem);
                        DispatchEventResult::StopPropagation
                    }
                    "enter" => {
                        ctx.dispatch_typed_action(ServerFileBrowserAction::ExecuteSelectedItem);
                        DispatchEventResult::StopPropagation
                    }
                    "escape" => {
                        ctx.dispatch_typed_action(ServerFileBrowserAction::DismissContextMenu);
                        DispatchEventResult::StopPropagation
                    }
                    _ => DispatchEventResult::PropagateToParent,
                }
            });
        }
        root.finish()
    }
}

fn entries_with_depth(
    mut entries: Vec<ServerFileBrowserEntry>,
    depth: usize,
) -> Vec<ServerFileBrowserEntry> {
    for entry in &mut entries {
        entry.depth = depth;
    }
    entries
}

fn rebuild_entries_from(
    entries: Vec<ServerFileBrowserEntry>,
    expanded_directories: &HashSet<String>,
    loaded_directories: &HashMap<String, Vec<ServerFileBrowserEntry>>,
) -> Vec<ServerFileBrowserEntry> {
    let roots = entries
        .into_iter()
        .filter(|entry| entry.depth == 0)
        .collect();
    let mut rebuilt = Vec::new();
    append_entries_from(
        roots,
        expanded_directories,
        loaded_directories,
        &mut rebuilt,
    );
    rebuilt
}

fn append_entries_from(
    entries: Vec<ServerFileBrowserEntry>,
    expanded_directories: &HashSet<String>,
    loaded_directories: &HashMap<String, Vec<ServerFileBrowserEntry>>,
    out: &mut Vec<ServerFileBrowserEntry>,
) {
    for entry in entries {
        let path = entry.path.clone();
        out.push(entry);
        if expanded_directories.contains(&path) {
            if let Some(children) = loaded_directories.get(&path) {
                append_entries_from(
                    children.clone(),
                    expanded_directories,
                    loaded_directories,
                    out,
                );
            }
        }
    }
}

fn previous_index(selected_index: Option<usize>, len: usize) -> Option<usize> {
    if len == 0 {
        None
    } else {
        Some(selected_index.unwrap_or(0).saturating_sub(1))
    }
}

fn next_index(selected_index: Option<usize>, len: usize) -> Option<usize> {
    if len == 0 {
        None
    } else {
        Some((selected_index.unwrap_or(0) + 1).min(len - 1))
    }
}

fn selected_index_after_rebuild(
    entries: &[ServerFileBrowserEntry],
    selected_path: Option<&str>,
    fallback_index: Option<usize>,
) -> Option<usize> {
    selected_path
        .and_then(|path| entries.iter().position(|entry| entry.path == path))
        .or_else(|| {
            (!entries.is_empty()).then_some(
                fallback_index
                    .unwrap_or(0)
                    .min(entries.len().saturating_sub(1)),
            )
        })
}

enum DirectoryListingSource {
    Client(Arc<RemoteServerClient>),
    Session(Arc<Session>),
}

struct DirectoryTreeReload {
    current_path: String,
    root_entries: Vec<ServerFileBrowserEntry>,
    loaded_directories: HashMap<String, Vec<ServerFileBrowserEntry>>,
    expanded_directories: HashSet<String>,
}

async fn list_directory_with_source(
    source: &DirectoryListingSource,
    path: String,
) -> Result<(String, Vec<ServerFileBrowserEntry>), String> {
    match source {
        DirectoryListingSource::Client(client) => list_directory(client.clone(), path).await,
        DirectoryListingSource::Session(session) => {
            list_directory_via_session(session.clone(), path).await
        }
    }
}

async fn fetch_directory_listings_selective(
    source: DirectoryListingSource,
    directories: HashSet<String>,
    depth_by_path: HashMap<String, usize>,
) -> Result<Vec<(String, Vec<ServerFileBrowserEntry>, usize)>, String> {
    let mut updates = Vec::new();
    for directory in directories {
        let depth = depth_by_path.get(&directory).copied().unwrap_or(1);
        let (canonical_path, entries) =
            list_directory_with_source(&source, directory.clone()).await?;
        updates.push((canonical_path, entries, depth));
    }
    Ok(updates)
}

async fn reload_directory_tree(
    source: DirectoryListingSource,
    current_path: String,
    expanded_directories: HashSet<String>,
    depth_by_path: HashMap<String, usize>,
) -> Result<DirectoryTreeReload, String> {
    let (current_path, root_entries) = list_directory_with_source(&source, current_path).await?;

    let mut loaded_directories = HashMap::new();
    let mut still_expanded = HashSet::new();
    for directory_path in expanded_directories {
        let depth = depth_by_path.get(&directory_path).copied().unwrap_or(1);
        match list_directory_with_source(&source, directory_path.clone()).await {
            Ok((canonical_path, entries)) => {
                still_expanded.insert(canonical_path.clone());
                loaded_directories.insert(canonical_path, entries_with_depth(entries, depth));
            }
            Err(_) => {
                // The folder may have been removed or is no longer accessible.
            }
        }
    }

    Ok(DirectoryTreeReload {
        current_path,
        root_entries,
        loaded_directories,
        expanded_directories: still_expanded,
    })
}

async fn resolve_path(
    client: Arc<RemoteServerClient>,
    path: String,
) -> Result<ResolvedRemotePath, String> {
    let response = client
        .resolve_path(path)
        .await
        .map_err(|error| error.to_string())?;
    match response.result {
        Some(resolve_path_response::Result::Success(success)) => {
            let kind =
                FileSystemEntryKind::try_from(success.kind).unwrap_or(FileSystemEntryKind::Other);
            Ok(ResolvedRemotePath {
                canonical_path: success.canonical_path,
                kind,
            })
        }
        Some(resolve_path_response::Result::Error(error)) => Err(error.message),
        Some(resolve_path_response::Result::NotFound(not_found)) => Err(not_found.message),
        None => Err(crate::t!("server-file-browser-empty-response")),
    }
}

async fn list_directory(
    client: Arc<RemoteServerClient>,
    path: String,
) -> Result<(String, Vec<ServerFileBrowserEntry>), String> {
    let response = client
        .list_directory(path)
        .await
        .map_err(|error| error.to_string())?;
    match response.result {
        Some(list_directory_response::Result::Success(success)) => {
            let canonical_path = success.canonical_path;
            let mut entries = Vec::with_capacity(success.entries.len());
            for entry in success.entries {
                // Backward-compatible with old server: the `kind` field is new to the protocol.
                // Old servers return `FileSystemEntryKind::Unspecified`, which cannot be directly
                // downgraded to `Other`, or double-clicking a directory will wrongly enter the
                // ResolvePath (unsupported by old server) flow and error. Here, fall back to the old
                // `is_dir` field when `Unspecified`; unknown kinds (possibly new variants in future servers)
                // are categorized as `Other`, avoiding misclassification from guessing based on `is_dir`.
                let kind = match FileSystemEntryKind::try_from(entry.kind) {
                    Ok(FileSystemEntryKind::Unspecified) => {
                        if entry.is_dir {
                            FileSystemEntryKind::Directory
                        } else {
                            FileSystemEntryKind::File
                        }
                    }
                    Ok(kind) => kind,
                    Err(_) => FileSystemEntryKind::Other,
                };
                entries.push(ServerFileBrowserEntry {
                    path: join_remote_path(&canonical_path, &entry.name),
                    name: entry.name,
                    kind,
                    size_bytes: entry.size_bytes,
                    modified_epoch_millis: entry.modified_epoch_millis,
                    depth: 0,
                });
            }
            Ok((canonical_path, entries))
        }
        Some(list_directory_response::Result::Error(error)) => Err(error.message),
        None => Err(crate::t!("server-file-browser-empty-response")),
    }
}

/// Fallback directory listing via `Session::execute_command` when the
/// remote server daemon is not installed.
async fn list_directory_via_session(
    session: Arc<Session>,
    path: String,
) -> Result<(String, Vec<ServerFileBrowserEntry>), String> {
    let escaped = warp_util::path::ShellFamily::Posix.shell_escape(&path);
    let script = format!(
        "cd {escaped} && find . -maxdepth 1 -type d -print0 && printf '\\000' && find . -maxdepth 1 -not -type d -print0"
    );
    let output = session
        .execute_command(&script, None, None, ExecuteCommandOptions::default())
        .await
        .map_err(|e| format!("{e:#}"))?;

    if output.status != CommandExitStatus::Success {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("ls failed: {}", stderr.trim()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut parts = stdout.split('\0');
    // Directories come first, separated from files by an empty entry
    // (double null). Find the separator.
    let mut dirs: Vec<&str> = Vec::new();
    let mut files: Vec<&str> = Vec::new();
    let mut found_separator = false;
    for part in parts.by_ref() {
        if part.is_empty() {
            found_separator = true;
            break;
        }
        if part != "." {
            dirs.push(part);
        }
    }
    if found_separator {
        for part in parts {
            if !part.is_empty() {
                files.push(part);
            }
        }
    }

    let mut entries = Vec::with_capacity(dirs.len() + files.len());
    // Canonical path: if the path is relative, use it as-is (the remote
    // host may not support canonicalize).
    let canonical_path = path.clone();
    for name in dirs {
        let name = Path::new(name)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(name)
            .to_string();
        entries.push(ServerFileBrowserEntry {
            path: join_remote_path(&canonical_path, &name),
            name,
            kind: FileSystemEntryKind::Directory,
            size_bytes: None,
            modified_epoch_millis: None,
            depth: 0,
        });
    }
    for name in files {
        let name = Path::new(name)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(name)
            .to_string();
        entries.push(ServerFileBrowserEntry {
            path: join_remote_path(&canonical_path, &name),
            name,
            kind: FileSystemEntryKind::File,
            size_bytes: None,
            modified_epoch_millis: None,
            depth: 0,
        });
    }
    // Sort alphabetically, directories first.
    entries.sort_by(|a, b| {
        let a_is_dir = a.kind == FileSystemEntryKind::Directory;
        let b_is_dir = b.kind == FileSystemEntryKind::Directory;
        b_is_dir.cmp(&a_is_dir).then_with(|| a.name.cmp(&b.name))
    });
    Ok((canonical_path, entries))
}

/// Fallback path resolution via `Session::execute_command`.
async fn resolve_path_via_session(
    session: Arc<Session>,
    path: String,
) -> Result<ResolvedRemotePath, String> {
    let escaped = warp_util::path::ShellFamily::Posix.shell_escape(&path);
    // Use a single stat command to determine file type.
    let script = format!(
        "if [ -d {escaped} ]; then echo d; elif [ -f {escaped} ]; then echo f; elif [ -L {escaped} ]; then echo l; else echo o; fi"
    );
    let output = session
        .execute_command(&script, None, None, ExecuteCommandOptions::default())
        .await
        .map_err(|e| format!("{e:#}"))?;

    if output.status != CommandExitStatus::Success {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("stat failed: {}", stderr.trim()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let kind = match stdout.as_str() {
        "d" => FileSystemEntryKind::Directory,
        "f" => FileSystemEntryKind::File,
        "l" => FileSystemEntryKind::Symlink,
        _ => FileSystemEntryKind::Other,
    };

    Ok(ResolvedRemotePath {
        canonical_path: path,
        kind,
    })
}

#[derive(Clone)]
struct ResolvedRemotePath {
    canonical_path: String,
    kind: FileSystemEntryKind,
}

fn collect_upload_tasks(
    local_paths: Vec<PathBuf>,
    remote_directory: String,
    preserve_directory_root: bool,
) -> Result<(Vec<PendingUploadFile>, Vec<String>), String> {
    let mut files = Vec::new();
    let mut directory_roots = Vec::new();
    for local_path in local_paths {
        let metadata = std::fs::symlink_metadata(&local_path).map_err(|error| {
            crate::t!(
                "server-file-browser-operation-failed",
                error = format!("{}: {error}", local_path.display())
            )
        })?;
        let file_type = metadata.file_type();
        if file_type.is_symlink() {
            return Err(unsupported_transfer_entry(
                &local_path.display().to_string(),
            ));
        }
        if file_type.is_dir() {
            let root_name = local_path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| "upload".to_string());
            let root_remote = if preserve_directory_root {
                let root = join_remote_path(&remote_directory, &root_name);
                directory_roots.push(root.clone());
                root
            } else {
                remote_directory.clone()
            };
            for entry in WalkDir::new(&local_path) {
                let entry = entry.map_err(|error| {
                    crate::t!(
                        "server-file-browser-operation-failed",
                        error = error.to_string()
                    )
                })?;
                let path = entry.path();
                let relative = path.strip_prefix(&local_path).map_err(|error| {
                    crate::t!(
                        "server-file-browser-operation-failed",
                        error = error.to_string()
                    )
                })?;
                if relative.as_os_str().is_empty() {
                    if !entry.file_type().is_dir() {
                        return Err(unsupported_transfer_entry(&path.display().to_string()));
                    }
                    continue;
                }
                let entry_type = entry.file_type();
                if entry_type.is_dir() {
                    let relative_str = relative.to_string_lossy().to_string();
                    directory_roots.push(join_remote_path(&root_remote, &relative_str));
                    continue;
                }
                if entry_type.is_symlink() || !entry_type.is_file() {
                    return Err(unsupported_transfer_entry(&path.display().to_string()));
                }
                let entry_metadata = entry.metadata().map_err(|error| {
                    crate::t!(
                        "server-file-browser-operation-failed",
                        error = format!("{}: {error}", path.display())
                    )
                })?;
                let relative_str = relative.to_string_lossy().to_string();
                let final_remote_path = join_remote_path(&root_remote, &relative_str);
                let display_name = if preserve_directory_root {
                    format!("{root_name}/{relative_str}")
                } else {
                    relative_str
                };
                files.push(PendingUploadFile {
                    local_path: path.to_path_buf(),
                    final_remote_path,
                    display_name,
                    total_bytes: entry_metadata.len(),
                });
            }
        } else if file_type.is_file() {
            let Some(name) = local_path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
            else {
                continue;
            };
            let final_remote_path = join_remote_path(&remote_directory, &name);
            files.push(PendingUploadFile {
                local_path,
                final_remote_path,
                display_name: name,
                total_bytes: metadata.len(),
            });
        } else {
            return Err(unsupported_transfer_entry(
                &local_path.display().to_string(),
            ));
        }
    }
    dedupe_pending_upload_files(&mut files);
    directory_roots.sort();
    directory_roots.dedup();
    Ok((files, directory_roots))
}

fn dedupe_pending_upload_files(files: &mut Vec<PendingUploadFile>) {
    let mut seen = HashSet::new();
    files.retain(|file| seen.insert(file.final_remote_path.clone()));
}

async fn create_remote_entry(
    client: Arc<RemoteServerClient>,
    remote_directory: String,
    kind: NewRemoteEntryKind,
) -> Result<ServerFileBrowserEntry, String> {
    let (canonical_directory, entries) = list_directory(client.clone(), remote_directory).await?;
    let base_name = match kind {
        NewRemoteEntryKind::File => crate::t!("server-file-browser-default-file-name"),
        NewRemoteEntryKind::Directory => crate::t!("server-file-browser-default-folder-name"),
    };
    let name = next_available_entry_name(&base_name, &entries);
    let path = join_remote_path(&canonical_directory, &name);
    match kind {
        NewRemoteEntryKind::File => create_remote_file(client, path.clone()).await?,
        NewRemoteEntryKind::Directory => create_remote_directory(client, path.clone()).await?,
    }
    Ok(ServerFileBrowserEntry {
        name,
        path,
        kind: match kind {
            NewRemoteEntryKind::File => FileSystemEntryKind::File,
            NewRemoteEntryKind::Directory => FileSystemEntryKind::Directory,
        },
        size_bytes: Some(0),
        modified_epoch_millis: None,
        depth: 0,
    })
}

fn next_available_entry_name(base_name: &str, entries: &[ServerFileBrowserEntry]) -> String {
    let existing_names: HashSet<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    if !existing_names.contains(base_name) {
        return base_name.to_string();
    }
    for suffix in 2.. {
        let candidate = format!("{base_name} {suffix}");
        if !existing_names.contains(candidate.as_str()) {
            return candidate;
        }
    }
    unreachable!("unbounded suffix search must find an available name")
}

async fn create_remote_file(
    client: Arc<RemoteServerClient>,
    remote_path: String,
) -> Result<(), String> {
    let response = client
        .write_file_chunk(remote_path, 0, Vec::new(), true, None)
        .await
        .map_err(|error| error.to_string())?;
    match response.result {
        Some(write_file_chunk_response::Result::Success(_)) => Ok(()),
        Some(write_file_chunk_response::Result::Error(error)) => Err(error.message),
        None => Ok(()),
    }
}

async fn create_remote_directory(
    client: Arc<RemoteServerClient>,
    remote_path: String,
) -> Result<(), String> {
    let response = client
        .create_directory(remote_path)
        .await
        .map_err(|error| error.to_string())?;
    match response.result {
        Some(create_directory_response::Result::Success(_)) => Ok(()),
        Some(create_directory_response::Result::Error(error)) => Err(error.message),
        None => Err(crate::t!("server-file-browser-empty-response")),
    }
}

async fn upload_file_with_progress(
    remote_file: Arc<SafeRemoteFileHandle>,
    local_path: PathBuf,
    expected_bytes: u64,
    uploaded_bytes: Arc<AtomicU64>,
) -> Result<(), String> {
    let file = open_local_regular_file(&local_path).map_err(|error| {
        crate::t!(
            "server-file-browser-operation-failed",
            error = format!("{}: {error}", local_path.display())
        )
    })?;
    let initial_snapshot = LocalUploadSourceSnapshot::from_metadata(
        &file.metadata().map_err(|error| error.to_string())?,
    );
    if initial_snapshot.length != expected_bytes {
        return Err(upload_source_changed_error(&local_path));
    }
    let mut file = tokio::fs::File::from_std(file);
    let client = remote_file.client.clone();
    let handle_id = remote_file.handle_id.clone();
    let streamed_bytes = stream_upload_reader(
        &mut file,
        TRANSFER_CHUNK_BYTES as usize,
        &uploaded_bytes,
        move |bytes| {
            let client = client.clone();
            let handle_id = handle_id.clone();
            async move {
                expect_safe_file_mutation(
                    safe_file_operation(
                        &client,
                        String::new(),
                        safe_file_request::Operation::WriteHandle(SafeFileWriteHandle {
                            handle_id,
                            bytes,
                        }),
                    )
                    .await?,
                )
            }
        },
    )
    .await?;
    let final_snapshot = LocalUploadSourceSnapshot::from_metadata(
        &file.metadata().await.map_err(|error| error.to_string())?,
    );
    validate_upload_source_snapshot(
        &local_path,
        expected_bytes,
        streamed_bytes,
        &initial_snapshot,
        &final_snapshot,
    )?;
    expect_safe_file_mutation(
        safe_file_operation(
            &remote_file.client,
            String::new(),
            safe_file_request::Operation::FlushHandle(SafeFileFlushHandle {
                handle_id: remote_file.handle_id.clone(),
            }),
        )
        .await?,
    )?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LocalUploadSourceSnapshot {
    // The opened file handle anchors path replacements to the selected object;
    // length or modification changes on that object are rejected before flush.
    length: u64,
    modified: Option<std::time::SystemTime>,
}

impl LocalUploadSourceSnapshot {
    fn from_metadata(metadata: &std::fs::Metadata) -> Self {
        Self {
            length: metadata.len(),
            modified: metadata.modified().ok(),
        }
    }
}

fn validate_upload_source_snapshot(
    path: &Path,
    expected_bytes: u64,
    streamed_bytes: u64,
    initial: &LocalUploadSourceSnapshot,
    current: &LocalUploadSourceSnapshot,
) -> Result<(), String> {
    if initial.length != expected_bytes || streamed_bytes != expected_bytes || initial != current {
        return Err(upload_source_changed_error(path));
    }
    Ok(())
}

fn upload_source_changed_error(path: &Path) -> String {
    crate::t!(
        "server-file-browser-operation-failed",
        error = format!("upload source changed during transfer: {}", path.display())
    )
}

async fn stream_upload_reader<R, W, F>(
    reader: &mut R,
    chunk_bytes: usize,
    uploaded_bytes: &AtomicU64,
    mut write_chunk: W,
) -> Result<u64, String>
where
    R: tokio::io::AsyncRead + Unpin,
    W: FnMut(Vec<u8>) -> F,
    F: std::future::Future<Output = Result<(), String>>,
{
    use tokio::io::AsyncReadExt as _;

    if chunk_bytes == 0 {
        return Err("Upload chunk size must be positive".to_string());
    }
    let mut offset = 0_u64;
    loop {
        let mut chunk = vec![0; chunk_bytes];
        let read = reader
            .read(&mut chunk)
            .await
            .map_err(|error| error.to_string())?;
        if read == 0 {
            return Ok(offset);
        }
        chunk.truncate(read);
        write_chunk(chunk).await?;
        offset = offset
            .checked_add(read as u64)
            .ok_or_else(|| "Upload byte count overflow".to_string())?;
        uploaded_bytes.store(offset, Ordering::Relaxed);
    }
}

fn open_local_regular_file(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;

        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;

        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    if !file.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "transfer source is not a regular file",
        ));
    }
    Ok(file)
}

fn build_download_tasks(
    files: Vec<PendingDownloadFile>,
    conflicts: &[DownloadConflict],
    overwrite: bool,
) -> Vec<ServerFileDownloadTask> {
    files
        .into_iter()
        .map(|file| {
            let conflict = conflicts
                .iter()
                .find(|conflict| conflict.local_path == file.local_path);
            let conflict_policy = if overwrite {
                conflict
                    .map(|conflict| DownloadConflictPolicy::Overwrite(conflict.identity.clone()))
                    .unwrap_or(DownloadConflictPolicy::NoReplace)
            } else {
                DownloadConflictPolicy::NoReplace
            };
            let status = if !overwrite && conflict.is_some() {
                DownloadTaskStatus::Skipped
            } else {
                DownloadTaskStatus::Pending
            };
            ServerFileDownloadTask {
                remote_path: file.remote_path,
                local_path: file.local_path,
                file_name: file.display_name,
                total_bytes: file.total_bytes,
                downloaded_bytes: Arc::new(AtomicU64::new(0)),
                conflict_policy,
                status,
            }
        })
        .collect()
}

fn scan_local_download_conflicts(
    files: &[PendingDownloadFile],
) -> Result<Vec<DownloadConflict>, String> {
    let mut conflicts = Vec::new();
    for file in files {
        let Some(identity) = local_download_target_identity(&file.local_path)? else {
            continue;
        };
        if matches!(
            identity.kind,
            LocalDownloadTargetKind::Directory | LocalDownloadTargetKind::Other
        ) {
            return Err(crate::t!(
                "server-file-browser-operation-failed",
                error = format!(
                    "download destination is not a regular file or symlink: {}",
                    file.local_path.display()
                )
            ));
        }
        conflicts.push(DownloadConflict {
            local_path: file.local_path.clone(),
            display_name: file.display_name.clone(),
            identity,
        });
    }
    Ok(conflicts)
}

fn format_download_conflict_summary(conflicts: &[DownloadConflict]) -> String {
    let mut lines = conflicts
        .iter()
        .take(8)
        .map(|conflict| format!("• {}", conflict.display_name))
        .collect::<Vec<_>>();
    if conflicts.len() > 8 {
        let remaining = i32::try_from(conflicts.len() - 8).unwrap_or(i32::MAX);
        lines.push(crate::t!(
            "server-file-browser-upload-conflict-more",
            count = remaining
        ));
    }
    format!(
        "{}\n\n{}",
        crate::t!("server-file-browser-download-conflict-info"),
        lines.join("\n")
    )
}

fn local_download_target_identity(
    path: &Path,
) -> Result<Option<LocalDownloadTargetIdentity>, String> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(crate::t!(
                "server-file-browser-operation-failed",
                error = format!("{}: {error}", path.display())
            ));
        }
    };
    let file_type = metadata.file_type();
    let kind = if file_type.is_file() {
        LocalDownloadTargetKind::File
    } else if file_type.is_dir() {
        LocalDownloadTargetKind::Directory
    } else if file_type.is_symlink() {
        LocalDownloadTargetKind::Symlink
    } else {
        LocalDownloadTargetKind::Other
    };
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt as _;
    #[cfg(windows)]
    use std::os::windows::fs::MetadataExt as _;

    Ok(Some(LocalDownloadTargetIdentity {
        kind,
        length: metadata.len(),
        modified: metadata.modified().ok(),
        #[cfg(unix)]
        device: metadata.dev(),
        #[cfg(unix)]
        inode: metadata.ino(),
        #[cfg(windows)]
        volume_serial_number: metadata.volume_serial_number(),
        #[cfg(windows)]
        file_index: metadata.file_index(),
    }))
}

fn download_task_progress(task: &ServerFileDownloadTask) -> f32 {
    match &task.status {
        DownloadTaskStatus::Pending => 0.0,
        DownloadTaskStatus::Completed | DownloadTaskStatus::Overwritten => 1.0,
        DownloadTaskStatus::Failed(_) | DownloadTaskStatus::Skipped => 0.0,
        DownloadTaskStatus::Downloading => {
            if task.total_bytes == 0 {
                0.0
            } else {
                let downloaded = task.downloaded_bytes.load(Ordering::Relaxed);
                (downloaded as f32 / task.total_bytes as f32).clamp(0.0, 1.0)
            }
        }
    }
}

fn download_task_status_label(task: &ServerFileDownloadTask) -> String {
    match &task.status {
        DownloadTaskStatus::Pending => crate::t!("server-file-browser-download-status-pending"),
        DownloadTaskStatus::Downloading => {
            let percent = (download_task_progress(task) * 100.0).round() as u32;
            crate::t!(
                "server-file-browser-download-status-downloading",
                percent = percent
            )
        }
        DownloadTaskStatus::Completed => crate::t!("server-file-browser-download-status-completed"),
        DownloadTaskStatus::Overwritten => {
            crate::t!("server-file-browser-download-status-overwritten")
        }
        DownloadTaskStatus::Skipped => crate::t!("server-file-browser-download-status-skipped"),
        DownloadTaskStatus::Failed(error) => {
            crate::t!(
                "server-file-browser-download-status-failed",
                error = error.clone()
            )
        }
    }
}

fn render_transfer_task_row(
    file_name: String,
    status_label: String,
    progress: f32,
    appearance: &crate::appearance::Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_text = theme.sub_text_color(theme.background());
    let progress_bar =
        render_flex_progress_bar(progress, theme.accent().into(), theme.background().into());
    Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_child(
            Clipped::new(
                Text::new_inline(
                    file_name,
                    appearance.ui_font_family(),
                    item_font_size(appearance),
                )
                .with_color(theme.main_text_color(theme.background()).into())
                .finish(),
            )
            .finish(),
        )
        .with_child(
            Container::new(
                Text::new_inline(status_label, appearance.ui_font_family(), 11.0)
                    .with_color(sub_text.into())
                    .finish(),
            )
            .with_padding_top(2.0)
            .finish(),
        )
        .with_child(Container::new(progress_bar).with_padding_top(4.0).finish())
        .finish()
}

fn upload_task_progress(task: &ServerFileUploadTask) -> f32 {
    match &task.status {
        UploadTaskStatus::Pending => 0.0,
        UploadTaskStatus::Completed => 1.0,
        UploadTaskStatus::Failed(_) => 0.0,
        UploadTaskStatus::Skipped => 0.0,
        UploadTaskStatus::Uploading => {
            if task.total_bytes == 0 {
                0.0
            } else {
                let uploaded = task.uploaded_bytes.load(Ordering::Relaxed);
                (uploaded as f32 / task.total_bytes as f32).clamp(0.0, 1.0)
            }
        }
    }
}

fn render_flex_progress_bar(
    progress: f32,
    accent: pathfinder_color::ColorU,
    track: pathfinder_color::ColorU,
) -> Box<dyn Element> {
    let progress = progress.clamp(0.0, 1.0);
    let filled_weight = progress.max(0.001);
    let empty_weight = (1.0 - progress).max(0.001);
    let bar_height = 2.0;
    Flex::row()
        .with_child(
            Shrinkable::new(
                filled_weight,
                ConstrainedBox::new(
                    Container::new(Empty::new().finish())
                        .with_background(accent)
                        .finish(),
                )
                .with_height(bar_height)
                .finish(),
            )
            .finish(),
        )
        .with_child(
            Shrinkable::new(
                empty_weight,
                ConstrainedBox::new(
                    Container::new(Empty::new().finish())
                        .with_background(track)
                        .finish(),
                )
                .with_height(bar_height)
                .finish(),
            )
            .finish(),
        )
        .finish()
}

fn upload_batch_phase_label(phase: UploadBatchPhase) -> String {
    match phase {
        UploadBatchPhase::Uploading => crate::t!("server-file-browser-upload-phase-uploading"),
        UploadBatchPhase::Verifying => crate::t!("server-file-browser-upload-phase-verifying"),
        UploadBatchPhase::Promoting => crate::t!("server-file-browser-upload-phase-promoting"),
    }
}

fn upload_task_status_label(task: &ServerFileUploadTask, batch_phase: UploadBatchPhase) -> String {
    if matches!(
        task.status,
        UploadTaskStatus::Completed | UploadTaskStatus::Failed(_)
    ) {
        match &task.status {
            UploadTaskStatus::Completed => {
                return crate::t!("server-file-browser-upload-status-completed");
            }
            UploadTaskStatus::Failed(error) => {
                return crate::t!(
                    "server-file-browser-upload-status-failed",
                    error = error.clone()
                );
            }
            UploadTaskStatus::Pending | UploadTaskStatus::Uploading | UploadTaskStatus::Skipped => {
            }
        }
    }
    match batch_phase {
        UploadBatchPhase::Verifying => {
            return crate::t!("server-file-browser-upload-status-verifying");
        }
        UploadBatchPhase::Promoting => {
            return crate::t!("server-file-browser-upload-status-promoting");
        }
        UploadBatchPhase::Uploading => {}
    }
    match &task.status {
        UploadTaskStatus::Pending => crate::t!("server-file-browser-upload-status-pending"),
        UploadTaskStatus::Uploading => {
            let percent = (upload_task_progress(task) * 100.0).round() as u32;
            crate::t!(
                "server-file-browser-upload-status-uploading",
                percent = percent
            )
        }
        UploadTaskStatus::Completed => crate::t!("server-file-browser-upload-status-completed"),
        UploadTaskStatus::Failed(error) => {
            crate::t!(
                "server-file-browser-upload-status-failed",
                error = error.clone()
            )
        }
        UploadTaskStatus::Skipped => crate::t!("server-file-browser-upload-status-skipped"),
    }
}

fn relative_remote_path_from_base(base: &str, path: &str) -> String {
    let base_trimmed = base.trim_end_matches('/');
    if path == base_trimmed {
        return String::new();
    }
    if let Some(prefix) = child_path_prefix(base_trimmed) {
        if path.starts_with(&prefix) {
            return path[prefix.len()..].to_string();
        }
    }
    path.to_string()
}

fn path_is_under_conflict(path: &str, conflict_path: &str) -> bool {
    if path == conflict_path {
        return true;
    }
    child_path_prefix(conflict_path).is_some_and(|prefix| path.starts_with(&prefix))
}

fn filter_upload_tasks_by_policy(
    files: Vec<PendingUploadFile>,
    policy: UploadConflictPolicy,
    conflict_paths: &HashSet<String>,
) -> Vec<PendingUploadFile> {
    if policy == UploadConflictPolicy::Proceed || policy == UploadConflictPolicy::OverwriteAll {
        return files;
    }
    files
        .into_iter()
        .filter(|file| {
            !conflict_paths
                .iter()
                .any(|conflict| path_is_under_conflict(&file.final_remote_path, conflict))
        })
        .collect()
}

fn filter_upload_directory_roots_by_policy(
    roots: Vec<String>,
    policy: UploadConflictPolicy,
    conflict_paths: &HashSet<String>,
) -> Vec<String> {
    if policy == UploadConflictPolicy::Proceed || policy == UploadConflictPolicy::OverwriteAll {
        return roots;
    }
    roots
        .into_iter()
        .filter(|root| {
            !conflict_paths
                .iter()
                .any(|conflict| path_is_under_conflict(root, conflict))
        })
        .collect()
}

fn build_pending_promotions(batch: &ServerFileUploadBatch) -> Vec<PendingPromotion> {
    batch
        .tasks
        .iter()
        .filter(|task| matches!(task.status, UploadTaskStatus::Completed))
        .map(|task| PendingPromotion {
            staging_path: task.staging_remote_path.clone(),
            final_path: task.final_remote_path.clone(),
            kind: SafeFileEntryKind::Regular,
            expected_size: Some(task.total_bytes),
        })
        .collect()
}

fn format_upload_conflict_summary(conflicts: &[UploadConflict]) -> String {
    let mut lines: Vec<String> = conflicts
        .iter()
        .take(8)
        .map(|conflict| {
            let kind_label = match conflict.kind {
                FileSystemEntryKind::Directory => {
                    crate::t!("server-file-browser-upload-conflict-kind-directory")
                }
                FileSystemEntryKind::File => {
                    crate::t!("server-file-browser-upload-conflict-kind-file")
                }
                FileSystemEntryKind::Symlink => {
                    crate::t!("server-file-browser-upload-conflict-kind-symlink")
                }
                FileSystemEntryKind::Other | FileSystemEntryKind::Unspecified => {
                    crate::t!("server-file-browser-upload-conflict-kind-other")
                }
            };
            format!("• {} ({kind_label})", conflict.display_name)
        })
        .collect();
    if conflicts.len() > 8 {
        lines.push(crate::t!(
            "server-file-browser-upload-conflict-more",
            count = ((conflicts.len() - 8) as i32)
        ));
    }
    format!(
        "{}\n\n{}",
        crate::t!("server-file-browser-upload-conflict-info"),
        lines.join("\n")
    )
}

fn append_reserved_path_conflicts(
    conflicts: &mut Vec<UploadConflict>,
    files: &[PendingUploadFile],
    reserved_paths: &HashSet<String>,
) {
    let existing: HashSet<String> = conflicts.iter().map(|c| c.path.clone()).collect();
    for file in files {
        if !reserved_paths.contains(&file.final_remote_path) {
            continue;
        }
        if existing.contains(&file.final_remote_path) {
            continue;
        }
        conflicts.push(UploadConflict {
            path: file.final_remote_path.clone(),
            display_name: file.display_name.clone(),
            kind: FileSystemEntryKind::File,
        });
    }
}

fn format_upload_promote_error(error: &str) -> String {
    if error.contains("not replacing") {
        if let Some(path) = error
            .split('\'')
            .nth(1)
            .filter(|segment| segment.starts_with('/'))
        {
            return crate::t!(
                "server-file-browser-upload-promote-not-replacing",
                path = path
            );
        }
        return crate::t!("server-file-browser-upload-promote-not-replacing-generic");
    }
    error.to_string()
}

async fn scan_upload_conflicts(
    client: &RemoteServerClient,
    files: &[PendingUploadFile],
    directory_roots: &[String],
) -> Result<Vec<UploadConflict>, String> {
    let mut seen = HashSet::new();
    let mut conflicts = Vec::new();
    for path in directory_roots {
        if !seen.insert(path.clone()) {
            continue;
        }
        if let Some(conflict) = remote_path_conflict(client, path).await? {
            if conflict.kind != FileSystemEntryKind::Directory {
                return Err(upload_type_conflict(path, "directory", conflict.kind));
            }
        }
    }
    for file in files {
        let path = &file.final_remote_path;
        if !seen.insert(path.clone()) {
            continue;
        }
        if let Some(conflict) = remote_path_conflict(client, path).await? {
            if conflict.kind != FileSystemEntryKind::File {
                return Err(upload_type_conflict(path, "regular file", conflict.kind));
            }
            conflicts.push(conflict);
        }
    }
    Ok(conflicts)
}

fn upload_type_conflict(path: &str, expected: &str, actual: FileSystemEntryKind) -> String {
    crate::t!(
        "server-file-browser-operation-failed",
        error = format!("{path:?} must be a {expected}, but the remote entry is {actual:?}")
    )
}

async fn remote_path_conflict(
    client: &RemoteServerClient,
    path: &str,
) -> Result<Option<UploadConflict>, String> {
    let response = client
        .resolve_path(path.to_string())
        .await
        .map_err(|error| error.to_string())?;
    decode_remote_path_conflict(path, response)
}

fn decode_remote_path_conflict(
    path: &str,
    response: remote_server::proto::ResolvePathResponse,
) -> Result<Option<UploadConflict>, String> {
    match response.result {
        Some(resolve_path_response::Result::Success(success)) => {
            let display_name = remote_basename(path).unwrap_or_else(|| path.to_string());
            let kind = FileSystemEntryKind::try_from(success.kind)
                .unwrap_or(FileSystemEntryKind::Unspecified);
            Ok(Some(UploadConflict {
                path: path.to_string(),
                display_name,
                kind,
            }))
        }
        Some(resolve_path_response::Result::NotFound(_)) => Ok(None),
        Some(resolve_path_response::Result::Error(error)) => Err(error.message),
        None => Err(crate::t!("server-file-browser-empty-response")),
    }
}

async fn verify_staging_files(
    tasks: Vec<(String, u64, Arc<SafeRemoteFileHandle>)>,
) -> Result<(), String> {
    for (staging_path, expected_bytes, handle) in tasks {
        let inspection = inspect_safe_remote_file(&handle, staging_path.clone()).await?;
        let identity = inspection
            .identity
            .ok_or_else(|| crate::t!("server-file-browser-empty-response"))?;
        if !inspection.matches_path {
            return Err(crate::t!(
                "server-file-browser-upload-verify-missing",
                path = staging_path
            ));
        }
        if identity.size != expected_bytes {
            return Err(crate::t!(
                "server-file-browser-upload-verify-size",
                path = staging_path
            ));
        }
    }
    Ok(())
}

async fn promote_staging_files(
    client: Arc<RemoteServerClient>,
    conflict_policy: UploadConflictPolicy,
    mut directories: Vec<String>,
    promotions: Vec<PendingPromotion>,
    staging_handles: HashMap<String, Arc<SafeRemoteFileHandle>>,
) -> Result<(), String> {
    directories.sort_by_key(|path| path.len());
    for directory in directories {
        ensure_remote_upload_directory(client.clone(), directory).await?;
    }
    for promotion in promotions {
        let source = staging_handles
            .get(&promotion.staging_path)
            .cloned()
            .ok_or_else(|| format!("Missing safe upload handle for {}", promotion.staging_path))?;
        promote_staging_object(client.clone(), conflict_policy, promotion, source).await?;
    }
    Ok(())
}

async fn promote_staging_object(
    client: Arc<RemoteServerClient>,
    conflict_policy: UploadConflictPolicy,
    promotion: PendingPromotion,
    source: Arc<SafeRemoteFileHandle>,
) -> Result<(), String> {
    let source_inspection =
        inspect_safe_remote_file(&source, promotion.staging_path.clone()).await?;
    let source_identity = source_inspection
        .identity
        .ok_or_else(|| crate::t!("server-file-browser-empty-response"))?;
    if !source_inspection.matches_path {
        return Err(crate::t!(
            "server-file-browser-upload-verify-missing",
            path = promotion.staging_path
        ));
    }
    if promotion
        .expected_size
        .is_some_and(|expected| source_identity.size != expected)
    {
        return Err(crate::t!(
            "server-file-browser-upload-verify-size",
            path = promotion.staging_path
        ));
    }
    let parent = remote_parent(&promotion.final_path).ok_or_else(|| {
        crate::t!(
            "server-file-browser-operation-failed",
            error = "missing destination parent"
        )
    })?;
    create_remote_directory(client.clone(), parent).await?;

    let response = client
        .resolve_path(promotion.final_path.clone())
        .await
        .map_err(|error| error.to_string())?;
    let target_kind = match response.result {
        Some(resolve_path_response::Result::Success(success)) => Some(
            FileSystemEntryKind::try_from(success.kind).unwrap_or(FileSystemEntryKind::Unspecified),
        ),
        Some(resolve_path_response::Result::NotFound(_)) => None,
        Some(resolve_path_response::Result::Error(error)) => return Err(error.message),
        None => return Err(crate::t!("server-file-browser-empty-response")),
    };

    let target = match (conflict_policy, target_kind) {
        (UploadConflictPolicy::OverwriteAll, Some(FileSystemEntryKind::File)) => Some(
            open_safe_remote_file(
                client.clone(),
                promotion.final_path.clone(),
                SafeFileEntryKind::Regular,
            )
            .await?,
        ),
        (UploadConflictPolicy::OverwriteAll, Some(kind)) => {
            return Err(upload_type_conflict(
                &promotion.final_path,
                "regular file",
                kind,
            ));
        }
        (UploadConflictPolicy::OverwriteAll, None)
        | (UploadConflictPolicy::Proceed | UploadConflictPolicy::SkipExisting, None) => None,
        (UploadConflictPolicy::Proceed | UploadConflictPolicy::SkipExisting, Some(_)) => {
            return Err(format!("not replacing '{}'", promotion.final_path));
        }
    };
    let mode = if target.is_some() {
        SafeFileRenameMode::Exchange
    } else {
        SafeFileRenameMode::NoReplace
    };
    let operation_id = format!("server-file-browser-promote-{}", Uuid::new_v4());
    let rename_result = safe_file_operation(
        &client,
        operation_id.clone(),
        safe_file_request::Operation::Rename(SafeFileRename {
            handle_id: source.handle_id.clone(),
            old_path: promotion.staging_path.clone(),
            new_path: promotion.final_path.clone(),
            mode: mode as i32,
            expected_target: target.as_ref().map(|target| target.identity.clone()),
        }),
    )
    .await
    .map_err(|error| {
        crate::t!(
            "server-file-browser-operation-failed",
            error = format!(
                "{} -> {}: {error}",
                promotion.staging_path, promotion.final_path
            )
        )
    })?;
    let safe_file_response::Result::Mutation(mutation) = rename_result else {
        return Err(crate::t!("server-file-browser-empty-response"));
    };
    match SafeFileMutationState::try_from(mutation.state) {
        Ok(SafeFileMutationState::Applied | SafeFileMutationState::AlreadyApplied) => {}
        Ok(SafeFileMutationState::Unspecified) | Err(_) => {
            return Err(crate::t!("server-file-browser-empty-response"));
        }
    }

    let promoted_source_inspection =
        inspect_safe_remote_file(&source, promotion.final_path.clone()).await?;
    let promoted_source_identity = promoted_source_inspection
        .identity
        .ok_or_else(|| crate::t!("server-file-browser-empty-response"))?;
    if !promoted_source_inspection.matches_path
        || !same_safe_file_identity(&source_identity, &promoted_source_identity)
    {
        return Err(crate::t!(
            "server-file-browser-upload-promote-verify",
            path = promotion.final_path
        ));
    }
    if let Some(target) = target {
        let target_inspection =
            inspect_safe_remote_file(&target, promotion.staging_path.clone()).await?;
        let target_identity = target_inspection
            .identity
            .ok_or_else(|| crate::t!("server-file-browser-empty-response"))?;
        if !target_inspection.matches_path
            || !same_safe_file_identity(&target.identity, &target_identity)
        {
            return Err(crate::t!(
                "server-file-browser-upload-promote-verify",
                path = promotion.staging_path
            ));
        }
    }
    let acknowledgement = safe_file_operation(
        &client,
        operation_id,
        safe_file_request::Operation::RetryRecovery(SafeFileRetryRecovery {}),
    )
    .await?;
    let safe_file_response::Result::Mutation(acknowledgement) = acknowledgement else {
        return Err(crate::t!("server-file-browser-empty-response"));
    };
    match SafeFileMutationState::try_from(acknowledgement.state) {
        Ok(SafeFileMutationState::Applied | SafeFileMutationState::AlreadyApplied) => {}
        Ok(SafeFileMutationState::Unspecified) | Err(_) => {
            return Err(crate::t!("server-file-browser-empty-response"));
        }
    }
    Ok(())
}

async fn ensure_remote_upload_directory(
    client: Arc<RemoteServerClient>,
    path: String,
) -> Result<(), String> {
    create_remote_directory(client.clone(), path.clone()).await?;
    let response = client
        .resolve_path(path.clone())
        .await
        .map_err(|error| error.to_string())?;
    match response.result {
        Some(resolve_path_response::Result::Success(success)) => {
            let kind = FileSystemEntryKind::try_from(success.kind)
                .unwrap_or(FileSystemEntryKind::Unspecified);
            if kind == FileSystemEntryKind::Directory {
                Ok(())
            } else {
                Err(upload_type_conflict(&path, "directory", kind))
            }
        }
        Some(resolve_path_response::Result::NotFound(_)) => Err(crate::t!(
            "server-file-browser-operation-failed",
            error = format!("created remote directory {path:?} is missing")
        )),
        Some(resolve_path_response::Result::Error(error)) => Err(error.message),
        None => Err(crate::t!("server-file-browser-empty-response")),
    }
}

fn safe_file_kind_for_entry(
    kind: FileSystemEntryKind,
    path: &str,
) -> Result<SafeFileEntryKind, String> {
    match kind {
        FileSystemEntryKind::File => Ok(SafeFileEntryKind::Regular),
        FileSystemEntryKind::Directory => Ok(SafeFileEntryKind::Directory),
        FileSystemEntryKind::Symlink => Ok(SafeFileEntryKind::Symlink),
        FileSystemEntryKind::Other | FileSystemEntryKind::Unspecified => {
            Err(unsupported_transfer_entry(path))
        }
    }
}

async fn cleanup_staging_root(
    staging_batch: Arc<SafeRemoteUploadBatchHandle>,
) -> Result<(), String> {
    let result = safe_file_operation(
        &staging_batch.client,
        String::new(),
        safe_file_request::Operation::CleanupUploadBatch(SafeFileCleanupUploadBatch {
            batch_handle_id: staging_batch.handle_id.clone(),
        }),
    )
    .await?;
    expect_safe_file_mutation(result)?;
    staging_batch.closed.store(true, Ordering::Release);
    Ok(())
}

async fn collect_download_files(
    client: Arc<RemoteServerClient>,
    remote_path: String,
    local_directory: PathBuf,
    display_root: String,
) -> Result<PendingDownloadPlan, String> {
    if let Some(parent) = local_directory.parent() {
        validate_local_transfer_directory_if_exists(parent)?;
    }
    validate_local_transfer_directory_if_exists(&local_directory)?;
    let mut plan = PendingDownloadPlan::default();
    collect_download_files_into_prefixed(
        client,
        remote_path,
        local_directory,
        &display_root,
        &mut plan,
    )
    .await?;
    Ok(plan)
}

async fn collect_download_files_into_prefixed(
    client: Arc<RemoteServerClient>,
    remote_path: String,
    local_directory: PathBuf,
    display_prefix: &str,
    plan: &mut PendingDownloadPlan,
) -> Result<(), String> {
    validate_local_transfer_directory_if_exists(&local_directory)?;
    plan.directories.push(local_directory.clone());
    let (_, entries) = list_directory(client.clone(), remote_path).await?;
    for entry in entries {
        validate_download_entry_name(&entry.name)?;
        let local_path = local_directory.join(&entry.name);
        let display_name = if display_prefix.is_empty() {
            entry.name.clone()
        } else {
            format!("{display_prefix}/{}", entry.name)
        };
        match entry.kind {
            FileSystemEntryKind::Directory => {
                validate_local_transfer_directory_if_exists(&local_path)?;
                Box::pin(collect_download_files_into_prefixed(
                    client.clone(),
                    entry.path,
                    local_path,
                    &display_name,
                    plan,
                ))
                .await?;
            }
            FileSystemEntryKind::File => {
                plan.files.push(PendingDownloadFile {
                    remote_path: entry.path,
                    local_path,
                    display_name,
                    total_bytes: entry.size_bytes.unwrap_or(0),
                });
            }
            FileSystemEntryKind::Symlink
            | FileSystemEntryKind::Other
            | FileSystemEntryKind::Unspecified => {
                return Err(unsupported_transfer_entry(&entry.path));
            }
        }
    }
    Ok(())
}

async fn download_file_with_progress(
    client: Arc<RemoteServerClient>,
    remote_path: String,
    local_path: PathBuf,
    downloaded_bytes: Arc<AtomicU64>,
    total_bytes: u64,
    conflict_policy: DownloadConflictPolicy,
) -> Result<(), String> {
    use tokio::io::AsyncWriteExt as _;

    let parent = local_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    ensure_local_transfer_directory(parent)?;
    let remote_file =
        open_safe_remote_file(client, remote_path.clone(), SafeFileEntryKind::Regular).await?;
    if total_bytes > 0 && remote_file.identity.size != total_bytes {
        return Err(crate::t!(
            "server-file-browser-download-size-changed",
            path = remote_path
        ));
    }
    let mut output = AtomicDownloadFile::new(&local_path)?;
    let mut offset = 0_u64;
    loop {
        let read = read_safe_remote_file(&remote_file, TRANSFER_CHUNK_BYTES).await?;
        if read.bytes.is_empty() && !read.eof {
            return Err(crate::t!("server-file-browser-empty-response"));
        }
        output
            .output
            .write_all(&read.bytes)
            .await
            .map_err(|error| error.to_string())?;
        offset = offset.checked_add(read.bytes.len() as u64).ok_or_else(|| {
            crate::t!(
                "server-file-browser-download-size-changed",
                path = remote_path.clone()
            )
        })?;
        if offset > remote_file.identity.size {
            return Err(crate::t!(
                "server-file-browser-download-size-changed",
                path = remote_path
            ));
        }
        downloaded_bytes.store(offset, Ordering::Relaxed);
        if read.eof {
            break;
        }
    }
    if offset != remote_file.identity.size {
        return Err(crate::t!(
            "server-file-browser-download-size-changed",
            path = remote_path
        ));
    }
    let inspected = inspect_safe_remote_file(&remote_file, remote_path.clone()).await?;
    let inspected_identity = inspected
        .identity
        .ok_or_else(|| crate::t!("server-file-browser-empty-response"))?;
    if !inspected.matches_path
        || !same_safe_file_identity(&remote_file.identity, &inspected_identity)
    {
        return Err(crate::t!(
            "server-file-browser-download-source-changed",
            path = remote_path
        ));
    }
    match conflict_policy {
        DownloadConflictPolicy::NoReplace => output.commit(&local_path).await?,
        DownloadConflictPolicy::Overwrite(identity) => {
            output.commit_overwriting(&local_path, &identity).await?
        }
    }
    downloaded_bytes.store(offset, Ordering::Relaxed);
    Ok(())
}

struct AtomicDownloadFile {
    // Fields drop in declaration order; close the cloned writer before the
    // NamedTempFile removes its sidecar, including on cancellation.
    output: tokio::fs::File,
    temporary: tempfile::NamedTempFile,
}

impl AtomicDownloadFile {
    fn new(destination: &Path) -> Result<Self, String> {
        let parent = destination
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        ensure_local_transfer_directory(parent)?;
        let temporary = tempfile::Builder::new()
            .prefix(".zaplex-download-")
            .tempfile_in(parent)
            .map_err(|error| {
                crate::t!(
                    "server-file-browser-operation-failed",
                    error = format!("{}: {error}", destination.display())
                )
            })?;
        let output = temporary.as_file().try_clone().map_err(|error| {
            crate::t!(
                "server-file-browser-operation-failed",
                error = format!("{}: {error}", destination.display())
            )
        })?;
        Ok(Self {
            output: tokio::fs::File::from_std(output),
            temporary,
        })
    }

    async fn commit(self, destination: &Path) -> Result<(), String> {
        let temporary = self.into_temporary().await?;
        temporary
            .persist_noclobber(destination)
            .map_err(|error| error.error)
            .map_err(|error| persist_download_error(destination, error))?;
        Ok(())
    }

    async fn commit_overwriting(
        self,
        destination: &Path,
        expected: &LocalDownloadTargetIdentity,
    ) -> Result<(), String> {
        self.commit_overwriting_after_revalidation(destination, expected, || {})
            .await
    }

    async fn commit_overwriting_after_revalidation(
        self,
        destination: &Path,
        expected: &LocalDownloadTargetIdentity,
        before_publish: impl FnOnce(),
    ) -> Result<(), String> {
        let temporary = self.into_temporary().await?;
        let actual = local_download_target_identity(destination)?;
        if actual.as_ref() != Some(expected) {
            return Err(download_destination_changed(destination));
        }

        before_publish();

        let (staged_file, staged_path) = temporary
            .keep()
            .map_err(|error| persist_download_error(destination, error.error))?;
        drop(staged_file);
        let staged_identity = local_download_target_identity(&staged_path)?.ok_or_else(|| {
            persist_download_error(
                destination,
                std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("download sidecar disappeared: {}", staged_path.display()),
                ),
            )
        })?;
        let displaced_path = match publish_download_overwriting(&staged_path, destination) {
            Ok(displaced_path) => displaced_path,
            Err(error) => {
                cleanup_failed_download_publish(&staged_path);
                return Err(persist_download_error(destination, error));
            }
        };

        let displaced_identity = local_download_target_identity(&displaced_path);
        let destination_still_download =
            local_download_target_identity(destination)?.as_ref() == Some(&staged_identity);
        if !destination_still_download {
            return Err(download_publish_indeterminate(
                destination,
                &displaced_path,
                &staged_path,
            ));
        }

        match displaced_identity {
            Ok(Some(actual)) if &actual == expected => {
                std::fs::remove_file(&displaced_path)
                    .map_err(|error| persist_download_error(destination, error))?;
            }
            Ok(actual) => {
                restore_displaced_download(&displaced_path, destination, &staged_path).map_err(
                    |error| {
                        download_restore_failed(destination, &displaced_path, &staged_path, error)
                    },
                )?;
                if local_download_target_identity(destination)? != actual {
                    return Err(download_publish_indeterminate(
                        destination,
                        &displaced_path,
                        &staged_path,
                    ));
                }
                cleanup_restored_download(&staged_path, &displaced_path);
                return Err(download_destination_changed(destination));
            }
            Err(error) => {
                restore_displaced_download(&displaced_path, destination, &staged_path).map_err(
                    |restore_error| {
                        download_restore_failed(
                            destination,
                            &displaced_path,
                            &staged_path,
                            restore_error,
                        )
                    },
                )?;
                return Err(crate::t!(
                    "server-file-browser-operation-failed",
                    error = format!(
                        "could not verify displaced download destination {}: {error}",
                        displaced_path.display()
                    )
                ));
            }
        }
        Ok(())
    }

    async fn into_temporary(mut self) -> Result<tempfile::NamedTempFile, String> {
        use tokio::io::AsyncWriteExt as _;

        self.output
            .flush()
            .await
            .map_err(|error| error.to_string())?;
        self.output
            .sync_all()
            .await
            .map_err(|error| error.to_string())?;
        drop(self.output);
        Ok(self.temporary)
    }
}

fn download_destination_changed(destination: &Path) -> String {
    crate::t!(
        "server-file-browser-operation-failed",
        error = format!(
            "download destination changed before overwrite: {}",
            destination.display()
        )
    )
}

fn download_publish_indeterminate(
    destination: &Path,
    displaced_path: &Path,
    staged_path: &Path,
) -> String {
    crate::t!(
        "server-file-browser-operation-failed",
        error = format!(
            "download overwrite state changed concurrently; preserved recovery paths: destination={}, displaced={}, staged={}",
            destination.display(),
            displaced_path.display(),
            staged_path.display()
        )
    )
}

fn download_restore_failed(
    destination: &Path,
    displaced_path: &Path,
    staged_path: &Path,
    error: std::io::Error,
) -> String {
    crate::t!(
        "server-file-browser-operation-failed",
        error = format!(
            "download destination rollback failed ({error}); preserved recovery paths: destination={}, displaced={}, staged={}",
            destination.display(),
            displaced_path.display(),
            staged_path.display()
        )
    )
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn download_path_cstring(path: &Path) -> std::io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt as _;

    std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))
}

#[cfg(target_os = "linux")]
fn exchange_download_paths(left: &Path, right: &Path) -> std::io::Result<()> {
    let left = download_path_cstring(left)?;
    let right = download_path_cstring(right)?;
    let result = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD,
            left.as_ptr(),
            libc::AT_FDCWD,
            right.as_ptr(),
            libc::RENAME_EXCHANGE,
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(target_os = "macos")]
fn exchange_download_paths(left: &Path, right: &Path) -> std::io::Result<()> {
    let left = download_path_cstring(left)?;
    let right = download_path_cstring(right)?;
    let result = unsafe { libc::renamex_np(left.as_ptr(), right.as_ptr(), libc::RENAME_SWAP) };
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn publish_download_overwriting(
    staged_path: &Path,
    destination: &Path,
) -> std::io::Result<PathBuf> {
    exchange_download_paths(staged_path, destination)?;
    Ok(staged_path.to_path_buf())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn restore_displaced_download(
    displaced_path: &Path,
    destination: &Path,
    _staged_path: &Path,
) -> std::io::Result<()> {
    exchange_download_paths(displaced_path, destination)
}

#[cfg(windows)]
fn publish_download_overwriting(
    staged_path: &Path,
    destination: &Path,
) -> std::io::Result<PathBuf> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::{ReplaceFileW, REPLACEFILE_WRITE_THROUGH};

    let displaced_path =
        destination.with_file_name(format!(".zaplex-download-displaced-{}", Uuid::new_v4()));
    unsafe {
        ReplaceFileW(
            HSTRING::from(destination.as_os_str()),
            HSTRING::from(staged_path.as_os_str()),
            HSTRING::from(displaced_path.as_os_str()),
            REPLACEFILE_WRITE_THROUGH,
            None,
            None,
        )
    }
    .map_err(std::io::Error::other)?;
    Ok(displaced_path)
}

#[cfg(windows)]
fn restore_displaced_download(
    displaced_path: &Path,
    destination: &Path,
    staged_path: &Path,
) -> std::io::Result<()> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::{ReplaceFileW, REPLACEFILE_WRITE_THROUGH};

    unsafe {
        ReplaceFileW(
            HSTRING::from(destination.as_os_str()),
            HSTRING::from(displaced_path.as_os_str()),
            HSTRING::from(staged_path.as_os_str()),
            REPLACEFILE_WRITE_THROUGH,
            None,
            None,
        )
    }
    .map_err(std::io::Error::other)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn publish_download_overwriting(
    _staged_path: &Path,
    _destination: &Path,
) -> std::io::Result<PathBuf> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn restore_displaced_download(
    _displaced_path: &Path,
    _destination: &Path,
    _staged_path: &Path,
) -> std::io::Result<()> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

#[cfg(windows)]
fn cleanup_failed_download_publish(_staged_path: &Path) {}

#[cfg(not(windows))]
fn cleanup_failed_download_publish(staged_path: &Path) {
    let _ = std::fs::remove_file(staged_path);
}

#[cfg(windows)]
fn cleanup_restored_download(staged_path: &Path, _displaced_path: &Path) {
    let _ = std::fs::remove_file(staged_path);
}

#[cfg(not(windows))]
fn cleanup_restored_download(_staged_path: &Path, displaced_path: &Path) {
    let _ = std::fs::remove_file(displaced_path);
}

fn persist_download_error(destination: &Path, error: std::io::Error) -> String {
    crate::t!(
        "server-file-browser-operation-failed",
        error = format!("{}: {error}", destination.display())
    )
}

fn prepare_download_directories(directories: &[PathBuf]) -> Result<(), String> {
    for directory in directories {
        validate_local_transfer_directory_if_exists(directory)?;
    }
    for directory in directories {
        ensure_local_transfer_directory(directory)?;
    }
    Ok(())
}

fn ensure_local_transfer_directory(path: &Path) -> Result<(), String> {
    let validate = || {
        let metadata = std::fs::symlink_metadata(path).map_err(|error| {
            crate::t!(
                "server-file-browser-operation-failed",
                error = format!("{}: {error}", path.display())
            )
        })?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(crate::t!(
                "server-file-browser-operation-failed",
                error = format!(
                    "transfer destination is not a non-symlink directory: {}",
                    path.display()
                )
            ));
        }
        Ok(())
    };

    match std::fs::symlink_metadata(path) {
        Ok(_) => validate(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty() && *parent != path)
            {
                ensure_local_transfer_directory(parent)?;
            }
            match std::fs::create_dir(path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => {
                    return Err(crate::t!(
                        "server-file-browser-operation-failed",
                        error = format!("{}: {error}", path.display())
                    ));
                }
            }
            validate()
        }
        Err(error) => Err(crate::t!(
            "server-file-browser-operation-failed",
            error = format!("{}: {error}", path.display())
        )),
    }
}

struct SafeRemoteUploadBatchHandle {
    client: Arc<RemoteServerClient>,
    handle_id: String,
    closed: AtomicBool,
}

impl Drop for SafeRemoteUploadBatchHandle {
    fn drop(&mut self) {
        if !self.closed.load(Ordering::Acquire) {
            let _ = self.client.close_safe_file_handle(self.handle_id.clone());
        }
    }
}

struct PreparedSafeUploadBatch {
    handle: Arc<SafeRemoteUploadBatchHandle>,
    root_path: String,
    entries: HashMap<String, Arc<SafeRemoteFileHandle>>,
}

async fn begin_safe_upload_batch(
    client: Arc<RemoteServerClient>,
    destination_directory: String,
    batch_id: String,
    entries: Vec<SafeFileUploadEntry>,
) -> Result<PreparedSafeUploadBatch, String> {
    let mut expected = entries
        .iter()
        .map(|entry| (entry.relative_path.clone(), entry.kind))
        .collect::<HashMap<_, _>>();
    if expected.len() != entries.len() {
        return Err("Upload batch contains duplicate entries".to_string());
    }
    let response = safe_file_operation(
        &client,
        String::new(),
        safe_file_request::Operation::BeginUploadBatch(SafeFileBeginUploadBatch {
            destination_directory,
            batch_id,
            entries,
        }),
    )
    .await?;
    let safe_file_response::Result::UploadBatchOpened(opened) = response else {
        return Err(crate::t!("server-file-browser-empty-response"));
    };
    let batch_handle = Arc::new(SafeRemoteUploadBatchHandle {
        client: client.clone(),
        handle_id: opened.batch_handle_id,
        closed: AtomicBool::new(false),
    });
    let mut opened_entries = HashMap::with_capacity(opened.entries.len());
    for entry in opened.entries {
        let expected_kind = expected
            .remove(&entry.relative_path)
            .ok_or_else(|| "Remote upload batch returned an unexpected entry".to_string())?;
        let identity = entry
            .identity
            .ok_or_else(|| crate::t!("server-file-browser-empty-response"))?;
        if identity.kind != expected_kind {
            return Err("Remote upload batch returned the wrong entry kind".to_string());
        }
        let staging_path = join_remote_path(&opened.root_path, &entry.relative_path);
        if opened_entries
            .insert(
                staging_path,
                Arc::new(SafeRemoteFileHandle {
                    client: client.clone(),
                    handle_id: entry.handle_id,
                    identity,
                }),
            )
            .is_some()
        {
            return Err("Remote upload batch returned duplicate entries".to_string());
        }
    }
    if !expected.is_empty() {
        return Err("Remote upload batch omitted requested entries".to_string());
    }
    Ok(PreparedSafeUploadBatch {
        handle: batch_handle,
        root_path: opened.root_path,
        entries: opened_entries,
    })
}

fn validate_local_transfer_directory_if_exists(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.file_type().is_symlink() && metadata.is_dir() => Ok(()),
        Ok(_) => Err(crate::t!(
            "server-file-browser-operation-failed",
            error = format!(
                "transfer destination is not a non-symlink directory: {}",
                path.display()
            )
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(crate::t!(
            "server-file-browser-operation-failed",
            error = format!("{}: {error}", path.display())
        )),
    }
}

struct SafeRemoteFileHandle {
    client: Arc<RemoteServerClient>,
    handle_id: String,
    identity: SafeFileIdentity,
}

impl Drop for SafeRemoteFileHandle {
    fn drop(&mut self) {
        let _ = self.client.close_safe_file_handle(self.handle_id.clone());
    }
}

async fn safe_file_operation(
    client: &Arc<RemoteServerClient>,
    operation_id: String,
    operation: safe_file_request::Operation,
) -> Result<safe_file_response::Result, String> {
    let response = client
        .safe_file(SafeFileRequest {
            operation_id,
            operation: Some(operation),
        })
        .await
        .map_err(|error| error.to_string())?;
    match response.result {
        Some(safe_file_response::Result::Error(error)) => Err(error.message),
        Some(result) => Ok(result),
        None => Err(crate::t!("server-file-browser-empty-response")),
    }
}

fn expect_safe_file_mutation(result: safe_file_response::Result) -> Result<(), String> {
    let safe_file_response::Result::Mutation(mutation) = result else {
        return Err(crate::t!("server-file-browser-empty-response"));
    };
    match SafeFileMutationState::try_from(mutation.state) {
        Ok(SafeFileMutationState::Applied | SafeFileMutationState::AlreadyApplied) => Ok(()),
        Ok(SafeFileMutationState::Unspecified) | Err(_) => {
            Err(crate::t!("server-file-browser-empty-response"))
        }
    }
}

async fn open_safe_remote_file(
    client: Arc<RemoteServerClient>,
    path: String,
    expected_kind: SafeFileEntryKind,
) -> Result<SafeRemoteFileHandle, String> {
    let result = safe_file_operation(
        &client,
        String::new(),
        safe_file_request::Operation::OpenExisting(SafeFileOpenExisting {
            path,
            expected_kind: expected_kind as i32,
        }),
    )
    .await?;
    let safe_file_response::Result::Opened(opened) = result else {
        return Err(crate::t!("server-file-browser-empty-response"));
    };
    let identity = opened
        .identity
        .ok_or_else(|| crate::t!("server-file-browser-empty-response"))?;
    Ok(SafeRemoteFileHandle {
        client,
        handle_id: opened.handle_id,
        identity,
    })
}

async fn read_safe_remote_file(
    handle: &SafeRemoteFileHandle,
    max_bytes: u64,
) -> Result<remote_server::proto::SafeFileReadResult, String> {
    let result = safe_file_operation(
        &handle.client,
        String::new(),
        safe_file_request::Operation::ReadHandle(SafeFileReadHandle {
            handle_id: handle.handle_id.clone(),
            max_bytes,
        }),
    )
    .await?;
    let safe_file_response::Result::Read(read) = result else {
        return Err(crate::t!("server-file-browser-empty-response"));
    };
    Ok(read)
}

async fn inspect_safe_remote_file(
    handle: &SafeRemoteFileHandle,
    path: String,
) -> Result<remote_server::proto::SafeFileInspectResult, String> {
    let result = safe_file_operation(
        &handle.client,
        String::new(),
        safe_file_request::Operation::InspectHandle(SafeFileInspectHandle {
            handle_id: handle.handle_id.clone(),
            path,
        }),
    )
    .await?;
    let safe_file_response::Result::Inspected(inspected) = result else {
        return Err(crate::t!("server-file-browser-empty-response"));
    };
    Ok(inspected)
}

fn same_safe_file_identity(left: &SafeFileIdentity, right: &SafeFileIdentity) -> bool {
    left.kind == right.kind
        && left.size == right.size
        && left.object_id == right.object_id
        && left.revision == right.revision
}

fn validate_remote_entry_name(name: &str) -> Result<(), String> {
    if name.is_empty()
        || matches!(name, "." | "..")
        || name.contains('/')
        || name.contains('\\')
        || Path::new(name).is_absolute()
    {
        return Err(crate::t!(
            "server-file-browser-operation-failed",
            error = format!("unsafe remote entry name: {name:?}")
        ));
    }
    Ok(())
}

fn validate_download_entry_name(name: &str) -> Result<(), String> {
    validate_remote_entry_name(name)?;
    // Windows drive-relative paths and NTFS streams are not child filenames.
    #[cfg(windows)]
    if name.contains(':') {
        return Err(crate::t!(
            "server-file-browser-operation-failed",
            error = format!("unsafe local download entry name: {name:?}")
        ));
    }
    Ok(())
}

fn unsupported_transfer_entry(path: &str) -> String {
    crate::t!(
        "server-file-browser-transfer-unsupported-entry",
        path = path
    )
}

async fn delete_remote_path(
    client: Option<Arc<RemoteServerClient>>,
    session: Option<Arc<Session>>,
    remote_session_id: Option<SessionId>,
    path: String,
    is_directory: bool,
) -> Result<(), String> {
    if is_directory {
        if session.is_none() && client.is_none() {
            return Err(crate::t!("server-file-browser-delete-requires-session"));
        }
        let escaped = warp_util::path::ShellFamily::Posix.shell_escape(&path);
        let script = format!("rm -rf -- {escaped}");
        return execute_remote_shell_script(session, client, remote_session_id, script).await;
    }

    if let Some(client) = &client {
        if client.delete_file(path.clone()).await.is_ok() {
            return Ok(());
        }
    }

    if session.is_none() && client.is_none() {
        return Err(crate::t!("server-file-browser-no-session"));
    }
    let escaped = warp_util::path::ShellFamily::Posix.shell_escape(&path);
    let script = format!("rm -f -- {escaped}");
    execute_remote_shell_script(session, client, remote_session_id, script).await
}

async fn rename_remote_path_with_safe_file(
    client: Arc<RemoteServerClient>,
    from_path: String,
    new_name: String,
    expected_kind: SafeFileEntryKind,
) -> Result<(), String> {
    validate_remote_entry_name(&new_name)?;
    let parent = remote_parent(&from_path).ok_or_else(|| {
        crate::t!(
            "server-file-browser-operation-failed",
            error = "missing parent path"
        )
    })?;
    let new_path = join_remote_path(&parent, &new_name);
    let source = open_safe_remote_file(client, from_path.clone(), expected_kind).await?;
    let operation_id = format!("server-file-browser-rename-{}", Uuid::new_v4());
    let result = safe_file_operation(
        &source.client,
        operation_id.clone(),
        safe_file_request::Operation::Rename(SafeFileRename {
            handle_id: source.handle_id.clone(),
            old_path: from_path,
            new_path: new_path.clone(),
            mode: SafeFileRenameMode::NoReplace as i32,
            expected_target: None,
        }),
    )
    .await?;
    let safe_file_response::Result::Mutation(mutation) = result else {
        return Err(crate::t!("server-file-browser-empty-response"));
    };
    match SafeFileMutationState::try_from(mutation.state) {
        Ok(SafeFileMutationState::Applied | SafeFileMutationState::AlreadyApplied) => {}
        Ok(SafeFileMutationState::Unspecified) | Err(_) => {
            return Err(crate::t!("server-file-browser-empty-response"));
        }
    }

    let inspection = inspect_safe_remote_file(&source, new_path.clone()).await?;
    let identity = inspection
        .identity
        .ok_or_else(|| crate::t!("server-file-browser-empty-response"))?;
    if !inspection.matches_path || !same_safe_file_identity(&source.identity, &identity) {
        return Err(crate::t!(
            "server-file-browser-operation-failed",
            error = format!("renamed source does not match {new_path:?}")
        ));
    }

    let acknowledgement = safe_file_operation(
        &source.client,
        operation_id,
        safe_file_request::Operation::RetryRecovery(SafeFileRetryRecovery {}),
    )
    .await?;
    let safe_file_response::Result::Mutation(acknowledgement) = acknowledgement else {
        return Err(crate::t!("server-file-browser-empty-response"));
    };
    match SafeFileMutationState::try_from(acknowledgement.state) {
        Ok(SafeFileMutationState::Applied | SafeFileMutationState::AlreadyApplied) => Ok(()),
        Ok(SafeFileMutationState::Unspecified) | Err(_) => {
            Err(crate::t!("server-file-browser-empty-response"))
        }
    }
}

async fn execute_remote_shell_script(
    session: Option<Arc<Session>>,
    client: Option<Arc<RemoteServerClient>>,
    remote_session_id: Option<SessionId>,
    script: String,
) -> Result<(), String> {
    if let Some(session) = session {
        let output = session
            .execute_command(&script, None, None, ExecuteCommandOptions::default())
            .await
            .map_err(|error| format!("{error:#}"))?;
        if output.status == CommandExitStatus::Success {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(stderr.trim().to_string())
        }
    } else if let (Some(client), Some(session_id)) = (client, remote_session_id) {
        let response = client
            .run_command(session_id, script, None, HashMap::new())
            .await
            .map_err(|error| format!("{error:#}"))?;
        match response.result {
            Some(run_command_response::Result::Success(success))
                if success.exit_code.unwrap_or(1) == 0 =>
            {
                Ok(())
            }
            Some(run_command_response::Result::Success(success)) => {
                let stderr = String::from_utf8_lossy(&success.stderr);
                Err(stderr.trim().to_string())
            }
            Some(run_command_response::Result::Error(err)) => Err(err.message),
            None => Err(crate::t!(
                "server-file-browser-operation-failed",
                error = "empty response"
            )),
        }
    } else {
        Err(crate::t!("server-file-browser-no-session"))
    }
}

fn child_path_prefix(path: &str) -> Option<String> {
    if path == "/" {
        None
    } else {
        Some(format!("{path}/"))
    }
}

fn remap_path_after_rename(path: &str, from_path: &str, new_path: &str) -> String {
    if path == from_path {
        return new_path.to_string();
    }
    let Some(from_prefix) = child_path_prefix(from_path) else {
        return path.to_string();
    };
    if path.starts_with(&from_prefix) {
        let suffix = &path[from_prefix.len()..];
        return join_remote_path(new_path, suffix);
    }
    path.to_string()
}

fn remap_loaded_directories_after_rename(
    loaded_directories: &mut HashMap<String, Vec<ServerFileBrowserEntry>>,
    from_path: &str,
    new_path: &str,
    new_name: &str,
    is_directory: bool,
) {
    if is_directory {
        let mut new_loaded = HashMap::new();
        for (dir_path, mut children) in loaded_directories.drain() {
            let remapped_dir = remap_path_after_rename(&dir_path, from_path, new_path);
            for child in &mut children {
                child.path = remap_path_after_rename(&child.path, from_path, new_path);
                if child.path == new_path {
                    child.name = new_name.to_string();
                }
            }
            new_loaded.insert(remapped_dir, children);
        }
        *loaded_directories = new_loaded;
        return;
    }

    for children in loaded_directories.values_mut() {
        for child in children {
            if child.path == from_path {
                child.path = new_path.to_string();
                child.name = new_name.to_string();
            }
        }
    }
}

fn join_remote_path(base: &str, name: &str) -> String {
    let normalized_name = name.replace('\\', "/");
    if base == "/" {
        format!("/{normalized_name}")
    } else if base.ends_with('/') {
        format!("{base}{normalized_name}")
    } else {
        format!("{base}/{normalized_name}")
    }
}

fn context_menu_submenu(
    label: String,
    icon: Icon,
    items: Vec<MenuItem<ServerFileBrowserAction>>,
) -> MenuItem<ServerFileBrowserAction> {
    MenuItem::Submenu {
        fields: MenuItemFields::new_submenu(label).with_icon(icon),
        menu: SubMenu::new(items),
    }
}

fn clear_context_menu_state<A: warpui::Action + Clone>(
    position: &mut Option<Vector2F>,
    items: &mut Vec<MenuItem<A>>,
) {
    *position = None;
    items.clear();
}

fn remote_parent(path: &str) -> Option<String> {
    let trimmed = path.trim_end_matches('/');
    let idx = trimmed.rfind('/')?;
    if idx == 0 {
        Some("/".to_string())
    } else {
        Some(trimmed[..idx].to_string())
    }
}

fn remote_basename(path: &str) -> Option<String> {
    Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .or_else(|| {
            path.trim_end_matches('/')
                .rsplit('/')
                .next()
                .map(str::to_string)
        })
}

fn format_modified_epoch_millis(epoch_millis: u64) -> Option<String> {
    if epoch_millis == 0 {
        return None;
    }
    Local
        .timestamp_millis_opt(epoch_millis as i64)
        .single()
        .map(|timestamp| timestamp.format("%Y-%m-%d %H:%M").to_string())
}

fn format_file_size(size: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let size = size as f64;
    if size >= GB {
        format!("{:.1} GB", size / GB)
    } else if size >= MB {
        format!("{:.1} MB", size / MB)
    } else if size >= KB {
        format!("{:.1} KB", size / KB)
    } else {
        format!("{} B", size as u64)
    }
}

fn bound_remote_session_id(
    session_id: Option<SessionId>,
    is_session_connected: impl FnOnce(SessionId) -> bool,
) -> Option<SessionId> {
    let session_id = session_id?;
    is_session_connected(session_id).then_some(session_id)
}

/// Confirmation for deleting a remote entry. The native alert makes its first
/// button the Return-key default, so Cancel comes first: a stray Return must
/// never delete anything on the server.
fn delete_entry_dialog(
    entry: &ServerFileBrowserEntry,
) -> AlertDialogWithCallbacks<ViewModalCallback<ServerFileBrowserView>> {
    let is_directory = entry.kind == FileSystemEntryKind::Directory;
    let info = if is_directory {
        crate::t!("server-file-browser-delete-info-directory")
    } else {
        crate::t!("server-file-browser-delete-info-file")
    };
    let path = entry.path.clone();
    AlertDialogWithCallbacks::for_view(
        crate::t!(
            "server-file-browser-delete-title",
            name = entry.name.clone()
        ),
        info,
        vec![
            ModalButton::for_view(
                crate::t!("common-cancel"),
                |_: &mut ServerFileBrowserView, _| {},
            ),
            ModalButton::for_view(
                crate::t!("common-delete"),
                move |me: &mut ServerFileBrowserView, ctx| {
                    me.delete_entry_confirmed(path.clone(), is_directory, ctx);
                },
            ),
        ],
        |_, _| {},
    )
}

#[cfg(test)]
#[path = "server_file_browser_transfer_tests.rs"]
mod transfer_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(
        path: &str,
        name: &str,
        kind: FileSystemEntryKind,
        depth: usize,
    ) -> ServerFileBrowserEntry {
        ServerFileBrowserEntry {
            name: name.to_string(),
            path: path.to_string(),
            kind,
            size_bytes: None,
            modified_epoch_millis: None,
            depth,
        }
    }

    #[test]
    fn delete_dialog_makes_cancel_the_return_key_default() {
        crate::i18n::init(Some("en"));
        let dialog = delete_entry_dialog(&entry(
            "/srv/data/report.txt",
            "report.txt",
            FileSystemEntryKind::File,
            0,
        ));
        let titles = dialog
            .button_data
            .iter()
            .map(|button| button.title.as_str())
            .collect::<Vec<_>>();
        assert_eq!(titles, vec!["Cancel", "Delete"]);
    }

    #[test]
    fn remap_path_after_rename_updates_directory_subtree() {
        assert_eq!(
            remap_path_after_rename("/root/test/old", "/root/test/old", "/root/test/new"),
            "/root/test/new"
        );
        assert_eq!(
            remap_path_after_rename(
                "/root/test/old/bin/warp-oss",
                "/root/test/old",
                "/root/test/new"
            ),
            "/root/test/new/bin/warp-oss"
        );
        assert_eq!(
            remap_path_after_rename("/root/other", "/root/test/old", "/root/test/new"),
            "/root/other"
        );
    }

    #[test]
    fn rebuild_entries_hides_listing_when_current_directory_uses_wrong_depth() {
        let mislabeled = entry(
            "/root/Lemon5.3.1.dmg",
            "Lemon5.3.1.dmg",
            FileSystemEntryKind::File,
            1,
        );
        let roots = [mislabeled]
            .into_iter()
            .filter(|entry| entry.depth == 0)
            .collect::<Vec<_>>();
        assert!(roots.is_empty());

        let fixed = entries_with_depth(
            vec![entry(
                "/root/Lemon5.3.1.dmg",
                "Lemon5.3.1.dmg",
                FileSystemEntryKind::File,
                0,
            )],
            0,
        );
        let rebuilt = rebuild_entries_from(fixed, &HashSet::new(), &HashMap::new());
        assert_eq!(rebuilt.len(), 1);
        assert_eq!(rebuilt[0].depth, 0);
    }

    #[test]
    fn rebuild_entries_does_not_promote_loaded_children_to_roots() {
        let root = entry(
            "/root/.openwarp/remote-server",
            "remote-server",
            FileSystemEntryKind::Directory,
            0,
        );
        let child = entry(
            "/root/.openwarp/remote-server/warp-oss",
            "warp-oss",
            FileSystemEntryKind::File,
            0,
        );
        let expanded_directories = HashSet::from([root.path.clone()]);
        let loaded_directories =
            HashMap::from([(root.path.clone(), entries_with_depth(vec![child], 1))]);

        let rebuilt = rebuild_entries_from(
            vec![root.clone()],
            &expanded_directories,
            &loaded_directories,
        );
        let rebuilt_again =
            rebuild_entries_from(rebuilt, &expanded_directories, &loaded_directories);

        assert_eq!(
            rebuilt_again
                .iter()
                .map(|entry| (entry.path.as_str(), entry.depth))
                .collect::<Vec<_>>(),
            vec![
                ("/root/.openwarp/remote-server", 0),
                ("/root/.openwarp/remote-server/warp-oss", 1),
            ]
        );
    }

    #[test]
    fn selected_index_navigation_stays_in_bounds() {
        assert_eq!(previous_index(None, 0), None);
        assert_eq!(next_index(None, 0), None);
        assert_eq!(previous_index(None, 3), Some(0));
        assert_eq!(previous_index(Some(0), 3), Some(0));
        assert_eq!(previous_index(Some(2), 3), Some(1));
        assert_eq!(next_index(None, 3), Some(1));
        assert_eq!(next_index(Some(1), 3), Some(2));
        assert_eq!(next_index(Some(2), 3), Some(2));
    }

    #[test]
    fn format_modified_epoch_millis_rejects_zero_and_formats_timestamp() {
        assert_eq!(format_modified_epoch_millis(0), None);
        let formatted = format_modified_epoch_millis(1_700_000_000_000).expect("valid timestamp");
        assert!(formatted.contains('-') && formatted.contains(':'));
    }

    #[test]
    fn bound_remote_session_id_uses_bound_session_instead_of_host_fallback() {
        let first_session = SessionId::from(1);
        let second_session = SessionId::from(2);

        assert_eq!(
            bound_remote_session_id(Some(second_session), |session_id| {
                session_id == first_session || session_id == second_session
            }),
            Some(second_session)
        );
    }

    #[test]
    fn next_available_entry_name_appends_suffix_to_avoid_sibling_conflicts() {
        let entries = vec![
            entry("/root/untitled", "untitled", FileSystemEntryKind::File, 0),
            entry(
                "/root/untitled 2",
                "untitled 2",
                FileSystemEntryKind::File,
                0,
            ),
            entry(
                "/root/untitled folder",
                "untitled folder",
                FileSystemEntryKind::Directory,
                0,
            ),
        ];

        assert_eq!(
            next_available_entry_name("untitled", &entries),
            "untitled 3"
        );
        assert_eq!(
            next_available_entry_name("untitled folder", &entries),
            "untitled folder 2"
        );
    }

    #[test]
    fn apply_rename_updates_loaded_directory_file_entries() {
        let mut loaded_directories = HashMap::from([(
            "/root/project".to_string(),
            vec![entry(
                "/root/project/untitled",
                "untitled",
                FileSystemEntryKind::File,
                1,
            )],
        )]);

        remap_loaded_directories_after_rename(
            &mut loaded_directories,
            "/root/project/untitled",
            "/root/project/renamed.txt",
            "renamed.txt",
            false,
        );

        let child = &loaded_directories["/root/project"][0];
        assert_eq!(child.path, "/root/project/renamed.txt");
        assert_eq!(child.name, "renamed.txt");
    }

    #[test]
    fn clear_context_menu_state_removes_items_and_selection() {
        let mut position = Some(vec2f(10.0, 20.0));
        let mut menu_items = vec![MenuItemFields::new("Refresh")
            .with_on_select_action(ServerFileBrowserAction::Refresh)
            .into_item()];

        clear_context_menu_state(&mut position, &mut menu_items);

        assert_eq!(position, None);
        assert!(menu_items.is_empty());
    }
}
