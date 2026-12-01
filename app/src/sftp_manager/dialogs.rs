//! Dialog rendering component.
//!
//! Provides rendering functionality for dialogs such as delete confirmation, rename, create folder, and file details.
//! author: logic
//! date: 2026-05-26

use std::path::{Path, PathBuf};

use warp_core::ui::appearance::Appearance;
use warp_core::ui::icons::Icon;
use warpui::elements::{
    Align, Border, ChildView, Clipped, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment,
    Dismiss, DropShadow, Flex, Hoverable, MainAxisAlignment, MainAxisSize, MouseStateHandle,
    ParentElement, Radius, SavePosition, Shrinkable, SizeConstraintCondition, SizeConstraintSwitch,
    Text, Wrap, WrapFill,
};
use warpui::platform::Cursor;
use warpui::ui_components::{button::ButtonVariant, components::UiComponent};
use warpui::Element;
use warpui::ViewHandle;

use crate::editor::EditorView;
use crate::sftp_manager::browser::SftpBrowserAction;
use crate::sftp_manager::types::{
    format_size, Dialog, FileEntry, TargetPickerRow, TransferDirection,
};
use crate::ui_components::modal_frame;

/// Maximum dialog width.
const DIALOG_MAX_WIDTH: f32 = 360.0;
/// Host-key explanations and fingerprints need additional readable line width.
const HOST_KEY_DIALOG_MAX_WIDTH: f32 = 480.0;
/// Maximum dialog height.
const DIALOG_MAX_HEIGHT: f32 = 500.0;
/// Dialog inner padding.
const DIALOG_PADDING: f32 = 16.0;
/// Minimum button width.
const BUTTON_MIN_WIDTH: f32 = 80.0;
/// Button height.
const BUTTON_HEIGHT: f32 = 32.0;
/// Stack ordinary confirmation actions when the dialog becomes narrow.
const BUTTON_STACK_BREAKPOINT: f32 = 280.0;
/// The German changed-host-key action needs more room than ordinary actions.
const HOST_KEY_BUTTON_STACK_BREAKPOINT: f32 = 400.0;

/// Dialog shell container: the shared modal card's surface, hairline,
/// radius and shadow, with the tighter padding the narrow file panes need.
fn dialog_shell(content: Box<dyn Element>, appearance: &Appearance) -> Box<dyn Element> {
    let theme = appearance.theme();
    Container::new(content)
        .with_background(theme.background())
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(
            modal_frame::MODAL_RADIUS,
        )))
        .with_border(Border::all(1.0).with_border_fill(theme.outline()))
        .with_drop_shadow(DropShadow::default())
        .with_uniform_padding(DIALOG_PADDING)
        .finish()
}

/// Render title bar (title + close button).
///
/// Title is wrapped with Shrinkable for adaptive width, X close button is placed on the right.
fn render_title_bar(
    title: &str,
    appearance: &Appearance,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let text_color = theme.active_ui_text_color();
    let ui_font = appearance.ui_font_family();
    let ui_font_size = appearance.ui_font_size();

    let title_el = Shrinkable::new(
        1.0,
        Text::new(title.to_string(), ui_font, ui_font_size)
            .with_color(text_color.into())
            .finish(),
    )
    .finish();

    let close_btn = render_icon_close_button(appearance, close_btn_state);

    Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_child(title_el)
        .with_child(close_btn)
        .finish()
}

/// Render X icon close button.
fn render_icon_close_button(
    appearance: &Appearance,
    mouse_state: MouseStateHandle,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let icon_color = theme.sub_text_color(theme.background());
    let icon_el = ConstrainedBox::new(Icon::X.to_warpui_icon(icon_color).finish())
        .with_width(12.0)
        .with_height(12.0)
        .finish();
    Hoverable::new(mouse_state, move |_| {
        Container::new(icon_el)
            .with_padding_left(4.0)
            .with_padding_right(4.0)
            .with_padding_top(4.0)
            .with_padding_bottom(4.0)
            .finish()
    })
    .with_cursor(Cursor::PointingHand)
    .on_click(|ctx, _, _| {
        ctx.dispatch_typed_action(SftpBrowserAction::CloseDialog);
    })
    .finish()
}

