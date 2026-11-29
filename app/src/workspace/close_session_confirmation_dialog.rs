use warpui::{
    elements::ChildView, AppContext, Element, Entity, EntityId, SingletonEntity, TypedActionView,
    View, ViewContext, ViewHandle,
};

use crate::{
    appearance::Appearance,
    pane_group::PaneId,
    ui_components::modal_frame::{self, ConfirmKind},
    view_components::action_button::ActionButton,
    workspace::TabMovement,
};

pub fn init(app: &mut AppContext) {
    use warpui::keymap::macros::*;

    app.register_fixed_bindings(modal_frame::confirmation_bindings(
        CloseSessionConfirmationAction::Cancel,
        CloseSessionConfirmationAction::CloseSession,
        id!(CloseSessionConfirmationDialog::ui_name()),
    ));
}

#[allow(clippy::enum_variant_names)]
#[derive(Copy, Clone)]
/// Describes the action which opened the close session confirmation dialog
pub enum OpenDialogSource {
    /// Close a specific pane
    ClosePane {
        pane_group_id: EntityId,
        pane_id: PaneId,
    },
    /// Close a specific tab
    CloseTab { tab_index: usize },
    /// Close all tabs other than the tab_index
    CloseOtherTabs { tab_index: usize },
    /// Close all tabs to the right/left of tab_index
    CloseTabsDirection {
        tab_index: usize,
        direction: TabMovement,
    },
}

pub struct CloseSessionConfirmationDialog {
    close_button: ViewHandle<ActionButton>,
    cancel_button: ViewHandle<ActionButton>,
    confirm_button: ViewHandle<ActionButton>,
    // Source will be None if dialog was never opened, since there is no reasonable default
    open_confirmation_source: Option<OpenDialogSource>,
}

#[allow(dead_code)]
impl CloseSessionConfirmationDialog {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let close_button = ctx.add_typed_action_view(|_| {
            modal_frame::close_button(CloseSessionConfirmationAction::Cancel)
        });
        let cancel_button = ctx.add_typed_action_view(|_| {
            modal_frame::cancel_button(
                crate::t!("common-cancel"),
                CloseSessionConfirmationAction::Cancel,
            )
        });
        let confirm_button = ctx.add_typed_action_view(|_| {
            modal_frame::confirm_button(
                crate::t!("menu-tab-close"),
                ConfirmKind::Destructive,
                CloseSessionConfirmationAction::CloseSession,
            )
        });
        Self {
            close_button,
            cancel_button,
            confirm_button,
            open_confirmation_source: None,
        }
    }
    pub fn set_open_confirmation_source(&mut self, source: OpenDialogSource) {
        self.open_confirmation_source = Some(source);
    }

    pub fn get_open_confirmation_source(&self) -> Option<OpenDialogSource> {
        self.open_confirmation_source
    }
}

impl Entity for CloseSessionConfirmationDialog {
    type Event = CloseSessionConfirmationEvent;
}

impl View for CloseSessionConfirmationDialog {
    fn ui_name() -> &'static str {
        "CloseSessionConfirmation"
    }

    fn on_focus(&mut self, _focus_ctx: &warpui::FocusContext, ctx: &mut ViewContext<Self>) {
        ctx.focus_self();
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        modal_frame::confirmation_modal(
            crate::t!("workspace-close-pinned-tab-title"),
            modal_frame::modal_body_text(
                crate::t!("workspace-close-pinned-tab-body"),
                Appearance::as_ref(app),
            ),
            ChildView::new(&self.close_button).finish(),
            modal_frame::modal_footer(
                ChildView::new(&self.cancel_button).finish(),
                ChildView::new(&self.confirm_button).finish(),
            ),
            CloseSessionConfirmationAction::Cancel,
            app,
        )
    }
}

pub enum CloseSessionConfirmationEvent {
    CloseSession {
        open_confirmation_source: OpenDialogSource,
    },
    Cancel,
}

#[derive(Clone, Debug)]
pub enum CloseSessionConfirmationAction {
    CloseSession,
    Cancel,
}

impl TypedActionView for CloseSessionConfirmationDialog {
    type Action = CloseSessionConfirmationAction;

    fn handle_action(
        &mut self,
        action: &CloseSessionConfirmationAction,
        ctx: &mut ViewContext<Self>,
    ) {
        match action {
            CloseSessionConfirmationAction::CloseSession => {
                let Some(open_confirmation_source) = self.open_confirmation_source else {
                    // Should not be possible.
                    log::error!(
                        "Close session button pressed with no open confirmation dialog source"
                    );
                    return;
                };
                ctx.emit(CloseSessionConfirmationEvent::CloseSession {
                    open_confirmation_source,
                });
            }
            CloseSessionConfirmationAction::Cancel => {
                ctx.emit(CloseSessionConfirmationEvent::Cancel);
            }
        }
    }
}
