#[cfg(feature = "integration_tests")]
use warpui::elements::SavePosition;

use settings::Setting;
use warp_core::ui::color::{contrast::MinimumAllowedContrast, ContrastingColor};
use warp_core::user_preferences::GetUserPreferences as _;
use warp_core::{report_if_error, ui::Icon};
use warpui::{
    elements::{
        Align, Container, CrossAxisAlignment, Flex, MainAxisSize, ParentElement, Shrinkable, Text,
    },
    fonts::{Properties, Weight},
    keymap::Keystroke,
    prelude::{ConstrainedBox, Cursor, Empty, Hoverable, MouseStateHandle},
    scene::{Border, CornerRadius, Radius},
    ui_components::{
        checkbox::Checkbox,
        components::{UiComponent, UiComponentStyles},
    },
    AppContext, Element, Entity, ModelHandle, SingletonEntity, TypedActionView, View, ViewContext,
};

use crate::{
    ai::blocklist::agent_view::{
        AgentViewController, AgentViewControllerEvent, ENTER_AGENT_VIEW_NEW_CONVERSATION_KEYSTROKE,
    },
    appearance::Appearance,
    settings::{AISettings, AISettingsChangedEvent, InputModeSettings},
    terminal::{
        self,
        event::BlockType,
        input::message_bar::{common::render_wrapping_message, Message, MessageItem},
        model_events::{ModelEvent, ModelEventDispatcher},
        settings::{TerminalSettings, TerminalSettingsChangedEvent},
        view::TerminalAction,
    },
    ui_components::blended_colors,
    util::bindings::keybinding_name_to_keystroke,
    workspace::tab_settings::TabSettings,
    workspace::tab_settings::TabSettingsChangedEvent,
    workspace::view::TOGGLE_RIGHT_PANEL_BINDING_NAME,
    WorkspaceAction,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalViewZeroStateAction {
    ToggleNLD,
    Dismiss,
}

#[derive(Default)]
struct StateHandles {
    dismiss_button: MouseStateHandle,
    start_new_conversation: MouseStateHandle,
    open_history_menu: MouseStateHandle,
    open_code_review: MouseStateHandle,
    nld_checkbox: MouseStateHandle,
}

pub struct TerminalViewZeroStateBlock {
    state_handles: StateHandles,
    should_hide: bool,
    should_render_nld_checkbox: bool,
}

impl TerminalViewZeroStateBlock {
    pub fn new(
        agent_view_controller: &ModelHandle<AgentViewController>,
        model_events_dispatcher: &ModelHandle<ModelEventDispatcher>,
        ctx: &mut ViewContext<Self>,
    ) -> Self {
        let controller_clone = agent_view_controller.clone();
        ctx.subscribe_to_model(
            model_events_dispatcher,
            move |me, model_events_dispatcher, event, ctx| {
                if let ModelEvent::BlockCompleted(block_completed) = event {
                    if matches!(block_completed.block_type, BlockType::User(..)) {
                        me.should_hide = true;
                        ctx.unsubscribe_to_model(&model_events_dispatcher);
                        ctx.unsubscribe_to_model(&controller_clone);
                        ctx.notify();
                    }
                }
            },
        );

        let model_events_clone = model_events_dispatcher.clone();
        ctx.subscribe_to_model(agent_view_controller, move |me, controller, event, ctx| {
            if let AgentViewControllerEvent::ExitedAgentView {
                original_exchange_count,
                final_exchange_count,
                ..
            } = event
            {
                if original_exchange_count != final_exchange_count {
                    me.should_hide = true;
                    ctx.unsubscribe_to_model(&model_events_clone);
                    ctx.unsubscribe_to_model(&controller);
                    ctx.notify()
                }
            }
        });

        ctx.subscribe_to_model(&AISettings::handle(ctx), |me, _, event, ctx| {
            if matches!(event, AISettingsChangedEvent::IsAnyAIEnabled { .. })
                && !TerminalSettings::as_ref(ctx).should_show_zero_state_block(ctx)
            {
                me.should_hide = true;
                ctx.notify();
            }
        });

        ctx.subscribe_to_model(&TerminalSettings::handle(ctx), |me, _, event, ctx| {
            if matches!(
                event,
                TerminalSettingsChangedEvent::ShowTerminalZeroStateBlock { .. }
            ) && !TerminalSettings::as_ref(ctx).should_show_zero_state_block(ctx)
            {
                me.should_hide = true;
                ctx.notify();
            }
        });

        ctx.subscribe_to_model(&TabSettings::handle(ctx), |_, _, event, ctx| {
            if matches!(event, TabSettingsChangedEvent::ShowCodeReviewButton { .. }) {
                ctx.notify();
            }
        });

        let ai_settings = AISettings::as_ref(ctx);
        Self {
            should_hide: false,
            should_render_nld_checkbox: ai_settings.is_any_ai_enabled(ctx),
            state_handles: Default::default(),
        }
    }
}

impl View for TerminalViewZeroStateBlock {
    fn ui_name() -> &'static str {
        "TerminalViewZeroStateBlock"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        if self.should_hide {
            return Empty::new().finish();
        }

        let appearance = Appearance::handle(app).as_ref(app);
        let theme = appearance.theme();

        let text_color = theme
            .sub_text_color(theme.background())
            .on_background(theme.background(), MinimumAllowedContrast::Text)
            .into_solid();
        let render_hint = |message: Message, app: &AppContext| {
            render_wrapping_message(message.with_text_color(text_color), app)
        };
        let title_font_size = appearance.monospace_font_size() + 6.;
        let title_text = crate::t!("terminal-zero-state-title");
        let title_label = Text::new(
            title_text.clone(),
            appearance.ui_font_family(),
            title_font_size,
        )
        .with_color(theme.main_text_color(theme.background()).into_solid())
        .with_style(Properties::default().weight(Weight::Bold))
        .soft_wrap(true);
        #[cfg(feature = "integration_tests")]
        let title_label = title_label.with_saved_char_position(
            title_text.chars().count().saturating_sub(1),
            "terminal-introduction-title-end".into(),
        );
        let title = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(
                Container::new(
                    ConstrainedBox::new(
                        Icon::Zaplex
                            .to_warpui_icon(theme.main_text_color(theme.background()))
                            .finish(),
                    )
                    .with_height(title_font_size)
                    .with_width(title_font_size)
                    .finish(),
                )
                .with_margin_right(8.)
                .finish(),
            )
            .with_child(Shrinkable::new(1., title_label.finish()).finish())
            .finish();

        let mut content = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_main_axis_size(MainAxisSize::Min)
            .with_child(
                Container::new(title)
                    .with_margin_bottom(styles::TITLE_MARGIN_BOTTOM)
                    .finish(),
            );

        let mut items = vec![
            render_hint(
                Message::new(vec![MessageItem::clickable(
                    vec![
                        MessageItem::keystroke(ENTER_AGENT_VIEW_NEW_CONVERSATION_KEYSTROKE.clone()),
                        MessageItem::text(crate::t!("terminal-zero-state-start-agent")),
                    ],
                    |ctx| {
                        ctx.dispatch_typed_action(TerminalAction::StartNewAgentConversation);
                    },
                    self.state_handles.start_new_conversation.clone(),
                )]),
                app,
            ),
            render_hint(
                Message::new(vec![MessageItem::clickable(
                    vec![
                        MessageItem::keystroke(Keystroke {
                            key: "up".to_owned(),
                            ..Default::default()
                        }),
                        MessageItem::text(crate::t!("terminal-zero-state-cycle-history")),
                    ],
                    |ctx| {
                        ctx.dispatch_typed_action(TerminalAction::OpenInlineHistoryMenu);
                    },
                    self.state_handles.open_history_menu.clone(),
                )]),
                app,
            ),
        ];

        if *TabSettings::as_ref(app).show_code_review_button {
            if let Some(keystroke) =
                keybinding_name_to_keystroke(TOGGLE_RIGHT_PANEL_BINDING_NAME, app)
            {
                items.push(render_hint(
                    Message::new(vec![MessageItem::clickable(
                        vec![
                            MessageItem::keystroke(keystroke),
                            MessageItem::text(crate::t!("terminal-zero-state-open-code-review")),
                        ],
                        |ctx| {
                            ctx.dispatch_typed_action(WorkspaceAction::ToggleRightPanel);
                        },
                        self.state_handles.open_code_review.clone(),
                    )]),
                    app,
                ));
            }
        }

        if InputModeSettings::handle(app)
            .as_ref(app)
            .input_mode
            .is_pinned_to_top()
        {
            items.reverse();
        }

        let item_count = items.len();
        for (i, item) in items.into_iter().enumerate() {
            content.add_child(if i < item_count - 1 || self.should_render_nld_checkbox {
                Container::new(item).with_margin_bottom(8.).finish()
            } else {
                item
            });
        }

        if self.should_render_nld_checkbox {
            let checkbox = render_nld_checkbox(self.state_handles.nld_checkbox.clone(), app);
            content.add_child(
                Flex::row()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_child(Container::new(checkbox).with_margin_right(8.).finish())
                    .with_child(
                        Shrinkable::new(
                            1.,
                            render_hint(
                                Message::from_text(crate::t!(
                                    "terminal-zero-state-autodetect-prompts"
                                )),
                                app,
                            ),
                        )
                        .finish(),
                    )
                    .finish(),
            );
        }

        let dismiss_button = Hoverable::new(self.state_handles.dismiss_button.clone(), |state| {
            let color = if state.is_hovered() {
                theme.main_text_color(theme.background())
            } else {
                theme.sub_text_color(theme.background())
            };
            Text::new(
                crate::t!("terminal-zero-state-dismiss"),
                appearance.ui_font_family(),
                appearance.ui_font_body(),
            )
            .with_color(
                color
                    .on_background(theme.background(), MinimumAllowedContrast::Text)
                    .into_solid(),
            )
            .finish()
        })
        .on_click(|ctx, _, _| {
            ctx.dispatch_typed_action(TerminalViewZeroStateAction::Dismiss);
        })
        .with_cursor(Cursor::PointingHand)
        .finish();

        #[cfg(feature = "integration_tests")]
        let dismiss_button = SavePosition::new(dismiss_button, "terminal-introduction-dismiss")
            .for_single_frame()
            .finish();
        content.add_child(
            Container::new(Align::new(dismiss_button).right().finish())
                .with_margin_top(8.)
                .finish(),
        );

        let content = content.finish();
        #[cfg(feature = "integration_tests")]
        let content = SavePosition::new(content, "terminal-introduction-content")
            .for_single_frame()
            .finish();
        Container::new(content)
            .with_horizontal_padding(*terminal::view::PADDING_LEFT)
            .with_vertical_padding(styles::CONTAINER_VERTICAL_PADDING)
            .with_border(
                Border::new(1.)
                    .with_sides(true, false, true, false)
                    .with_border_fill(theme.outline()),
            )
            .finish()
    }
}