/// Render action button component.
///
/// Uses the existing accent or secondary button role and grows with its translated label.
pub(super) fn render_button(
    label: &str,
    is_accent: bool,
    appearance: &Appearance,
    action: SftpBrowserAction,
    mouse_state: MouseStateHandle,
    position_id: Option<&str>,
) -> Box<dyn Element> {
    render_button_with_wrap(
        label,
        is_accent,
        false,
        appearance,
        action,
        mouse_state,
        position_id,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_button_with_wrap(
    label: &str,
    is_accent: bool,
    wrap_label: bool,
    appearance: &Appearance,
    action: SftpBrowserAction,
    mouse_state: MouseStateHandle,
    position_id: Option<&str>,
) -> Box<dyn Element> {
    let variant = if is_accent {
        ButtonVariant::Accent
    } else {
        ButtonVariant::Secondary
    };
    let button = appearance.ui_builder().button(variant, mouse_state);
    let button = if wrap_label {
        let theme = appearance.theme();
        let background = if is_accent {
            theme.accent()
        } else {
            theme.background()
        };
        let label = Align::new(
            Text::new(
                label.to_string(),
                appearance.ui_font_family(),
                appearance.ui_font_size(),
            )
            .with_color(theme.font_color(background).into_solid())
            .with_selectable(false)
            .finish(),
        )
        .finish();
        button.with_custom_label(label)
    } else {
        button.with_centered_text_label(label.to_string())
    };
    let button = button
        .build()
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(action.clone());
        })
        .finish();
    let btn_el = ConstrainedBox::new(button)
        .with_min_width(BUTTON_MIN_WIDTH)
        .with_min_height(BUTTON_HEIGHT)
        .finish();

    match position_id {
        Some(id) => SavePosition::new(btn_el, id).finish(),
        None => btn_el,
    }
}

/// Render cancel button.
fn render_cancel_button(
    appearance: &Appearance,
    mouse_state: MouseStateHandle,
) -> Box<dyn Element> {
    render_button(
        &crate::t!("fm-dlg-cancel"),
        false,
        appearance,
        SftpBrowserAction::CloseDialog,
        mouse_state,
        Some("sftp_btn:dialog_cancel"),
    )
}

/// Render descriptive confirmation dialog (title + description + confirm/cancel buttons).
///
/// Applicable to scenarios such as delete confirmation, move confirmation, and overwrite confirmation.
#[allow(clippy::too_many_arguments)]
fn render_confirm_dialog(
    title: &str,
    description: &str,
    confirm_label: &str,
    confirm_action: SftpBrowserAction,
    max_width: f32,
    button_stack_breakpoint: f32,
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_color = theme.sub_text_color(theme.background());
    let ui_font = appearance.ui_font_family();
    let ui_font_size = appearance.ui_font_size();

    let title_bar = render_title_bar(title, appearance, close_btn_state);

    let desc_el = Shrinkable::new(
        1.0,
        Text::new(description.to_string(), ui_font, ui_font_size)
            .with_color(sub_color.into())
            .finish(),
    )
    .finish();

    let confirm_btn = render_button(
        confirm_label,
        true,
        appearance,
        confirm_action.clone(),
        confirm_btn_state.clone(),
        Some("sftp_btn:dialog_confirm"),
    );
    let cancel_btn = render_cancel_button(appearance, cancel_btn_state.clone());

    let button_row = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_alignment(MainAxisAlignment::End)
        .with_spacing(8.0)
        .with_child(cancel_btn)
        .with_child(confirm_btn)
        .finish();

    let button_stack = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(8.0)
        .with_child(render_button_with_wrap(
            confirm_label,
            true,
            true,
            appearance,
            confirm_action,
            confirm_btn_state,
            Some("sftp_btn:dialog_confirm"),
        ))
        .with_child(render_button_with_wrap(
            &crate::t!("fm-dlg-cancel"),
            false,
            true,
            appearance,
            SftpBrowserAction::CloseDialog,
            cancel_btn_state,
            Some("sftp_btn:dialog_cancel"),
        ))
        .finish();

    let buttons = SizeConstraintSwitch::new(
        button_row,
        vec![(
            SizeConstraintCondition::WidthLessThan(button_stack_breakpoint),
            button_stack,
        )],
    )
    .finish();

    let content = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(12.0)
        .with_child(title_bar)
        .with_child(desc_el)
        .with_child(buttons)
        .finish();

    let dialog_body = ConstrainedBox::new(dialog_shell(content, appearance))
        .with_max_width(max_width)
        .with_max_height(DIALOG_MAX_HEIGHT)
        .finish();

    wrap_dismiss(dialog_body)
}

