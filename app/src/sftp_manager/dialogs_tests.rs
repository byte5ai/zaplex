use super::*;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use pathfinder_geometry::vector::vec2f;
use warpui::elements::Stack;
use warpui::platform::WindowStyle;
use warpui::{
    App, AppContext, Entity, Event, Presenter, SingletonEntity, TypedActionView, View, ViewContext,
    WindowInvalidation,
};

struct ConflictDialogTestView {
    handles: [MouseStateHandle; 9],
    actions: Vec<SftpBrowserAction>,
}

impl Entity for ConflictDialogTestView {
    type Event = ();
}

impl TypedActionView for ConflictDialogTestView {
    type Action = SftpBrowserAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        self.actions.push(action.clone());
        ctx.notify();
    }
}

impl View for ConflictDialogTestView {
    fn ui_name() -> &'static str {
        "ConflictDialogTestView"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let dialog = render_copy_move_conflict(
            "conflicting-file.txt",
            2,
            false,
            Appearance::as_ref(app),
            self.handles[0].clone(),
            self.handles[1].clone(),
            self.handles[2].clone(),
            self.handles[3].clone(),
            self.handles[4].clone(),
            self.handles[5].clone(),
            self.handles[6].clone(),
            self.handles[7].clone(),
            self.handles[8].clone(),
        );
        let mut stack = Stack::new();
        stack.add_overlay_child(Align::new(dialog).finish());
        stack.finish()
    }
}

#[test]
fn conflict_actions_fit_inside_the_dialog_and_the_last_action_is_clickable() {
    App::test((), |mut app| async move {
        crate::test_util::settings::initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        for width in [280.0, DIALOG_MAX_WIDTH] {
            let (window_id, view) =
                app.add_window(WindowStyle::NotStealFocus, |_| ConflictDialogTestView {
                    handles: std::array::from_fn(|_| MouseStateHandle::default()),
                    actions: Vec::new(),
                });
            let root_view_id = app.root_view_id(window_id).unwrap();
            let presenter = Rc::new(RefCell::new(Presenter::new(window_id)));
            app.update(|ctx| {
                presenter.borrow_mut().invalidate(
                    WindowInvalidation {
                        updated: HashSet::from([root_view_id]),
                        ..Default::default()
                    },
                    ctx,
                );
                presenter
                    .borrow_mut()
                    .build_scene(vec2f(width, DIALOG_MAX_HEIGHT), 1.0, None, ctx);
            });
            let ids = [
                "sftp_btn:dialog_confirm",
                "sftp_btn:dialog_cancel",
                "sftp_btn:dialog_overwrite_all",
                "sftp_btn:dialog_skip_all",
                "sftp_btn:dialog_rename",
                "sftp_btn:dialog_newer_only",
                "sftp_btn:dialog_rename_all",
                "sftp_btn:dialog_newer_only_all",
            ];
            let bounds = ids
                .iter()
                .enumerate()
                .map(|(index, id)| {
                    presenter
                        .borrow()
                        .position_cache()
                        .get_position(id)
                        .unwrap_or_else(|| {
                            panic!("missing conflict action {index} ({id}) at width {width}")
                        })
                })
                .collect::<Vec<_>>();
            for (index, rect) in bounds.iter().enumerate() {
                assert!(rect.width() > 0.0 && rect.height() > 0.0);
                assert!(
                    rect.min_x() >= 0.0 && rect.max_x() <= width,
                    "{}",
                    ids[index]
                );
                assert!(
                    rect.min_y() >= 0.0 && rect.max_y() <= DIALOG_MAX_HEIGHT,
                    "{}",
                    ids[index]
                );
                for other in &bounds[index + 1..] {
                    assert!(
                        rect.max_x() <= other.min_x()
                            || other.max_x() <= rect.min_x()
                            || rect.max_y() <= other.min_y()
                            || other.max_y() <= rect.min_y(),
                        "conflict actions overlap"
                    );
                }
            }
            let position = bounds[7].center();
            app.update(|ctx| {
                ctx.simulate_window_event(
                    Event::LeftMouseDown {
                        position,
                        modifiers: Default::default(),
                        click_count: 1,
                        is_first_mouse: false,
                    },
                    window_id,
                    presenter.clone(),
                );
                ctx.simulate_window_event(
                    Event::LeftMouseUp {
                        position,
                        modifiers: Default::default(),
                    },
                    window_id,
                    presenter.clone(),
                );
            });
            view.read(&app, |view, _| {
                assert!(matches!(
                    view.actions.as_slice(),
                    [SftpBrowserAction::NewerOnlyConflict { all: true }]
                ));
            });
        }
    });
}

struct ConfirmDialogTestView {
    handles: [MouseStateHandle; 3],
}

impl Entity for ConfirmDialogTestView {
    type Event = ();
}

impl TypedActionView for ConfirmDialogTestView {
    type Action = SftpBrowserAction;

    fn handle_action(&mut self, _: &Self::Action, _: &mut ViewContext<Self>) {}
}

impl View for ConfirmDialogTestView {
    fn ui_name() -> &'static str {
        "ConfirmDialogTestView"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let dialog = render_confirm_dialog(
            "Delete file",
            "This can't be undone.",
            "Delete",
            SftpBrowserAction::CloseDialog,
            DIALOG_MAX_WIDTH,
            0.0,
            Appearance::as_ref(app),
            self.handles[0].clone(),
            self.handles[1].clone(),
            self.handles[2].clone(),
        );
        let mut stack = Stack::new();
        stack.add_overlay_child(Align::new(dialog).finish());
        stack.finish()
    }
}

#[test]
fn confirm_dialog_puts_cancel_left_of_the_confirming_action() {
    App::test((), |mut app| async move {
        crate::test_util::settings::initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        let (window_id, _view) =
            app.add_window(WindowStyle::NotStealFocus, |_| ConfirmDialogTestView {
                handles: std::array::from_fn(|_| MouseStateHandle::default()),
            });
        let root_view_id = app.root_view_id(window_id).unwrap();
        let presenter = Rc::new(RefCell::new(Presenter::new(window_id)));
        app.update(|ctx| {
            presenter.borrow_mut().invalidate(
                WindowInvalidation {
                    updated: HashSet::from([root_view_id]),
                    ..Default::default()
                },
                ctx,
            );
            presenter.borrow_mut().build_scene(
                vec2f(DIALOG_MAX_WIDTH, DIALOG_MAX_HEIGHT),
                1.0,
                None,
                ctx,
            );
        });
        let position = |id: &str| {
            presenter
                .borrow()
                .position_cache()
                .get_position(id)
                .unwrap_or_else(|| panic!("missing {id}"))
        };
        let cancel = position("sftp_btn:dialog_cancel");
        let confirm = position("sftp_btn:dialog_confirm");
        assert!(
            cancel.max_x() <= confirm.min_x(),
            "Cancel must sit left of the confirming action like every other dialog"
        );
    });
}
