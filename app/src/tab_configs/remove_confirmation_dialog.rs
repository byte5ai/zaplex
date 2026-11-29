use std::path::PathBuf;

use warpui::{
    elements::ChildView, keymap::Keystroke, AppContext, Element, Entity, SingletonEntity,
    TypedActionView, View, ViewContext, ViewHandle,
};

use crate::{
    appearance::Appearance,
    ui_components::modal_frame::{self, ConfirmKind},
    view_components::action_button::{ActionButton, KeystrokeSource},
};

pub(crate) fn init(app: &mut AppContext) {
    use warpui::keymap::macros::*;

    app.register_fixed_bindings(modal_frame::confirmation_bindings(
        RemoveTabConfigConfirmationAction::Cancel,
        RemoveTabConfigConfirmationAction::Confirm,
        id!(RemoveTabConfigConfirmationDialog::ui_name()),
    ));
}

#[cfg_attr(target_family = "wasm", allow(dead_code))]
pub(crate) enum RemoveTabConfigConfirmationEvent {
    Confirm { path: PathBuf },
    Cancel,
}

#[derive(Clone, Debug)]
pub(crate) enum RemoveTabConfigConfirmationAction {
    Confirm,
    Cancel,
}

pub(crate) struct RemoveTabConfigConfirmationDialog {
    close_button: ViewHandle<ActionButton>,
    cancel_button: ViewHandle<ActionButton>,
    confirm_button: ViewHandle<ActionButton>,
    config_name: String,
    config_path: Option<PathBuf>,
}

impl RemoveTabConfigConfirmationDialog {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let close_button = ctx.add_typed_action_view(|_| {
            modal_frame::close_button(RemoveTabConfigConfirmationAction::Cancel)
        });
        let cancel_button = ctx.add_typed_action_view(|_| {
            modal_frame::cancel_button(
                crate::t!("common-cancel"),
                RemoveTabConfigConfirmationAction::Cancel,
            )
        });

        let enter_keystroke = Keystroke::parse("enter").expect("Valid keystroke");
        let confirm_button = ctx.add_typed_action_view(|ctx| {
            modal_frame::confirm_button(
                crate::t!("common-remove"),
                ConfirmKind::Destructive,
                RemoveTabConfigConfirmationAction::Confirm,
            )
            .with_keybinding(KeystrokeSource::Fixed(enter_keystroke), ctx)
        });

        Self {
            close_button,
            cancel_button,
            confirm_button,
            config_name: String::new(),
            config_path: None,
        }
    }

    pub fn set_config(&mut self, name: String, path: PathBuf) {
        self.config_name = name;
        self.config_path = Some(path);
    }
}

impl Entity for RemoveTabConfigConfirmationDialog {
    type Event = RemoveTabConfigConfirmationEvent;
}

impl View for RemoveTabConfigConfirmationDialog {
    fn ui_name() -> &'static str {
        "RemoveTabConfigConfirmationDialog"
    }

    fn on_focus(&mut self, _focus_ctx: &warpui::FocusContext, ctx: &mut ViewContext<Self>) {
        ctx.focus_self();
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        modal_frame::confirmation_modal(
            crate::t!("tab-config-remove-title", name = self.config_name.clone()),
            modal_frame::modal_body_text(
                crate::t!("tab-config-remove-body"),
                Appearance::as_ref(app),
            ),
            ChildView::new(&self.close_button).finish(),
            modal_frame::modal_footer(
                ChildView::new(&self.cancel_button).finish(),
                ChildView::new(&self.confirm_button).finish(),
            ),
            RemoveTabConfigConfirmationAction::Cancel,
            app,
        )
    }
}

impl TypedActionView for RemoveTabConfigConfirmationDialog {
    type Action = RemoveTabConfigConfirmationAction;

    fn handle_action(
        &mut self,
        action: &RemoveTabConfigConfirmationAction,
        ctx: &mut ViewContext<Self>,
    ) {
        match action {
            RemoveTabConfigConfirmationAction::Confirm => {
                let Some(path) = self.config_path.clone() else {
                    log::error!("Remove confirm button pressed with no config path");
                    return;
                };
                ctx.emit(RemoveTabConfigConfirmationEvent::Confirm { path });
            }
            RemoveTabConfigConfirmationAction::Cancel => {
                ctx.emit(RemoveTabConfigConfirmationEvent::Cancel);
            }
        }
    }
}