/// Render the cross-connection overwrite prompt: some destination files already
/// exist, so offer to Overwrite them all or Skip them. The title-bar X (and
/// click-outside) skips, since the non-conflicting files already started.
fn render_cross_conn_conflict(
    existing: usize,
    is_move: bool,
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_color = theme.sub_text_color(theme.background());
    let ui_font = appearance.ui_font_family();
    let ui_font_size = appearance.ui_font_size();

    let verb = if is_move {
        crate::t!("fm-verb-move")
    } else {
        crate::t!("fm-verb-copy")
    };
    let title_bar = render_title_bar(
        &crate::t!("fm-dlg-crossconn-title", verb = verb, count = existing),
        appearance,
        close_btn_state,
    );
    let desc = if existing == 1 {
        crate::t!("fm-dlg-crossconn-body-one")
    } else {
        crate::t!("fm-dlg-crossconn-body-many", count = existing)
    };
    let desc_el = Shrinkable::new(
        1.0,
        Text::new(desc, ui_font, ui_font_size)
            .with_color(sub_color.into())
            .finish(),
    )
    .finish();

    let overwrite_btn = render_button(
        &crate::t!("fm-dlg-overwrite"),
        true,
        appearance,
        SftpBrowserAction::ResolveCrossConnConflict { overwrite: true },
        confirm_btn_state,
        Some("sftp_btn:dialog_confirm"),
    );
    let skip_btn = render_button(
        &crate::t!("fm-dlg-skip"),
        false,
        appearance,
        SftpBrowserAction::ResolveCrossConnConflict { overwrite: false },
        cancel_btn_state,
        Some("sftp_btn:dialog_cancel"),
    );

    let buttons = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_alignment(MainAxisAlignment::End)
        .with_spacing(8.0)
        .with_child(skip_btn)
        .with_child(overwrite_btn)
        .finish();

    let content = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(12.0)
        .with_child(title_bar)
        .with_child(desc_el)
        .with_child(buttons)
        .finish();

    let dialog_body = ConstrainedBox::new(dialog_shell(content, appearance))
        .with_max_width(DIALOG_MAX_WIDTH)
        .with_max_height(DIALOG_MAX_HEIGHT)
        .finish();

    wrap_dismiss(dialog_body)
}

/// Render the copy/move conflict dialog: the destination already exists, so
/// offer Overwrite / Skip and their "…all remaining" variants; the title-bar X
/// (and click-outside) cancels the whole batch.
#[allow(clippy::too_many_arguments)]
fn render_copy_move_conflict(
    name: &str,
    remaining: usize,
    is_move: bool,
    appearance: &Appearance,
    overwrite_btn_state: MouseStateHandle,
    skip_btn_state: MouseStateHandle,
    overwrite_all_btn_state: MouseStateHandle,
    skip_all_btn_state: MouseStateHandle,
    rename_btn_state: MouseStateHandle,
    newer_only_btn_state: MouseStateHandle,
    rename_all_btn_state: MouseStateHandle,
    newer_only_all_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_color = theme.sub_text_color(theme.background());
    let ui_font = appearance.ui_font_family();
    let ui_font_size = appearance.ui_font_size();

    let verb = if is_move {
        crate::t!("fm-verb-move")
    } else {
        crate::t!("fm-verb-copy")
    };
    let title_bar = render_title_bar(
        &crate::t!("fm-dlg-conflict-title", verb = verb),
        appearance,
        close_btn_state,
    );

    let desc = if remaining > 1 {
        crate::t!(
            "fm-dlg-conflict-body-remaining",
            name = name,
            remaining = remaining
        )
    } else {
        crate::t!("fm-dlg-conflict-body", name = name)
    };
    let desc_el = Shrinkable::new(
        1.0,
        Text::new(desc, ui_font, ui_font_size)
            .with_color(sub_color.into())
            .finish(),
    )
    .finish();

    let overwrite_btn = render_button_with_wrap(
        &crate::t!("fm-dlg-overwrite"),
        true,
        true,
        appearance,
        SftpBrowserAction::OverwriteConflict { all: false },
        overwrite_btn_state,
        Some("sftp_btn:dialog_confirm"),
    );
    let skip_btn = render_button_with_wrap(
        &crate::t!("fm-dlg-skip"),
        false,
        true,
        appearance,
        SftpBrowserAction::SkipConflict { all: false },
        skip_btn_state,
        Some("sftp_btn:dialog_cancel"),
    );
    let overwrite_all_btn = render_button_with_wrap(
        &crate::t!("fm-dlg-overwrite-all"),
        false,
        true,
        appearance,
        SftpBrowserAction::OverwriteConflict { all: true },
        overwrite_all_btn_state,
        Some("sftp_btn:dialog_overwrite_all"),
    );
    let skip_all_btn = render_button_with_wrap(
        &crate::t!("fm-dlg-skip-all"),
        false,
        true,
        appearance,
        SftpBrowserAction::SkipConflict { all: true },
        skip_all_btn_state,
        Some("sftp_btn:dialog_skip_all"),
    );
    let rename_btn = render_button_with_wrap(
        &crate::t!("fm-dlg-rename-copy"),
        false,
        true,
        appearance,
        SftpBrowserAction::RenameConflict { all: false },
        rename_btn_state,
        Some("sftp_btn:dialog_rename"),
    );
    let newer_only_btn = render_button_with_wrap(
        &crate::t!("fm-dlg-newer-only"),
        false,
        true,
        appearance,
        SftpBrowserAction::NewerOnlyConflict { all: false },
        newer_only_btn_state,
        Some("sftp_btn:dialog_newer_only"),
    );
    let rename_all_btn = render_button_with_wrap(
        &crate::t!("fm-dlg-rename-copy-all"),
        false,
        true,
        appearance,
        SftpBrowserAction::RenameConflict { all: true },
        rename_all_btn_state,
        Some("sftp_btn:dialog_rename_all"),
    );
    let newer_only_all_btn = render_button_with_wrap(
        &crate::t!("fm-dlg-newer-only-all"),
        false,
        true,
        appearance,
        SftpBrowserAction::NewerOnlyConflict { all: true },
        newer_only_all_btn_state,
        Some("sftp_btn:dialog_newer_only_all"),
    );

    // Keep every conflict action inside the dialog, including long translated labels.
    // WrapFill supplies a finite label width instead of merely clipping an oversized child.
    let primary_buttons = Wrap::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_alignment(MainAxisAlignment::End)
        .with_spacing(8.0)
        .with_run_spacing(8.0)
        .with_child(WrapFill::new(BUTTON_MIN_WIDTH, overwrite_btn).finish())
        .with_child(WrapFill::new(BUTTON_MIN_WIDTH, skip_btn).finish())
        .with_child(WrapFill::new(BUTTON_MIN_WIDTH, rename_btn).finish())
        .with_child(WrapFill::new(BUTTON_MIN_WIDTH, newer_only_btn).finish())
        .finish();
    let all_buttons = Wrap::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_alignment(MainAxisAlignment::End)
        .with_spacing(8.0)
        .with_run_spacing(8.0)
        .with_child(WrapFill::new(BUTTON_MIN_WIDTH, overwrite_all_btn).finish())
        .with_child(WrapFill::new(BUTTON_MIN_WIDTH, skip_all_btn).finish())
        .with_child(WrapFill::new(BUTTON_MIN_WIDTH, rename_all_btn).finish())
        .with_child(WrapFill::new(BUTTON_MIN_WIDTH, newer_only_all_btn).finish())
        .finish();
    let buttons = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(8.0)
        .with_child(primary_buttons)
        .with_child(all_buttons)
        .finish();

    let content = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(12.0)
        .with_child(title_bar)
        .with_child(desc_el)
        .with_child(buttons)
        .finish();

    let dialog_body = ConstrainedBox::new(dialog_shell(content, appearance))
        .with_max_width(DIALOG_MAX_WIDTH)
        .with_max_height(DIALOG_MAX_HEIGHT)
        .finish();

    wrap_dismiss(dialog_body)
}