impl TypedActionView for TerminalViewZeroStateBlock {
    type Action = TerminalViewZeroStateAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            TerminalViewZeroStateAction::Dismiss => {
                self.should_hide = true;
                TerminalSettings::handle(ctx).update(ctx, |settings, ctx| {
                    report_if_error!(settings
                        .show_terminal_zero_state_block
                        .set_value(false, ctx));
                });
                ctx.notify();
            }
            TerminalViewZeroStateAction::ToggleNLD => {
                let ai_settings = AISettings::handle(ctx);
                let new_value = !*ai_settings.as_ref(ctx).nld_in_terminal_enabled_internal;
                ai_settings.update(ctx, |settings, ctx| {
                    report_if_error!(settings
                        .nld_in_terminal_enabled_internal
                        .set_value(new_value, ctx));
                });
                ctx.notify();
            }
        }
    }
}

impl Entity for TerminalViewZeroStateBlock {
    type Event = ();
}

fn render_nld_checkbox(mouse_state: MouseStateHandle, app: &AppContext) -> Box<dyn Element> {
    let appearance = Appearance::handle(app).as_ref(app);
    let theme = appearance.theme();

    let ai_settings = AISettings::as_ref(app);
    let is_nld_enabled = ai_settings.is_nld_in_terminal_enabled(app);
    let styles = UiComponentStyles {
        font_color: Some(
            appearance
                .theme()
                .main_text_color(theme.background())
                .into_solid(),
        ),
        background: Some(blended_colors::neutral_3(theme).into()),
        font_size: Some(appearance.monospace_font_size()),
        height: Some(appearance.monospace_font_size() + 2.),
        width: Some(appearance.monospace_font_size() + 2.),
        padding: Some(Default::default()),
        margin: Some(Default::default()),
        border_radius: Some(CornerRadius::with_all(Radius::Pixels(2.))),
        ..Default::default()
    };
    let hovered_styles = styles.merge(UiComponentStyles {
        background: Some(blended_colors::neutral_4(theme).into()),
        ..Default::default()
    });

    Checkbox::new(mouse_state, styles, Some(hovered_styles), None, None)
        .check(is_nld_enabled)
        .build()
        .on_click(move |ctx, _, _| {
            ctx.dispatch_typed_action(TerminalViewZeroStateAction::ToggleNLD);
        })
        .with_cursor(Cursor::PointingHand)
        .finish()
}

