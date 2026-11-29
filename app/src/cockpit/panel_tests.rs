use super::*;
use zaplex_cockpit::TaskItem;

#[test]
fn current_task_prefers_in_progress_step() {
    let state = TaskState {
        tasks: vec![
            TaskItem {
                id: "one".into(),
                title: "Finished".into(),
                status: TaskStatus::Completed,
            },
            TaskItem {
                id: "two".into(),
                title: "Current".into(),
                status: TaskStatus::InProgress,
            },
            TaskItem {
                id: "three".into(),
                title: "Later".into(),
                status: TaskStatus::Pending,
            },
        ],
    };

    assert_eq!(current_task_title(&state), Some("Current"));
}

#[test]
fn current_task_falls_back_to_first_pending_step() {
    let state = TaskState {
        tasks: vec![
            TaskItem {
                id: "one".into(),
                title: "Next".into(),
                status: TaskStatus::Pending,
            },
            TaskItem {
                id: "two".into(),
                title: "After".into(),
                status: TaskStatus::Pending,
            },
        ],
    };
    assert_eq!(current_task_title(&state), Some("Next"));
}

#[test]
fn task_activity_uses_the_current_step_without_losing_recency() {
    let state = TaskState {
        tasks: vec![TaskItem {
            id: "one".into(),
            title: "Verify release gates".into(),
            status: TaskStatus::InProgress,
        }],
    };

    assert_eq!(
        task_activity_label(Some(&state), "2m ago"),
        "Verify release gates · 2m ago"
    );
    assert_eq!(task_activity_label(None, "2m ago"), "2m ago");
}

#[test]
fn agent_leaf_separates_provider_from_the_exact_optional_model() {
    assert_eq!(
        agent_leaf_presentation(Provider::Claude, "claude-opus-4-8-20260901"),
        AgentLeafPresentation {
            provider: "Claude",
            model: Some("claude-opus-4-8-20260901"),
        }
    );
    assert_eq!(
        agent_leaf_presentation(Provider::Codex, "  "),
        AgentLeafPresentation {
            provider: "Codex",
            model: None,
        }
    );
}

#[test]
fn session_identity_avoids_only_exact_project_directory_duplication() {
    assert_eq!(project_directory_label("zaplex", "/work/zaplex"), "zaplex");
    assert_eq!(
        project_directory_label("zaplex", "/work/Zaplex"),
        "zaplex — Zaplex"
    );
}

#[test]
fn tree_status_is_glyph_only() {
    let cases = [
        (
            SessionState::Waiting,
            crate::t!("cockpit-task-peek-state-waiting"),
        ),
        (
            SessionState::Active,
            crate::t!("cockpit-task-peek-state-working"),
        ),
        (
            SessionState::Monitor,
            crate::t!("cockpit-task-peek-state-working"),
        ),
        (
            SessionState::Idle,
            crate::t!("cockpit-task-peek-state-idle"),
        ),
    ];

    for (state, expected_semantic_label) in cases {
        let presentation = session_glyph_presentation(state);
        assert_eq!(presentation.visible_label, session_glyph(state));
        assert!(
            !presentation.visible_label.chars().any(char::is_alphabetic),
            "the visible tree state must remain glyph-only"
        );
        assert_eq!(presentation.semantic_label, expected_semantic_label);
        assert!(
            !presentation.semantic_label.trim().is_empty(),
            "every state glyph needs a localized semantic description"
        );
    }
}

#[test]
fn waiting_pulse_is_fixed_and_capped_at_twice_the_core() {
    let start = waiting_pulse_frame(Duration::ZERO, true);
    let near_end = waiting_pulse_frame(Duration::from_millis(1599), true);

    assert!(start.repaint);
    assert!(near_end.repaint);
    assert!((88..=100).contains(&start.core_opacity));
    assert!((88..=100).contains(&near_end.core_opacity));
    assert!(near_end.ring_diameter <= WAITING_GLYPH_CORE_DIAMETER * 2.0);
    assert!(near_end.ring_diameter > WAITING_GLYPH_CORE_DIAMETER * 1.99);
    assert_eq!(WAITING_GLYPH_FOOTPRINT, GLYPH_COL_WIDTH);
}