/// One selectable row of the target picker: a full-width button showing a
/// candidate pane's `host · path`, dispatching `PickCopyMoveTarget(index)`.
/// The pane's current transfer target carries a check mark.
fn render_target_row(
    row: &TargetPickerRow,
    index: usize,
    appearance: &Appearance,
    mouse_state: MouseStateHandle,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let ui_font = appearance.ui_font_family();
    let ui_font_size = appearance.ui_font_size();
    let text_color = theme.active_ui_text_color();
    let bg = theme.surface_2();
    let check_color = theme.accent();
    let label_owned = row.label.clone();
    let selected = row.selected;

    Hoverable::new(mouse_state, move |_| {
        let text_el = Shrinkable::new(
            1.0,
            Text::new(label_owned.clone(), ui_font, ui_font_size)
                .with_color(text_color.into())
                .finish(),
        )
        .finish();
        let mut line = Flex::row()
            .with_main_axis_alignment(MainAxisAlignment::Start)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_main_axis_size(MainAxisSize::Max)
            .with_spacing(6.0)
            .with_child(text_el);
        if selected {
            line = line.with_child(
                ConstrainedBox::new(Icon::Check.to_warpui_icon(check_color).finish())
                    .with_width(14.0)
                    .with_height(14.0)
                    .finish(),
            );
        }
        Container::new(
            ConstrainedBox::new(line.finish())
                .with_height(BUTTON_HEIGHT)
                .finish(),
        )
        .with_background(bg)
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)))
        .finish()
    })
    .with_cursor(Cursor::PointingHand)
    .on_click(move |ctx, _, _| {
        ctx.dispatch_typed_action(SftpBrowserAction::PickCopyMoveTarget(index));
    })
    .finish()
}

