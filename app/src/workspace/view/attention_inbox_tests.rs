use super::*;
use zaplex_cockpit::{
    AgentInventoryStatus, Attention, HostAvailability, HostNode, ProjectNode, Provider,
    SessionSnapshot, SessionState,
};

fn agent(session_id: &str, attention: Option<Attention>) -> SessionSnapshot {
    SessionSnapshot {
        session_id: session_id.into(),
        cwd: "/work/proj".into(),
        name: String::new(),
        state: SessionState::Idle,
        provider: Provider::Claude,
        model: "claude-opus-5-5".into(),
        effort: None,
        ctx_tokens: 0,
        project_root: "/work/proj".into(),
        repo_root: "/work/proj".into(),
        project_name: "proj".into(),
        branch: None,
        worktree: None,
        config_dir: None,
        account_email: None,
        account_id: None,
        process_fingerprint: None,
        pty_session_id: None,
        pty_session_generation: None,
        pty_foreground: false,
        task_state: None,
        last_activity: chrono::Utc::now(),
        pid: 0,
        awaiting_input: false,
        turn_id: None,
        attention,
    }
}

fn host(id: &str, availability: HostAvailability, sessions: Vec<SessionSnapshot>) -> HostNode {
    HostNode {
        host: id.to_string(),
        is_local: false,
        host_id: Some(id.to_string()),
        availability,
        inventory_status: AgentInventoryStatus::Ready,
        registry_node_id: None,
        projects: vec![ProjectNode {
            root: "/work/proj".into(),
            name: "proj".into(),
            needs_me: 0,
            sessions,
        }],
        needs_me: 0,
    }
}

fn fixture() -> FleetTree {
    FleetTree {
        hosts: vec![
            host(
                "host-a",
                HostAvailability::Available,
                vec![
                    agent("decision", Some(Attention::Decision)),
                    agent("quiet", None),
                    agent("unseen", Some(Attention::UnseenTurn)),
                ],
            ),
            host(
                "host-b",
                HostAvailability::Unverified,
                vec![agent("unroutable", Some(Attention::Decision))],
            ),
        ],
        ..Default::default()
    }
}

fn session_ids(entries: &[WaitingEntry]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| match &entry.attach {
            WorkspaceAction::AttachFleetSession { session_id, .. } => session_id.clone(),
            other => panic!("unexpected action {other:?}"),
        })
        .collect()
}

#[test]
fn keyboard_rows_are_the_listed_waiting_agents_in_order() {
    let entries = waiting_entries(&fixture());
    assert_eq!(session_ids(&entries), vec!["decision", "unseen"]);
}

#[test]
fn selection_falls_back_to_the_first_row_when_its_agent_is_gone() {
    let entries = waiting_entries(&fixture());
    assert_eq!(selected_index(&entries, None), Some(0));
    assert_eq!(
        selected_index(&entries, Some(entries[1].key.as_str())),
        Some(1)
    );
    assert_eq!(
        selected_index(&entries, Some("answered-meanwhile")),
        Some(0)
    );
    assert_eq!(selected_index(&[], None), None);
}