#[test]
fn reduced_motion_uses_static_waiting_emphasis() {
    let frame = waiting_pulse_frame(Duration::from_secs(30), false);

    assert!(!frame.repaint);
    assert_eq!(frame.core_opacity, 100);
    assert_eq!(frame.ring_diameter, WAITING_GLYPH_CORE_DIAMETER * 1.45);
    assert!(frame.ring_opacity > 0);
}

#[test]
fn waiting_glyph_motion_respects_reduced_motion() {
    let animated = waiting_pulse_frame(Duration::from_millis(1599), true);
    assert!(animated.repaint);
    assert!(animated.ring_diameter <= WAITING_GLYPH_CORE_DIAMETER * 2.0);

    let reduced = waiting_pulse_frame(Duration::from_millis(1599), false);
    assert!(!reduced.repaint);
    assert_eq!(reduced.core_opacity, 100);
    assert_eq!(reduced.ring_diameter, WAITING_GLYPH_CORE_DIAMETER * 1.45);
}

#[test]
fn account_scan_error_is_not_rendered_as_zero_accounts() {
    assert_eq!(
        account_count_presentation(&zaplex_cockpit::ScanHealth::Pending, 0),
        None
    );
    assert_eq!(
        account_count_presentation(
            &zaplex_cockpit::ScanHealth::Degraded("account source unreadable".into()),
            0,
        ),
        None
    );
    assert_eq!(
        account_count_presentation(&zaplex_cockpit::ScanHealth::Loaded, 0),
        Some(0)
    );
    assert_eq!(
        account_count_presentation(
            &zaplex_cockpit::ScanHealth::Degraded("one source failed".into()),
            1,
        ),
        Some(1)
    );
}

#[test]
fn timed_out_remote_inventory_is_not_presented_as_temporary() {
    crate::i18n::init(Some("en"));
    assert_ne!(
        empty_inventory_message(AgentInventoryStatus::TimedOut, false),
        empty_inventory_message(AgentInventoryStatus::Unavailable, false)
    );
}

fn tree_agent(
    session_id: &str,
    cwd: &str,
    branch: Option<&str>,
    state: SessionState,
) -> SessionSnapshot {
    SessionSnapshot {
        session_id: session_id.into(),
        cwd: cwd.into(),
        name: String::new(),
        state,
        provider: Provider::Claude,
        model: "claude-opus-5-5".into(),
        effort: None,
        ctx_tokens: 0,
        project_root: "/work/proj".into(),
        repo_root: "/work/proj".into(),
        project_name: "proj".into(),
        branch: branch.map(str::to_string),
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
        attention: None,
    }
}

fn in_one_pty(mut agent: SessionSnapshot) -> SessionSnapshot {
    agent.pty_session_id = Some("pty-1".into());
    agent.pty_session_generation = Some(1);
    agent
}

/// `(depth, kind, label, focused)` of one projected row.
fn row_summary(row: &TreeRow<'_>) -> (usize, &'static str, String, bool) {
    match &row.kind {
        TreeRowKind::Project { label, focused, .. } => {
            (row.depth, "project", label.full.clone(), *focused)
        }
        TreeRowKind::SessionLeaf {
            label,
            agent,
            focused,
        } => (
            row.depth,
            "leaf",
            label
                .as_ref()
                .map_or_else(|| format!("agent:{}", agent.session_id), |l| l.full.clone()),
            *focused,
        ),
        TreeRowKind::SessionContainer { label, focused, .. } => (
            row.depth,
            "session",
            label.as_ref().map_or_else(String::new, |l| l.full.clone()),
            *focused,
        ),
        TreeRowKind::Agent { agent, focused } => {
            (row.depth, "agent", agent.session_id.clone(), *focused)
        }
    }
}

fn local_project_rows(
    project_name: &str,
    agents: &[SessionSnapshot],
    session_expanded: bool,
    focused_id: Option<&str>,
) -> Vec<(usize, &'static str, String, bool)> {
    let rows = project_tree_rows(
        project_name,
        group_project_sessions(false, Some("host-a"), agents),
        "host-a\u{1f}/work/proj".to_string(),
        true,
        |_| session_expanded,
        |agent: &SessionSnapshot| Some(agent.session_id.as_str()) == focused_id,
    );
    rows.iter().map(row_summary).collect()
}