/// Destination picker: a titled dialog naming the pending operation's source
/// and listing every candidate pane as a full-width row, the source's own tab
/// first. Picking one routes the copy/move (or, without an operation, makes it
/// the pane's transfer target); Cancel/X aborts. `row_btn_states` holds one
/// mouse-state handle per row, in the same order.
fn render_target_picker(
    is_move: Option<bool>,
    source: Option<&str>,
    rows: &[TargetPickerRow],
    appearance: &Appearance,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
    row_btn_states: &[MouseStateHandle],
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_color = theme.sub_text_color(theme.background());
    let ui_font = appearance.ui_font_family();
    let ui_font_size = appearance.ui_font_size();

    let title = match is_move {
        Some(is_move) => {
            let verb = if is_move {
                crate::t!("fm-verb-move")
            } else {
                crate::t!("fm-verb-copy")
            };
            crate::t!("fm-dlg-picker-title", verb = verb)
        }
        None => crate::t!("fm-dlg-picker-title-target"),
    };
    let title_bar = render_title_bar(&title, appearance, close_btn_state);

    let mut content = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(12.0)
        .with_child(title_bar);
    if let Some(source) = source {
        content = content.with_child(
            Text::new(source.to_string(), ui_font, ui_font_size)
                .with_color(theme.active_ui_text_color().into())
                .finish(),
        );
    }
    content = content.with_child(
        Shrinkable::new(
            1.0,
            Text::new(crate::t!("fm-dlg-picker-body"), ui_font, ui_font_size)
                .with_color(sub_color.into())
                .finish(),
        )
        .finish(),
    );

    // Tab headings only matter once a candidate lives in another tab.
    let grouped = rows.iter().any(|row| row.other_tab);
    let mut list = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(6.0);
    let mut heading_for: Option<bool> = None;
    for (index, row) in rows.iter().enumerate() {
        if grouped && heading_for != Some(row.other_tab) {
            heading_for = Some(row.other_tab);
            let heading = if row.other_tab {
                crate::t!("fm-dlg-picker-other-tabs")
            } else {
                crate::t!("fm-dlg-picker-this-tab")
            };
            list = list.with_child(
                Text::new(heading, ui_font, ui_font_size)
                    .with_color(sub_color.into())
                    .finish(),
            );
        }
        let state = row_btn_states.get(index).cloned().unwrap_or_default();
        list = list.with_child(render_target_row(row, index, appearance, state));
    }

    let buttons = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_alignment(MainAxisAlignment::End)
        .with_spacing(8.0)
        .with_child(render_cancel_button(appearance, cancel_btn_state))
        .finish();

    let content = content
        .with_child(list.finish())
        .with_child(buttons)
        .finish();

    let dialog_body = ConstrainedBox::new(dialog_shell(content, appearance))
        .with_max_width(DIALOG_MAX_WIDTH)
        .with_max_height(DIALOG_MAX_HEIGHT)
        .finish();

    wrap_dismiss(dialog_body)
}

/// Wrap dialog content in Dismiss + centered container.
fn wrap_dismiss(dialog_content: Box<dyn Element>) -> Box<dyn Element> {
    Dismiss::new(dialog_content)
        .prevent_interaction_with_other_elements()
        .on_dismiss(|ctx, _| {
            ctx.dispatch_typed_action(SftpBrowserAction::CloseDialog);
        })
        .finish()
}

/// Body text of the delete confirmation.
///
/// Folders are counted apart from files and always announced together with
/// their contents, because deleting a folder is recursive: "Willst du
/// 3 Ordner (inkl. Inhalt) und 5 Dateien wirklich löschen?". `is_dirs`
/// corresponds 1:1 with `paths`; a symlink is not a folder here (deleting it
/// removes only the link).
pub(crate) fn delete_confirm_body(paths: &[PathBuf], is_dirs: &[bool]) -> String {
    let folders = (0..paths.len())
        .filter(|&index| is_dirs.get(index).copied().unwrap_or(false))
        .count();
    let files = paths.len() - folders;
    if let [path] = paths {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
        return if folders == 1 {
            crate::t!("fm-dlg-delete-body-one-folder", name = name)
        } else {
            crate::t!("fm-dlg-delete-body-one", name = name)
        };
    }
    let folder_count = crate::t!("fm-count-folders", count = folders);
    let file_count = crate::t!("fm-count-files", count = files);
    match (folders, files) {
        (0, _) => crate::t!("fm-dlg-delete-body-files", files = file_count),
        (_, 0) => crate::t!("fm-dlg-delete-body-folders", folders = folder_count),
        _ => crate::t!(
            "fm-dlg-delete-body-mixed",
            folders = folder_count,
            files = file_count
        ),
    }
}

/// Render delete confirmation dialog.
fn render_delete_confirm(
    paths: &[PathBuf],
    is_dirs: &[bool],
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    let desc = delete_confirm_body(paths, is_dirs);

    render_confirm_dialog(
        &crate::t!("fm-dlg-delete-title"),
        &desc,
        &crate::t!("fm-dlg-delete"),
        SftpBrowserAction::ConfirmDelete,
        DIALOG_MAX_WIDTH,
        BUTTON_STACK_BREAKPOINT,
        appearance,
        confirm_btn_state,
        cancel_btn_state,
        close_btn_state,
    )
}

