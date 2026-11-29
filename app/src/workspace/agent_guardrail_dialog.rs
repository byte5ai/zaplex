//! Guardrails confirmation dialog (cockpit step 7): the single confirm surface
//! shared by the two destructive guardrail verbs — per-agent "⨯ kill"
//! (SIGKILL) and the fleet-wide "Stop all" (SIGINT to every live agent).
//! Built on the shared confirmation frame ([`modal_frame::confirmation_modal`]);
//! [`AgentGuardrailKind`] carries
//! whatever the confirm handler needs to dispatch the actual signal. The
//! dialog and toast copy is localized here (the `zaplex_cockpit` crate stays
//! language-neutral) by pure functions that are unit-testable outside GPUI.

use warpui::{
    elements::ChildView, AppContext, Element, Entity, SingletonEntity, TypedActionView, View,
    ViewContext, ViewHandle,
};

use crate::{
    appearance::Appearance,
    ui_components::modal_frame::{self, ConfirmKind},
    view_components::action_button::ActionButton,
};

pub fn init(app: &mut AppContext) {
    use warpui::keymap::macros::*;

    app.register_fixed_bindings(modal_frame::confirmation_bindings(
        AgentGuardrailDialogAction::Cancel,
        AgentGuardrailDialogAction::Confirm,
        id!(AgentGuardrailDialog::ui_name()),
    ));
}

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
    close_button: ViewHandle<ActionButton>,
    cancel_button: ViewHandle<ActionButton>,
    confirm_button: ViewHandle<ActionButton>,
    /// `None` if the dialog was never opened.
    kind: Option<AgentGuardrailKind>,
}

impl AgentGuardrailDialog {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let close_button = ctx.add_typed_action_view(|_| {
            modal_frame::close_button(AgentGuardrailDialogAction::Cancel)
        });
        let cancel_button = ctx.add_typed_action_view(|_| {
            modal_frame::cancel_button(
                crate::t!("common-cancel"),
                AgentGuardrailDialogAction::Cancel,
            )
        });
        let confirm_button = ctx.add_typed_action_view(|_| {
            modal_frame::confirm_button(
                crate::t!("guardrail-stop-all-confirm"),
                ConfirmKind::Destructive,
                AgentGuardrailDialogAction::Confirm,
            )
        });
        Self {
            close_button,
            cancel_button,
            confirm_button,
            kind: None,
        }
    }

    pub fn set_kind(&mut self, kind: AgentGuardrailKind, ctx: &mut ViewContext<Self>) {
        let confirm_label = match &kind {
            AgentGuardrailKind::KillAgent { .. } => crate::t!("guardrail-kill-confirm"),
            AgentGuardrailKind::StopAll { .. } => crate::t!("guardrail-stop-all-confirm"),
        };
        self.confirm_button
            .update(ctx, |button, ctx| button.set_label(confirm_label, ctx));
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

    fn on_focus(&mut self, _focus_ctx: &warpui::FocusContext, ctx: &mut ViewContext<Self>) {
        ctx.focus_self();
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
        modal_frame::confirmation_modal(
            title,
            modal_frame::modal_body_text(body, appearance),
            ChildView::new(&self.close_button).finish(),
            modal_frame::modal_footer(
                ChildView::new(&self.cancel_button).finish(),
                ChildView::new(&self.confirm_button).finish(),
            ),
            AgentGuardrailDialogAction::Cancel,
            app,
        )
    }
}

pub enum AgentGuardrailDialogEvent {
    Confirm { kind: AgentGuardrailKind },
    Cancel,
}

#[derive(Clone, Debug)]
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