#[test]
fn single_untitled_session_merges_into_project_row() {
    let agents = [tree_agent("a", "/work/proj", None, SessionState::Active)];
    assert_eq!(
        local_project_rows("proj", &agents, true, None),
        vec![(1, "leaf", "proj".to_string(), false)],
        "one untitled session with one agent is a single project row"
    );
}

#[test]
fn tree_never_repeats_parent_label_in_child_row() {
    let agents = [
        tree_agent("a", "/work/proj", None, SessionState::Active),
        tree_agent("b", "/work/proj", None, SessionState::Idle),
    ];
    let rows = local_project_rows("proj", &agents, true, None);
    assert_eq!(rows[0], (1, "project", "proj".to_string(), false));
    for (_, kind, label, _) in &rows[1..] {
        assert_eq!(*kind, "leaf");
        assert_ne!(label, "proj", "a child row never repeats its project label");
    }
    assert_eq!(rows.len(), 3);
}

#[test]
fn multiple_agents_in_one_pty_render_child_rows() {
    let agents = [
        in_one_pty(tree_agent(
            "a",
            "/work/proj",
            Some("main"),
            SessionState::Active,
        )),
        in_one_pty(tree_agent(
            "b",
            "/work/proj",
            Some("main"),
            SessionState::Idle,
        )),
        tree_agent("c", "/work/proj", Some("feat/x"), SessionState::Idle),
    ];
    let rows = local_project_rows("proj", &agents, true, None);
    assert_eq!(rows[0], (1, "project", "proj".to_string(), false));
    let container = rows
        .iter()
        .position(|row| row.1 == "session")
        .expect("the multi-agent PTY keeps its own row");
    assert_eq!(rows[container], (2, "session", "main".to_string(), false));
    assert_eq!(
        rows.iter()
            .filter(|row| row.0 == 3 && row.1 == "agent")
            .count(),
        2
    );

    let collapsed = local_project_rows("proj", &agents, false, None);
    assert!(
        collapsed.iter().all(|row| row.1 != "agent"),
        "a collapsed multi-agent session hides its agent rows"
    );

    // A collapsed session hiding the focused agent carries the highlight
    // itself; expanded, only the agent row does.
    let collapsed_focused = local_project_rows("proj", &agents, false, Some("b"));
    assert!(collapsed_focused
        .iter()
        .any(|row| row.1 == "session" && row.3));
    let expanded_focused = local_project_rows("proj", &agents, true, Some("b"));
    let marked: Vec<_> = expanded_focused.iter().filter(|row| row.3).collect();
    assert_eq!(marked.len(), 1);
    assert_eq!(marked[0].1, "agent");
}

#[test]
fn single_multi_agent_session_merges_into_project_row() {
    let agents = [
        in_one_pty(tree_agent(
            "a",
            "/work/proj",
            Some("main"),
            SessionState::Active,
        )),
        in_one_pty(tree_agent(
            "b",
            "/work/proj",
            Some("main"),
            SessionState::Idle,
        )),
    ];
    let rows = local_project_rows("proj", &agents, true, None);
    assert_eq!(rows[0], (1, "project", "proj / main".to_string(), false));
    assert_eq!(rows.len(), 3);
    assert!(rows[1..].iter().all(|row| row.0 == 2 && row.1 == "agent"));
}

#[test]
fn single_titled_session_merges_with_dimmed_title() {
    let agents = [tree_agent(
        "a",
        "/work/proj",
        Some("main"),
        SessionState::Active,
    )];
    assert_eq!(
        local_project_rows("proj", &agents, true, None),
        vec![(1, "leaf", "proj / main".to_string(), false)]
    );
    let label = merged_label("proj", Some("main"));
    assert_eq!(label.parts.len(), 2);
    assert_eq!(
        (
            label.parts[0].text.as_str(),
            label.parts[0].tone,
            label.parts[0].fit
        ),
        ("proj", PartTone::Title, PartFit::Holds),
        "the project name leads and keeps the larger share"
    );
    assert_eq!(
        (
            label.parts[1].text.as_str(),
            label.parts[1].tone,
            label.parts[1].gap_before
        ),
        ("main", PartTone::Dim, true),
        "the session title follows dimmed after air, without a glyph"
    );
}