/// Render rename dialog.
fn render_rename(
    original_name: &str,
    editor: &ViewHandle<EditorView>,
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_color = theme.sub_text_color(theme.background());
    let ui_font = appearance.ui_font_family();
    let ui_font_size = appearance.ui_font_size();

    // Title bar
    let title_bar = render_title_bar(
        &crate::t!("fm-dlg-rename-title"),
        appearance,
        close_btn_state,
    );

    // Current name hint
    let hint = crate::t!("fm-dlg-rename-hint", name = original_name);
    let hint_el = Shrinkable::new(
        1.0,
        Text::new(hint, ui_font, ui_font_size)
            .with_color(sub_color.into())
            .finish(),
    )
    .finish();

    // Editor — Shrinkable + Clipped to prevent long filename overflow
    let editor_el = Container::new(
        Shrinkable::new(1.0, Clipped::new(ChildView::new(editor).finish()).finish()).finish(),
    )
    .with_padding_left(8.0)
    .with_padding_right(8.0)
    .with_padding_top(4.0)
    .with_padding_bottom(4.0)
    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)))
    .with_background(theme.surface_2())
    .finish();

    // Buttons
    let confirm_btn = render_button(
        &crate::t!("fm-dlg-confirm"),
        true,
        appearance,
        SftpBrowserAction::ConfirmRename,
        confirm_btn_state,
        Some("sftp_btn:dialog_confirm"),
    );
    let cancel_btn = render_cancel_button(appearance, cancel_btn_state);

    let buttons = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_alignment(MainAxisAlignment::End)
        .with_spacing(8.0)
        .with_child(cancel_btn)
        .with_child(confirm_btn)
        .finish();

    let content = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(12.0)
        .with_child(title_bar)
        .with_child(hint_el)
        .with_child(editor_el)
        .with_child(buttons)
        .finish();

    let dialog_body = ConstrainedBox::new(dialog_shell(content, appearance))
        .with_max_width(DIALOG_MAX_WIDTH)
        .with_max_height(DIALOG_MAX_HEIGHT)
        .finish();

    wrap_dismiss(dialog_body)
}

/// Render create folder dialog.
fn render_create_folder(
    editor: &ViewHandle<EditorView>,
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    let theme = appearance.theme();

    // Title bar
    let title_bar = render_title_bar(
        &crate::t!("fm-dlg-newfolder-title"),
        appearance,
        close_btn_state,
    );

    // Editor
    let editor_el = Container::new(
        Shrinkable::new(1.0, Clipped::new(ChildView::new(editor).finish()).finish()).finish(),
    )
    .with_padding_left(8.0)
    .with_padding_right(8.0)
    .with_padding_top(4.0)
    .with_padding_bottom(4.0)
    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)))
    .with_background(theme.surface_2())
    .finish();

    // Buttons
    let confirm_btn = render_button(
        &crate::t!("fm-dlg-create"),
        true,
        appearance,
        SftpBrowserAction::ConfirmNewFolder,
        confirm_btn_state,
        Some("sftp_btn:dialog_confirm"),
    );
    let cancel_btn = render_cancel_button(appearance, cancel_btn_state);

    let buttons = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_alignment(MainAxisAlignment::End)
        .with_spacing(8.0)
        .with_child(cancel_btn)
        .with_child(confirm_btn)
        .finish();

    let content = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(12.0)
        .with_child(title_bar)
        .with_child(editor_el)
        .with_child(buttons)
        .finish();

    let dialog_body = ConstrainedBox::new(dialog_shell(content, appearance))
        .with_max_width(DIALOG_MAX_WIDTH)
        .with_max_height(DIALOG_MAX_HEIGHT)
        .finish();

    wrap_dismiss(dialog_body)
}

/// Render single property row (label + value).
fn detail_row(label: &str, value: &str, appearance: &Appearance) -> Box<dyn Element> {
    let theme = appearance.theme();
    let sub_color = theme.sub_text_color(theme.background());
    let text_color = theme.active_ui_text_color();
    let ui_font = appearance.ui_font_family();
    let ui_font_size = appearance.ui_font_size();

    let label_el = ConstrainedBox::new(
        Text::new(label.to_string(), ui_font, ui_font_size)
            .with_color(sub_color.into())
            .finish(),
    )
    .with_width(80.0)
    .finish();

    let value_el = Shrinkable::new(
        1.0,
        Text::new(value.to_string(), ui_font, ui_font_size)
            .with_color(text_color.into())
            .finish(),
    )
    .finish();

    Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_spacing(8.0)
        .with_child(label_el)
        .with_child(value_el)
        .finish()
}

