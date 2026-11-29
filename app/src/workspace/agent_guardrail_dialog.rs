//! Guardrails confirmation dialog (cockpit step 7): the single confirm surface
//! shared by the two destructive guardrail verbs — per-agent "⨯ kill"
//! (SIGKILL) and the fleet-wide "Stop all" (SIGINT to every live agent).
//! Modeled on [`super::close_session_confirmation_dialog::CloseSessionConfirmationDialog`]
//! (same shell, dialog component, blur backdrop); [`AgentGuardrailKind`] carries
//! whatever the confirm handler needs to dispatch the actual signal. The
//! dialog and toast copy is localized here (the `zaplex_cockpit` crate stays
//! language-neutral) by pure functions that are unit-testable outside GPUI.

use pathfinder_geometry::vector::vec2f;
use warp_core::ui::theme::Fill;
use warpui::{
    elements::{
        Align, ChildAnchor, Container, MouseStateHandle, OffsetPositioning, ParentAnchor,
        ParentOffsetBounds, Stack,
    },
    fonts::Weight,
    platform::Cursor,
    ui_components::{
        button::ButtonVariant,
        components::{Coords, UiComponent, UiComponentStyles},
    },
    AppContext, Element, Entity, SingletonEntity, TypedActionView, View, ViewContext,
};

use crate::{
    appearance::Appearance,
    ui_components::dialog::{dialog_styles, Dialog},
};

/// What the user is confirming — everything the confirm handler needs to
/// dispatch the actual signal back to the workspace. Cheap to clone (small,
/// string-based identity), so the dialog can hand a copy back on confirm
/// without borrowing itself.
#[derive(Clone, Debug)]
pub enum AgentGuardrailKind {
    /// Per-row "⨯ kill" verb (guardrails step 7): SIGKILL a single agent.
    KillAgent {
        host: String,
        /// Stable per-daemon `host_id` (from the inventory node's
        /// [`zaplex_cockpit::HostNode::host_id`]); `None` local, `Some(id)`
        /// remote. Carried through the confirm so the SIGKILL resolves the
        /// target daemon by id, never by the collidable label.
        host_id: Option<String>,
        session_id: String,
        pid: u32,
        /// Identity captured from the row when the dialog opened. Confirmation
        /// must verify this exact process, not a later same-pid inventory row.
        process_fingerprint: Option<String>,
        /// Whether `host` is *this* machine (from the inventory's explicit
        /// `is_local` marker). Carried through the confirm so the SIGKILL
        /// routes by locality, never by a label comparison.
        is_local: bool,
        /// Row label (name — dir), for the dialog's message.
        agent_label: String,
        project_name: String,
    },
    /// Fleet-wide "Stop all" control: SIGINT every live agent across the
    /// inventory. `count` is only used for the confirm message; the workspace
    /// re-resolves the live target list at confirm time (never stale).
    StopAll { count: usize },
}

pub struct AgentGuardrailDialog {
    cancel_mouse_state: MouseStateHandle,
    confirm_mouse_state: MouseStateHandle,
    /// `None` if the dialog was never opened.
    kind: Option<AgentGuardrailKind>,
}

impl Default for AgentGuardrailDialog {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentGuardrailDialog {
    pub fn new() -> Self {
        Self {
            cancel_mouse_state: Default::default(),
            confirm_mouse_state: Default::default(),
            kind: None,
        }
    }

    pub fn set_kind(&mut self, kind: AgentGuardrailKind) {
        self.kind = Some(kind);
    }
}

impl Entity for AgentGuardrailDialog {
    type Event = AgentGuardrailDialogEvent;
}

impl View for AgentGuardrailDialog {
    fn ui_name() -> &'static str {
        "AgentGuardrailDialog"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);

        let (title, body) = match &self.kind {
            Some(AgentGuardrailKind::KillAgent {
                agent_label,
                project_name,
                ..
            }) => kill_confirm_message(agent_label, project_name),
            Some(AgentGuardrailKind::StopAll { count }) => stop_all_confirm_message(*count),
            // Never rendered while visible (workspace always sets `kind` before
            // opening), but stays inert rather than panicking if it ever is.
            None => (String::new(), String::new()),
        };
        let confirm_label = match &self.kind {
            Some(AgentGuardrailKind::KillAgent { .. }) => crate::t!("guardrail-kill-confirm"),
            _ => crate::t!("guardrail-stop-all-confirm"),
        };

        let button_style = UiComponentStyles {
            font_size: Some(14.),
            font_weight: Some(Weight::Bold),
            width: Some(160.),
            height: Some(40.),
            ..Default::default()
        };

