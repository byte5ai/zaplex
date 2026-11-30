use warpui::{
    elements::{ChildView, Dismiss, Empty},
    AppContext, Element, Entity, SingletonEntity, TypedActionView, View, ViewContext, ViewHandle,
};

use crate::{
    appearance::Appearance,
    ui_components::modal_frame::{self, ConfirmKind},
    view_components::action_button::ActionButton,
};

pub enum DestructiveMCPConfirmationDialogEvent {
    Cancel,
    Confirm(DestructiveMCPConfirmationDialogVariant),
}

#[derive(Clone, Debug)]
pub enum DestructiveMCPConfirmationDialogAction {
    Cancel,
    Confirm,
}

#[derive(Default)]
struct DestructiveMCPConfirmationDialogDisplayOptions {
    title_text: String,
    description_text: String,
    confirm_button_label: String,
    cancel_button_label: String,
}

impl DestructiveMCPConfirmationDialogDisplayOptions {
    pub fn new(
        title_text: String,
        description_text: String,
        confirm_button_label: String,
        cancel_button_label: String,
    ) -> Self {
        Self {
            title_text,
            description_text,
            confirm_button_label,
            cancel_button_label,
        }
    }
}

#[derive(Debug, Clone)]
pub enum DestructiveMCPConfirmationDialogVariant {
    DeleteLocal,
}

impl From<&DestructiveMCPConfirmationDialogVariant>
    for DestructiveMCPConfirmationDialogDisplayOptions
{
    fn from(variant: &DestructiveMCPConfirmationDialogVariant) -> Self {
        match *variant {
            DestructiveMCPConfirmationDialogVariant::DeleteLocal => {
                DestructiveMCPConfirmationDialogDisplayOptions::new(
                    crate::t!("settings-mcp-confirm-delete-local-title"),
                    crate::t!("settings-mcp-confirm-delete-local-description"),
                    crate::t!("settings-mcp-confirm-delete-button"),
                    crate::t!("settings-mcp-confirm-cancel-button"),
                )
            }
        }
    }
}

pub struct DestructiveMCPConfirmationDialog {
    visible: bool,
    variant: DestructiveMCPConfirmationDialogVariant,
    close_button: ViewHandle<ActionButton>,
    cancel_button: ViewHandle<ActionButton>,
    confirm_button: ViewHandle<ActionButton>,
}

impl DestructiveMCPConfirmationDialog {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let close_button = ctx.add_typed_action_view(|_| {
            modal_frame::close_button(DestructiveMCPConfirmationDialogAction::Cancel)
        });
        let cancel_button = ctx.add_typed_action_view(|_| {
            modal_frame::cancel_button("", DestructiveMCPConfirmationDialogAction::Cancel)
        });
        let confirm_button = ctx.add_typed_action_view(|_| {
            modal_frame::confirm_button(
                "",
                ConfirmKind::Destructive,
                DestructiveMCPConfirmationDialogAction::Confirm,
            )
        });

        Self {
            visible: false,
            variant: DestructiveMCPConfirmationDialogVariant::DeleteLocal,
            close_button,
            cancel_button,
            confirm_button,
        }
    }

    pub fn show(
        &mut self,
        variant: DestructiveMCPConfirmationDialogVariant,
        ctx: &mut ViewContext<Self>,
    ) {
        let display_options: DestructiveMCPConfirmationDialogDisplayOptions = (&variant).into();

        self.cancel_button.update(ctx, |button, ctx| {
            button.set_label(display_options.cancel_button_label.clone(), ctx);
        });
        self.confirm_button.update(ctx, |button, ctx| {
            button.set_label(display_options.confirm_button_label.clone(), ctx);
        });

        self.variant = variant;
        self.visible = true;

        ctx.notify();
    }

    pub fn hide(&mut self, ctx: &mut ViewContext<Self>) {
        self.visible = false;
        ctx.notify();
    }
}

impl Entity for DestructiveMCPConfirmationDialog {
    type Event = DestructiveMCPConfirmationDialogEvent;
}

impl View for DestructiveMCPConfirmationDialog {
    fn ui_name() -> &'static str {
        "DestructiveMCPConfirmationDialog"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        if !self.visible {
            return Empty::new().finish();
        }

        let appearance = Appearance::as_ref(app);
        let display_options: DestructiveMCPConfirmationDialogDisplayOptions =
            (&self.variant).into();

        // The edit page places this card itself, so it uses the card
        // without the full-window overlay.
        let dialog = modal_frame::confirmation_card(
            display_options.title_text.clone(),
            modal_frame::modal_body_text(display_options.description_text.clone(), appearance),
            ChildView::new(&self.close_button).finish(),
            modal_frame::modal_footer(
                ChildView::new(&self.cancel_button).finish(),
                ChildView::new(&self.confirm_button).finish(),
            ),
            appearance,
        );

        Dismiss::new(dialog)
            .prevent_interaction_with_other_elements()
            .on_dismiss(|ctx, _app| {
                ctx.dispatch_typed_action(DestructiveMCPConfirmationDialogAction::Cancel)
            })
            .finish()
    }
}

impl TypedActionView for DestructiveMCPConfirmationDialog {
    type Action = DestructiveMCPConfirmationDialogAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            DestructiveMCPConfirmationDialogAction::Cancel => {
                ctx.emit(DestructiveMCPConfirmationDialogEvent::Cancel)
            }
            DestructiveMCPConfirmationDialogAction::Confirm => ctx.emit(
                DestructiveMCPConfirmationDialogEvent::Confirm(self.variant.clone()),
            ),
        }
    }
}