/// Render file details dialog.
fn render_file_details(
    entry: &FileEntry,
    appearance: &Appearance,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    // Title bar
    let title_bar = render_title_bar(
        &crate::t!("fm-dlg-details-title"),
        appearance,
        close_btn_state,
    );

    // Type
    let type_str = match entry.file_type {
        crate::sftp_manager::types::FileEntryType::File => crate::t!("fm-dlg-type-file"),
        crate::sftp_manager::types::FileEntryType::Directory => crate::t!("fm-dlg-type-dir"),
        crate::sftp_manager::types::FileEntryType::Symlink => crate::t!("fm-dlg-type-symlink"),
        crate::sftp_manager::types::FileEntryType::Other => crate::t!("fm-dlg-type-other"),
    };

    // Build property rows
    let mut rows = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(8.0);

    rows.add_child(detail_row(
        &crate::t!("fm-dlg-detail-type"),
        &type_str,
        appearance,
    ));
    rows.add_child(detail_row(
        &crate::t!("fm-dlg-detail-size"),
        &format_size(entry.size),
        appearance,
    ));
    let modified = entry.modified.as_deref().unwrap_or("--");
    rows.add_child(detail_row(
        &crate::t!("fm-dlg-detail-modified"),
        modified,
        appearance,
    ));
    let permissions = entry.permissions.as_deref().unwrap_or("--");
    rows.add_child(detail_row(
        &crate::t!("fm-dlg-detail-permissions"),
        permissions,
        appearance,
    ));
    rows.add_child(detail_row(
        &crate::t!("fm-dlg-detail-path"),
        &entry.path.display().to_string(),
        appearance,
    ));

    // Close button
    let close_btn = render_cancel_button(appearance, cancel_btn_state);

    let content = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_spacing(12.0)
        .with_child(title_bar)
        .with_child(
            ConstrainedBox::new(rows.finish())
                .with_max_height(250.0)
                .finish(),
        )
        .with_child(close_btn)
        .finish();

    let dialog_body = ConstrainedBox::new(dialog_shell(content, appearance))
        .with_max_width(DIALOG_MAX_WIDTH)
        .with_max_height(DIALOG_MAX_HEIGHT)
        .finish();

    wrap_dismiss(dialog_body)
}

/// Render move dialog.
fn render_move_dialog(
    source: &Path,
    target_dir: &Path,
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    let source_name = source
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let target_display = target_dir.display().to_string();
    let desc = crate::t!(
        "fm-dlg-move-body",
        name = source_name,
        target = target_display
    );

    render_confirm_dialog(
        &crate::t!("fm-dlg-move-title"),
        &desc,
        &crate::t!("fm-verb-move"),
        SftpBrowserAction::ConfirmMove,
        DIALOG_MAX_WIDTH,
        BUTTON_STACK_BREAKPOINT,
        appearance,
        confirm_btn_state,
        cancel_btn_state,
        close_btn_state,
    )
}

