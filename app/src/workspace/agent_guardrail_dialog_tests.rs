use super::*;
use zaplex_cockpit::GuardrailSignal;

#[test]
fn kill_confirm_message_names_agent_and_project() {
    crate::i18n::init(Some("en"));
    let (title, body) = kill_confirm_message("build-agent — zaplex", "zaplex");
    assert!(title.contains("build-agent — zaplex"));
    assert!(body.contains("zaplex"));
}

#[test]
fn kill_confirm_message_leaves_out_an_unknown_project() {
    crate::i18n::init(Some("en"));
    let (_, with_project) = kill_confirm_message("agent", "zaplex");
    let (_, without_project) = kill_confirm_message("agent", "  ");
    assert_ne!(with_project, without_project);
    assert!(!without_project.contains('\u{2068}'));
}

#[test]
fn stop_all_confirm_message_names_the_count() {
    crate::i18n::init(Some("en"));
    assert!(stop_all_confirm_message(5).0.contains('5'));
}

#[test]
fn stop_all_summary_reports_failures_honestly() {
    crate::i18n::init(Some("en"));
    let done = stop_all_summary_toast(3, 0);
    let partial = stop_all_summary_toast(2, 1);
    assert!(done.contains('3'));
    assert!(partial.contains('2') && partial.contains('1'));
    assert_ne!(stop_all_summary_toast(2, 0), partial);
}

#[test]
fn toasts_always_name_the_agent_and_the_cause() {
    crate::i18n::init(Some("en"));
    assert!(unsignalable_toast("agent-a").contains("agent-a"));
    assert!(sent_toast("agent-a", GuardrailSignal::Interrupt).contains("agent-a"));
    assert_ne!(
        sent_toast("agent-a", GuardrailSignal::Interrupt),
        sent_toast("agent-a", GuardrailSignal::Kill)
    );
    assert!(failed_toast("agent-a", GuardrailSignal::Kill, "boom").contains("boom"));
    assert!(no_remote_connection_toast("agent-a", "devhost").contains("devhost"));
    assert!(remote_unsupported_toast("agent-a", "devhost").contains("devhost"));
}