        let confirm_button = appearance
            .ui_builder()
            .button(ButtonVariant::Error, self.confirm_mouse_state.clone())
            .with_centered_text_label(confirm_label)
            .with_style(button_style)
            .build()
            .with_cursor(Cursor::PointingHand)
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(AgentGuardrailDialogAction::Confirm)
            })
            .finish();

        let cancel_button = appearance
            .ui_builder()
            .button(ButtonVariant::Basic, self.cancel_mouse_state.clone())
            .with_centered_text_label(crate::t!("common-cancel"))
            .with_style(button_style)
            .build()
            .with_cursor(Cursor::PointingHand)
            .on_click(move |ctx, _, _| {
                ctx.dispatch_typed_action(AgentGuardrailDialogAction::Cancel)
            })
            .finish();

        let dialog = Container::new(
            Dialog::new(
                title,
                Some(body),
                UiComponentStyles {
                    width: Some(460.),
                    padding: Some(Coords::uniform(24.)),
                    ..dialog_styles(appearance)
                },
            )
            .with_bottom_row_child(cancel_button)
            .with_bottom_row_child(confirm_button)
            .build()
            .finish(),
        )
        .with_margin_top(35.)
        .finish();

        // Stack needed so that dialog can get bounds information, specifically
        // to ensure no overlap with the window's traffic lights.
        let mut stack = Stack::new();
        stack.add_positioned_child(
            dialog,
            OffsetPositioning::offset_from_parent(
                vec2f(0., 0.),
                ParentOffsetBounds::WindowByPosition,
                ParentAnchor::Center,
                ChildAnchor::Center,
            ),
        );

        // This blurs the background and makes it uninteractable.
        Container::new(Align::new(stack.finish()).finish())
            .with_background_color(Fill::blur().into())
            .with_corner_radius(app.windows().window_corner_radius())
            .finish()
    }
}

pub enum AgentGuardrailDialogEvent {
    Confirm { kind: AgentGuardrailKind },
    Cancel,
}

#[derive(Debug)]
pub enum AgentGuardrailDialogAction {
    Confirm,
    Cancel,
}

impl TypedActionView for AgentGuardrailDialog {
    type Action = AgentGuardrailDialogAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            AgentGuardrailDialogAction::Confirm => {
                let Some(kind) = self.kind.clone() else {
                    log::error!("Guardrail dialog confirm pressed with no kind set");
                    return;
                };
                ctx.emit(AgentGuardrailDialogEvent::Confirm { kind });
            }
            AgentGuardrailDialogAction::Cancel => {
                ctx.emit(AgentGuardrailDialogEvent::Cancel);
            }
        }
    }
}

/// Title and body of the kill confirmation; the project clause is left out
/// when the project is unknown.
pub(crate) fn kill_confirm_message(agent_label: &str, project_name: &str) -> (String, String) {
    let title = crate::t!("guardrail-kill-title", agent = agent_label.to_string());
    let project = project_name.trim();
    let body = if project.is_empty() {
        crate::t!("guardrail-kill-body")
    } else {
        crate::t!(
            "guardrail-kill-body-in-project",
            project = project.to_string()
        )
    };
    (title, body)
}

/// Title and body of the fleet-wide stop-all confirmation for `count` live agents.
pub(crate) fn stop_all_confirm_message(count: usize) -> (String, String) {
    (
        crate::t!("guardrail-stop-all-title", count = (count as i64)),
        crate::t!("guardrail-stop-all-body"),
    )
}

/// Toast for a session whose process cannot be signaled honestly (unknown,
/// unverified or already gone).
pub(crate) fn unsignalable_toast(agent_label: &str) -> String {
    crate::t!(
        "guardrail-toast-unsignalable",
        agent = agent_label.to_string()
    )
}

/// Toast confirming a sent signal.
pub(crate) fn sent_toast(agent_label: &str, signal: zaplex_cockpit::GuardrailSignal) -> String {
    let agent = agent_label.to_string();
    match signal {
        zaplex_cockpit::GuardrailSignal::Interrupt => {
            crate::t!("guardrail-toast-interrupt-sent", agent = agent)
        }
        zaplex_cockpit::GuardrailSignal::Kill => crate::t!("guardrail-toast-killed", agent = agent),
    }
}

/// Toast for a signal that failed — always shown, never swallowed.
pub(crate) fn failed_toast(
    agent_label: &str,
    signal: zaplex_cockpit::GuardrailSignal,
    error: &str,
) -> String {
    let agent = agent_label.to_string();
    let error = error.to_string();
    match signal {
        zaplex_cockpit::GuardrailSignal::Interrupt => {
            crate::t!(
                "guardrail-toast-interrupt-failed",
                agent = agent,
                error = error
            )
        }
        zaplex_cockpit::GuardrailSignal::Kill => {
            crate::t!("guardrail-toast-kill-failed", agent = agent, error = error)
        }
    }
}

/// Toast when the agent's host has no live connection to route the signal through.
pub(crate) fn no_remote_connection_toast(agent_label: &str, host: &str) -> String {
    crate::t!(
        "guardrail-toast-no-remote-connection",
        agent = agent_label.to_string(),
        host = host.to_string()
    )
}

/// Toast when the host's daemon is too old for remote guardrails.
pub(crate) fn remote_unsupported_toast(agent_label: &str, host: &str) -> String {
    crate::t!(
        "guardrail-toast-remote-unsupported",
        agent = agent_label.to_string(),
        host = host.to_string()
    )
}

/// Stop-all outcome: always reports how many agents could not be reached.
pub(crate) fn stop_all_summary_toast(sent: usize, failed: usize) -> String {
    if failed == 0 {
        crate::t!("guardrail-toast-stop-all-done", count = (sent as i64))
    } else {
        crate::t!(
            "guardrail-toast-stop-all-partial",
            count = (sent as i64),
            failed = (failed as i64)
        )
    }
}

#[cfg(test)]
#[path = "agent_guardrail_dialog_tests.rs"]
mod tests;
