use warpui::{
    elements::ChildView, keymap::Keystroke, AppContext, Element, Entity, SingletonEntity,
    TypedActionView, View, ViewContext, ViewHandle,
};

use crate::{
    ai::agent::conversation::AIConversationId,
    appearance::Appearance,
    ui_components::modal_frame::{self, ConfirmKind},
    view_components::action_button::{ActionButton, KeystrokeSource},
};

pub fn init(app: &mut AppContext) {
    use warpui::keymap::macros::*;

    app.register_fixed_bindings(modal_frame::confirmation_bindings(
        DeleteConversationConfirmationAction::Cancel,
        DeleteConversationConfirmationAction::Confirm,
        id!(DeleteConversationConfirmationDialog::ui_name()),
    ));
}

#[derive(Clone)]
pub struct DeleteConversationDialogSource {
    pub conversation_id: AIConversationId,
    pub conversation_title: String,
    pub terminal_view_id: Option<warpui::EntityId>,
}

pub struct DeleteConversationConfirmationDialog {
    close_button: ViewHandle<ActionButton>,
    cancel_button: ViewHandle<ActionButton>,
    delete_button: ViewHandle<ActionButton>,
    source: Option<DeleteConversationDialogSource>,
}

impl DeleteConversationConfirmationDialog {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let close_button = ctx.add_typed_action_view(|_| {
            modal_frame::close_button(DeleteConversationConfirmationAction::Cancel)
        });
        let cancel_button = ctx.add_typed_action_view(|_| {
            modal_frame::cancel_button(
                crate::t!("common-cancel"),
                DeleteConversationConfirmationAction::Cancel,
            )
        });

        let enter_keystroke = Keystroke::parse("enter").expect("Valid keystroke");
        let delete_button = ctx.add_typed_action_view(|ctx| {
            modal_frame::confirm_button(
                crate::t!("common-delete"),
                ConfirmKind::Destructive,
                DeleteConversationConfirmationAction::Confirm,
            )
            .with_keybinding(KeystrokeSource::Fixed(enter_keystroke), ctx)
        });

        Self {
            close_button,
            cancel_button,
            delete_button,
            source: None,
        }
    }

    pub fn set_source(&mut self, source: DeleteConversationDialogSource) {
        self.source = Some(source);
    }
}

impl Entity for DeleteConversationConfirmationDialog {
    type Event = DeleteConversationConfirmationEvent;
}

impl View for DeleteConversationConfirmationDialog {
    fn ui_name() -> &'static str {
        "DeleteConversationConfirmationDialog"
    }

    fn on_focus(&mut self, _focus_ctx: &warpui::FocusContext, ctx: &mut ViewContext<Self>) {
        ctx.focus_self();
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let title = match self.source.as_ref() {
            Some(source) => crate::t!(
                "conversation-delete-title",
                title = source.conversation_title.clone()
            ),
            None => crate::t!("conversation-delete-title-untitled"),
        };
        modal_frame::confirmation_modal(
            title,
            modal_frame::modal_body_text(
                crate::t!("conversation-delete-body"),
                Appearance::as_ref(app),
            ),
            ChildView::new(&self.close_button).finish(),
            modal_frame::modal_footer(
                ChildView::new(&self.cancel_button).finish(),
                ChildView::new(&self.delete_button).finish(),
            ),
            DeleteConversationConfirmationAction::Cancel,
            app,
        )
    }
}

pub enum DeleteConversationConfirmationEvent {
    Confirm {
        source: DeleteConversationDialogSource,
    },
    Cancel,
}

#[derive(Clone, Debug)]
pub enum DeleteConversationConfirmationAction {
    Confirm,
    Cancel,
}

impl TypedActionView for DeleteConversationConfirmationDialog {
    type Action = DeleteConversationConfirmationAction;

    fn handle_action(
        &mut self,
        action: &DeleteConversationConfirmationAction,
        ctx: &mut ViewContext<Self>,
    ) {
        match action {
            DeleteConversationConfirmationAction::Confirm => {
                let Some(source) = self.source.clone() else {
                    log::error!("Delete confirm button pressed with no source");
                    return;
                };
                ctx.emit(DeleteConversationConfirmationEvent::Confirm { source });
            }
            DeleteConversationConfirmationAction::Cancel => {
                ctx.emit(DeleteConversationConfirmationEvent::Cancel);
            }
        }
    }
}