#[test]
fn long_titles_shorten_in_the_middle_and_keep_their_end() {
    let label = TreeLabel::plain("feat/checkout-redesign-step-2");
    let parts: Vec<_> = label
        .parts
        .iter()
        .map(|part| (part.text.as_str(), part.fit))
        .collect();
    assert_eq!(
        parts,
        vec![
            ("feat/checkout-redesign", PartFit::Shrinks),
            ("-step-2", PartFit::Fixed),
        ]
    );

    // Short titles, and long ones without a short last segment, end-clip.
    assert_eq!(TreeLabel::plain("main").parts.len(), 1);
    assert_eq!(
        TreeLabel::plain("averyveryverylongbranchnamewithoutseparators")
            .parts
            .len(),
        1
    );
}

#[test]
fn single_agent_sessions_are_leaves_without_agent_rows() {
    let agents = [
        tree_agent("a", "/work/proj", Some("main"), SessionState::Active),
        tree_agent("b", "/work/proj", Some("feat/x"), SessionState::Idle),
    ];
    let rows = local_project_rows("proj", &agents, true, None);
    assert_eq!(rows.len(), 3);
    assert!(rows[1..].iter().all(|row| row.0 == 2 && row.1 == "leaf"));
}

#[test]
fn similar_session_names_show_distinguishing_suffix() {
    let titles = [
        "vault-curator-inbox-2026-10-06-0300",
        "vault-curator-inbox-2026-10-06-0900",
        "vault-curator-inbox-2026-10-06-1500",
    ];
    let cut = shared_prefix_cut(&titles);
    let label = split_title(titles[0], cut);
    let parts: Vec<_> = label
        .parts
        .iter()
        .map(|part| (part.text.as_str(), part.tone, part.fit))
        .collect();
    assert_eq!(
        parts,
        vec![
            ("vault-curator-…", PartTone::Dim, PartFit::Shrinks),
            ("10-06-0300", PartTone::Title, PartFit::Fixed),
        ]
    );
    assert_eq!(label.full, titles[0]);
    for title in titles {
        let tail = split_title(title, cut).parts.last().unwrap().text.clone();
        assert!(tail.chars().count() >= MIN_DISTINCT_TAIL_CHARS);
    }

    // Short or unrelated names keep their whole title.
    assert_eq!(shared_prefix_cut(&["feat/a", "feat/b"]), None);
    assert_eq!(shared_prefix_cut(&["main", "main"]), None);
    assert_eq!(shared_prefix_cut(&["main", "release"]), None);
    assert_eq!(shared_prefix_cut(&["only-one-title-here"]), None);
}

#[test]
fn idle_session_title_uses_muted_role() {
    assert_eq!(title_tone(SessionState::Idle), TitleTone::Quiet);
    assert_eq!(title_tone(SessionState::Active), TitleTone::Active);
    assert_eq!(title_tone(SessionState::Monitor), TitleTone::Active);
    assert_eq!(title_tone(SessionState::Waiting), TitleTone::Active);
}

#[test]
fn focused_session_row_has_stable_highlight() {
    let agents = [
        tree_agent("a", "/work/proj", Some("main"), SessionState::Active),
        tree_agent("b", "/work/proj", Some("feat/x"), SessionState::Idle),
    ];
    let rows = local_project_rows("proj", &agents, true, Some("b"));
    let focused: Vec<_> = rows.iter().filter(|row| row.3).collect();
    assert_eq!(
        focused.len(),
        1,
        "exactly the focused pane's session is marked"
    );
    assert_eq!(focused[0].2, "feat/x");
    assert!(local_project_rows("proj", &agents, true, None)
        .iter()
        .all(|row| !row.3));
}

#[test]
fn prefix_dimming_ignores_unrelated_siblings() {
    let titles = [
        "main",
        "vault-curator-inbox-2026-10-06-0300",
        "vault-curator-inbox-2026-10-06-0900",
    ];
    let cuts = shared_prefix_cuts(&titles);
    assert_eq!(
        cuts[0], None,
        "a title without a similar sibling stays whole"
    );
    assert_eq!(
        split_title(titles[1], cuts[1]).parts.last().unwrap().text,
        "10-06-0300"
    );
    assert_eq!(
        split_title(titles[2], cuts[2]).parts.last().unwrap().text,
        "10-06-0900"
    );
}