mod styles {
    pub const CONTAINER_VERTICAL_PADDING: f32 = 16.;

    pub const TITLE_MARGIN_BOTTOM: f32 = 8.;
}

/// Private preference counting the sessions that already showed the block.
const ZERO_STATE_SHOWN_COUNT_KEY: &str = "TerminalZeroStateShownCount";
/// The tips introduce the input in a user's first sessions only; afterwards
/// the block retires on its own. The settings toggle still hides it for good.
const ZERO_STATE_MAX_SESSIONS: u32 = 3;

fn zero_state_shown_count(app: &AppContext) -> u32 {
    app.private_user_preferences()
        .read_value(ZERO_STATE_SHOWN_COUNT_KEY)
        .unwrap_or_default()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

/// Whether a new session should still introduce itself with the block.
pub(super) fn zero_state_sessions_remaining(app: &AppContext) -> bool {
    zero_state_shown_count(app) < ZERO_STATE_MAX_SESSIONS
}

/// Counts one more session that showed the block.
pub(super) fn record_zero_state_shown(app: &AppContext) {
    let next = zero_state_shown_count(app).saturating_add(1);
    let _ = app
        .private_user_preferences()
        .write_value(ZERO_STATE_SHOWN_COUNT_KEY, next.to_string());
}

#[cfg(test)]
#[path = "zero_state_block_tests.rs"]
mod tests;
