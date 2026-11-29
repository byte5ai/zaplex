use warpui::{
    elements::{
        ChildView, ConstrainedBox, Container, CrossAxisAlignment, Flex, ParentElement, Text,
    },
    keymap::Keystroke,
    AppContext, Element, Entity, EntityId, SingletonEntity, TypedActionView, View, ViewContext,
    ViewHandle,
};

use crate::{
    ai::agent::{conversation::AIConversationId, AIAgentExchangeId},
    appearance::Appearance,
    ui_components::icons::Icon,
    ui_components::modal_frame::{self, ConfirmKind},
    view_components::action_button::{ActionButton, KeystrokeSource},
};

pub fn init(app: &mut AppContext) {
    use warpui::keymap::macros::*;

    app.register_fixed_bindings(modal_frame::confirmation_bindings(
        RewindConfirmationAction::Cancel,
        RewindConfirmationAction::Confirm,
        id!(RewindConfirmationDialog::ui_name()),
    ));
}

/// Data needed to perform the rewind action after confirmation
#[derive(Clone)]
pub struct RewindDialogSource {
    pub ai_block_view_id: EntityId,
    pub exchange_id: AIAgentExchangeId,
    pub conversation_id: AIConversationId,
}

pub struct RewindConfirmationDialog {
    close_button: ViewHandle<ActionButton>,
    cancel_button: ViewHandle<ActionButton>,
    confirm_button: ViewHandle<ActionButton>,
    /// Source will be None if dialog was never opened
    rewind_source: Option<RewindDialogSource>,
}

impl RewindConfirmationDialog {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let close_button = ctx
            .add_typed_action_view(|_| modal_frame::close_button(RewindConfirmationAction::Cancel));
        let cancel_button = ctx.add_typed_action_view(|_| {
            modal_frame::cancel_button(
                crate::t!("rewind-dialog-cancel"),
                RewindConfirmationAction::Cancel,
            )
        });
        let enter_keystroke = Keystroke::parse("enter").expect("Valid keystroke");
        let confirm_button = ctx.add_typed_action_view(|ctx| {
            modal_frame::confirm_button(
                crate::t!("rewind-dialog-confirm"),
                ConfirmKind::Default,
                RewindConfirmationAction::Confirm,
            )
            .with_keybinding(KeystrokeSource::Fixed(enter_keystroke), ctx)
        });
        Self {
            close_button,
            cancel_button,
            confirm_button,
            rewind_source: None,
        }
    }

    pub fn set_rewind_source(&mut self, source: RewindDialogSource) {
        self.rewind_source = Some(source);
    }
}

impl Entity for RewindConfirmationDialog {
    type Event = RewindConfirmationEvent;
}

impl View for RewindConfirmationDialog {
    fn ui_name() -> &'static str {
        "RewindConfirmationDialog"
    }

    fn on_focus(&mut self, _focus_ctx: &warpui::FocusContext, ctx: &mut ViewContext<Self>) {
        ctx.focus_self();
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        let theme = appearance.theme();
        let info_color = theme.sub_text_color(theme.background());
        let info_row = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Container::new(
                    ConstrainedBox::new(Icon::Info.to_warpui_icon(info_color).finish())
                        .with_height(appearance.ui_font_body())
                        .with_width(appearance.ui_font_body())
                        .finish(),
                )
                .with_margin_right(6.)
                .finish(),
            )
            .with_child(
                Text::new_inline(
                    crate::t!("rewind-dialog-info"),
                    appearance.ui_font_family(),
                    appearance.ui_font_footnote(),
                )
                .with_color(info_color.into_solid())
                .finish(),
            )
            .finish();
        let body = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_spacing(12.)
            .with_child(modal_frame::modal_body_text(
                crate::t!("rewind-dialog-body"),
                appearance,
            ))
            .with_child(info_row)
            .finish();
        modal_frame::confirmation_modal(
            crate::t!("rewind-dialog-title"),
            body,
            ChildView::new(&self.close_button).finish(),
            modal_frame::modal_footer(
                ChildView::new(&self.cancel_button).finish(),
                ChildView::new(&self.confirm_button).finish(),
            ),
            RewindConfirmationAction::Cancel,
            app,
        )
    }
}

pub enum RewindConfirmationEvent {
    Confirm { rewind_source: RewindDialogSource },
    Cancel,
}

#[derive(Clone, Debug)]
pub enum RewindConfirmationAction {
    Confirm,
    Cancel,
}

impl TypedActionView for RewindConfirmationDialog {
    type Action = RewindConfirmationAction;

    fn handle_action(&mut self, action: &RewindConfirmationAction, ctx: &mut ViewContext<Self>) {
        match action {
            RewindConfirmationAction::Confirm => {
                let Some(rewind_source) = self.rewind_source.clone() else {
                    log::error!("Rewind confirm button pressed with no rewind source");
                    return;
                };
                ctx.emit(RewindConfirmationEvent::Confirm { rewind_source });
            }
            RewindConfirmationAction::Cancel => {
                ctx.emit(RewindConfirmationEvent::Cancel);
            }
        }
    }
}