#[test]
fn directory_title_never_repeats_the_project_name() {
    let agents = [tree_agent(
        "a",
        "/work/proj/tools",
        None,
        SessionState::Active,
    )];
    assert_eq!(
        local_project_rows("proj", &agents, true, None),
        vec![(1, "leaf", "proj / tools".to_string(), false)],
        "a distinct directory is the session title on its own"
    );
}

#[test]
fn identical_titles_are_never_shortened() {
    let title = "vault-curator-inbox-2026-10-06-0300";
    assert_eq!(shared_prefix_cut(&[title, title]), None);
    assert_eq!(
        shared_prefix_cut(&["nightly-sync", "nightly-sync-2026-10-06"]),
        None,
        "a title that ends inside the shared part has nothing left to show"
    );
}

#[test]
fn session_name_repeating_the_project_falls_back_to_its_branch() {
    let mut named = tree_agent("a", "/work/proj", Some("feat/x"), SessionState::Active);
    named.name = "proj".into();
    assert_eq!(session_title(&named, "proj").as_deref(), Some("feat/x"));
}

#[test]
fn empty_working_directory_never_becomes_a_title() {
    let agent = tree_agent("a", "", None, SessionState::Active);
    assert_eq!(session_title(&agent, "proj"), None);
    let blank = tree_agent("b", "   ", None, SessionState::Active);
    assert_eq!(session_title(&blank, "proj"), None);
}

#[test]
fn shared_prefix_keeps_at_least_eight_distinguishing_characters_fixed() {
    let label = split_title("team-sync-feature-checkout-redesign-step-2", Some(10));
    let parts: Vec<_> = label
        .parts
        .iter()
        .map(|part| (part.text.as_str(), part.tone, part.fit))
        .collect();
    assert_eq!(
        parts,
        vec![
            ("team-sync-", PartTone::Dim, PartFit::Shrinks),
            ("feature-checkout", PartTone::Title, PartFit::Shrinks),
            ("-redesign-step-2", PartTone::Title, PartFit::Fixed),
        ]
    );
    let fixed = label.parts.last().unwrap().text.chars().count();
    assert!(fixed >= MIN_DISTINCT_TAIL_CHARS);
}

#[test]
fn merged_multi_agent_row_takes_the_session_tone() {
    let agents = [
        in_one_pty(tree_agent(
            "a",
            "/work/proj",
            Some("main"),
            SessionState::Active,
        )),
        in_one_pty(tree_agent(
            "b",
            "/work/proj",
            Some("main"),
            SessionState::Idle,
        )),
    ];
    let rows = project_tree_rows(
        "proj",
        group_project_sessions(false, Some("host-a"), &agents),
        "host-a\u{1f}/work/proj".to_string(),
        true,
        |_| true,
        |_: &SessionSnapshot| false,
    );
    match &rows[0].kind {
        TreeRowKind::Project { session_state, .. } => {
            assert_eq!(*session_state, Some(SessionState::Active));
        }
        other => panic!("expected the merged project row, got {other:?}"),
    }
}

fn nav_host(availability: HostAvailability) -> HostNode {
    HostNode {
        host: "host-a".to_string(),
        is_local: false,
        host_id: Some("host-a".to_string()),
        availability,
        inventory_status: AgentInventoryStatus::Ready,
        registry_node_id: None,
        projects: Vec::new(),
        needs_me: 0,
    }
}

/// Host → project → single-agent leaf `c`, then one PTY with agents `a` and `b`.
fn nav_fixture(host: &HostNode, agents: &[SessionSnapshot]) -> Vec<NavEntry> {
    let rows = project_tree_rows(
        "proj",
        group_project_sessions(false, Some("host-a"), agents),
        "host-a\u{1f}/work/proj".to_string(),
        true,
        |_| true,
        |_: &SessionSnapshot| false,
    );
    nav_entries(&[HostLayout {
        host,
        ident: "host-a".to_string(),
        expanded: true,
        rows,
    }])
}