/// Render overwrite confirmation dialog.
#[allow(clippy::too_many_arguments)]
fn render_overwrite_confirm(
    _source: &PathBuf,
    target: &Path,
    _file_size: u64,
    direction: TransferDirection,
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    let target_name = target
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let desc = match direction {
        TransferDirection::Upload => crate::t!("fm-dlg-overwrite-upload-body", name = target_name),
        TransferDirection::Download => {
            crate::t!("fm-dlg-overwrite-download-body", name = target_name)
        }
        TransferDirection::Copy => {
            unreachable!("copy direction is not used by overwrite dialogs")
        }
    };

    render_confirm_dialog(
        &crate::t!("fm-dlg-overwrite-title"),
        &desc,
        &crate::t!("fm-dlg-overwrite"),
        SftpBrowserAction::ConfirmOverwrite,
        DIALOG_MAX_WIDTH,
        BUTTON_STACK_BREAKPOINT,
        appearance,
        confirm_btn_state,
        cancel_btn_state,
        close_btn_state,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_unknown_host_key_confirm(
    host: &str,
    port: u16,
    fingerprint_sha256: &str,
    key_type: &str,
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    render_confirm_dialog(
        &crate::t!("fm-dlg-host-key-title"),
        &crate::t!(
            "fm-dlg-host-key-body",
            host = host,
            port = port,
            key_type = key_type,
            fingerprint = fingerprint_sha256
        ),
        &crate::t!("fm-dlg-host-key-confirm"),
        SftpBrowserAction::ConfirmUnknownHostKey,
        HOST_KEY_DIALOG_MAX_WIDTH,
        HOST_KEY_BUTTON_STACK_BREAKPOINT,
        appearance,
        confirm_btn_state,
        cancel_btn_state,
        close_btn_state,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_changed_host_key_confirm(
    host: &str,
    port: u16,
    fingerprint_sha256: &str,
    key_type: &str,
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
) -> Box<dyn Element> {
    render_confirm_dialog(
        &crate::t!("fm-dlg-host-key-changed-title"),
        &crate::t!(
            "fm-dlg-host-key-changed-body",
            host = host,
            port = port,
            key_type = key_type,
            fingerprint = fingerprint_sha256
        ),
        &crate::t!("fm-dlg-host-key-changed-confirm"),
        SftpBrowserAction::ConfirmChangedHostKey,
        HOST_KEY_DIALOG_MAX_WIDTH,
        HOST_KEY_BUTTON_STACK_BREAKPOINT,
        appearance,
        confirm_btn_state,
        cancel_btn_state,
        close_btn_state,
    )
}

/// Render dialog (main entry point).
///
/// Dispatch to the corresponding render function based on dialog type.
#[allow(clippy::too_many_arguments)]
pub fn render_dialog(
    dialog: &Dialog,
    rename_editor: &ViewHandle<EditorView>,
    new_folder_editor: &ViewHandle<EditorView>,
    appearance: &Appearance,
    confirm_btn_state: MouseStateHandle,
    cancel_btn_state: MouseStateHandle,
    close_btn_state: MouseStateHandle,
    overwrite_all_btn_state: MouseStateHandle,
    skip_all_btn_state: MouseStateHandle,
    rename_conflict_btn_state: MouseStateHandle,
    newer_only_conflict_btn_state: MouseStateHandle,
    rename_all_btn_state: MouseStateHandle,
    newer_only_all_btn_state: MouseStateHandle,
    target_pick_btn_states: &[MouseStateHandle],
) -> Box<dyn Element> {
    match dialog {
        Dialog::CopyMoveTargetPicker {
            is_move,
            source,
            rows,
        } => render_target_picker(
            *is_move,
            source.as_deref(),
            rows,
            appearance,
            cancel_btn_state,
            close_btn_state,
            target_pick_btn_states,
        ),
        Dialog::CopyMoveConflict {
            name,
            remaining,
            is_move,
        } => render_copy_move_conflict(
            name,
            *remaining,
            *is_move,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            overwrite_all_btn_state,
            skip_all_btn_state,
            rename_conflict_btn_state,
            newer_only_conflict_btn_state,
            rename_all_btn_state,
            newer_only_all_btn_state,
            close_btn_state,
        ),
        Dialog::CrossConnConflict { existing, is_move } => render_cross_conn_conflict(
            *existing,
            *is_move,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            close_btn_state,
        ),
        Dialog::DeleteConfirm { paths, is_dirs, .. } => render_delete_confirm(
            paths,
            is_dirs,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            close_btn_state,
        ),
        Dialog::Rename { original_name, .. } => render_rename(
            original_name,
            rename_editor,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            close_btn_state,
        ),
        Dialog::CreateFolder { .. } => render_create_folder(
            new_folder_editor,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            close_btn_state,
        ),
        Dialog::FileDetails { entry } => {
            render_file_details(entry, appearance, cancel_btn_state, close_btn_state)
        }
        Dialog::Move { source, target_dir } => render_move_dialog(
            source,
            target_dir,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            close_btn_state,
        ),
        Dialog::OverwriteConfirm {
            source,
            target,
            file_size,
            direction,
        } => render_overwrite_confirm(
            source,
            target,
            *file_size,
            *direction,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            close_btn_state,
        ),
        Dialog::ConfirmUnknownHostKey {
            host,
            port,
            fingerprint_sha256,
            key_type,
        } => render_unknown_host_key_confirm(
            host,
            *port,
            fingerprint_sha256,
            key_type,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            close_btn_state,
        ),
        Dialog::ConfirmChangedHostKey {
            host,
            port,
            fingerprint_sha256,
            key_type,
        } => render_changed_host_key_confirm(
            host,
            *port,
            fingerprint_sha256,
            key_type,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            close_btn_state,
        ),
        Dialog::CloseTransferPanelConfirm => render_confirm_dialog(
            &crate::t!("fm-dlg-close-transfer-title"),
            &crate::t!("fm-dlg-close-transfer-body"),
            &crate::t!("fm-dlg-close"),
            SftpBrowserAction::ConfirmCloseTransferPanel,
            DIALOG_MAX_WIDTH,
            BUTTON_STACK_BREAKPOINT,
            appearance,
            confirm_btn_state,
            cancel_btn_state,
            close_btn_state,
        ),
    }
}

#[cfg(test)]
#[path = "dialogs_tests.rs"]
mod tests;