fn nav_agents() -> [SessionSnapshot; 3] {
    [
        in_one_pty(tree_agent(
            "a",
            "/work/proj",
            Some("main"),
            SessionState::Active,
        )),
        in_one_pty(tree_agent(
            "b",
            "/work/proj",
            Some("main"),
            SessionState::Idle,
        )),
        tree_agent("c", "/work/proj", Some("feat/x"), SessionState::Idle),
    ]
}

fn nav_kind(row: &CockpitNavRow) -> &'static str {
    match row {
        CockpitNavRow::Host(_) => "host",
        CockpitNavRow::Project(_) => "project",
        CockpitNavRow::Session(_) => "session",
        CockpitNavRow::Agent(_) => "agent",
    }
}

#[test]
fn keyboard_rows_follow_the_visible_tree_and_only_reachable_agents_attach() {
    let agents = nav_agents();
    let host = nav_host(HostAvailability::Available);
    let entries = nav_fixture(&host, &agents);
    let shape: Vec<_> = entries
        .iter()
        .map(|entry| (nav_kind(&entry.row), entry.depth, entry.expanded))
        .collect();
    assert_eq!(
        shape,
        vec![
            ("host", 0, Some(true)),
            ("project", 1, Some(true)),
            ("agent", 2, None),
            ("session", 2, Some(true)),
            ("agent", 3, None),
            ("agent", 3, None),
        ]
    );
    for entry in entries
        .iter()
        .filter(|entry| matches!(entry.row, CockpitNavRow::Agent(_)))
    {
        assert!(matches!(
            entry.attach,
            Some(WorkspaceAction::AttachFleetSession { ref host_id, .. })
                if host_id.as_deref() == Some("host-a")
        ));
    }

    let unverified = nav_host(HostAvailability::Unverified);
    assert!(
        nav_fixture(&unverified, &agents)
            .iter()
            .all(|entry| entry.attach.is_none()),
        "agents on a host that cannot be routed must not attach from the keyboard"
    );
}

#[test]
fn up_and_down_clamp_and_start_at_the_first_row() {
    let agents = nav_agents();
    let host = nav_host(HostAvailability::Available);
    let entries = nav_fixture(&host, &agents);
    let first = entries[0].row.clone();
    let last = entries[entries.len() - 1].row.clone();
    assert_eq!(cursor_step(&entries, None, true), Some(first.clone()));
    assert_eq!(cursor_step(&entries, Some(&first), false), Some(first));
    assert_eq!(cursor_step(&entries, Some(&last), true), Some(last));
    assert_eq!(
        cursor_step(&entries, Some(&entries[1].row), true),
        Some(entries[2].row.clone())
    );
    assert_eq!(cursor_step(&[], None, true), None);
}

#[test]
fn left_and_right_fold_groups_and_walk_between_parent_and_child() {
    let agents = nav_agents();
    let host = nav_host(HostAvailability::Available);
    let entries = nav_fixture(&host, &agents);
    let leaf_c = &entries[2].row;
    let session = &entries[3].row;
    let agent_a = &entries[4].row;

    assert_eq!(
        cursor_expand_step(&entries, Some(agent_a), false),
        CursorMove::MoveTo(session.clone()),
        "Left on an agent moves to its session"
    );
    assert_eq!(
        cursor_expand_step(&entries, Some(session), false),
        CursorMove::Toggle(session.clone()),
        "Left on an open group folds it"
    );
    assert_eq!(
        cursor_expand_step(&entries, Some(session), true),
        CursorMove::MoveTo(agent_a.clone()),
        "Right on an open group enters its first child"
    );
    assert_eq!(
        cursor_expand_step(&entries, Some(leaf_c), true),
        CursorMove::Stay
    );
    assert_eq!(
        cursor_expand_step(&entries, Some(leaf_c), false),
        CursorMove::MoveTo(entries[1].row.clone()),
        "a single-agent leaf belongs to the project"
    );

    let mut collapsed = nav_fixture(&host, &agents);
    collapsed.truncate(1);
    collapsed[0].expanded = Some(false);
    let host_row = collapsed[0].row.clone();
    assert_eq!(
        cursor_expand_step(&collapsed, Some(&host_row), true),
        CursorMove::Toggle(host_row.clone())
    );
    assert_eq!(
        cursor_expand_step(&collapsed, Some(&host_row), false),
        CursorMove::Stay,
        "a collapsed root has no parent"
    );
}
