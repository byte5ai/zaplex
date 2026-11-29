use super::{
    secondary_return_target, sessions_entry_shows_attention, toolbelt_separators,
    view_remains_available, ToolPanelView, ToolbeltGroup,
};
use crate::workspace::view::global_search::view::GlobalSearchEntryFocus;

#[test]
fn waiting_signal_visible_on_sessions_entry_while_accounts_active() {
    // #504: with the accounts view open, a waiting agent must stay visible on
    // the Sessions entry; inside the tree its own header carries the count.
    assert!(sessions_entry_shows_attention(
        ToolPanelView::CockpitAccounts,
        true
    ));
    assert!(sessions_entry_shows_attention(
        ToolPanelView::SshManager,
        true
    ));
    assert!(!sessions_entry_shows_attention(
        ToolPanelView::Cockpit,
        true
    ));
    assert!(!sessions_entry_shows_attention(
        ToolPanelView::CockpitAccounts,
        false
    ));
}

#[test]
fn accounts_view_is_a_primary_view_without_back_target() {
    assert_eq!(
        secondary_return_target(
            ToolPanelView::CockpitAccounts,
            &[
                ToolPanelView::Cockpit,
                ToolPanelView::CockpitAccounts,
                ToolPanelView::SshManager,
            ],
        ),
        None
    );
    assert!(view_remains_available(
        ToolPanelView::CockpitAccounts,
        &[ToolPanelView::Cockpit, ToolPanelView::CockpitAccounts],
    ));
}

#[test]
fn toolbelt_sorts_into_agent_remote_and_local_groups_with_one_hairline_each() {
    // The order the workspace assembles the views in before grouping.
    let mut views = vec![
        ToolPanelView::Cockpit,
        ToolPanelView::CockpitAccounts,
        ToolPanelView::SshManager,
        ToolPanelView::ServerFileBrowser,
        ToolPanelView::ProjectExplorer,
        ToolPanelView::GlobalSearch {
            entry_focus: GlobalSearchEntryFocus::Results,
        },
        ToolPanelView::ConversationListView,
        ToolPanelView::SkillManager,
    ];
    views.sort_by_key(|view| view.toolbelt_group());
    assert_eq!(
        views,
        vec![
            ToolPanelView::Cockpit,
            ToolPanelView::CockpitAccounts,
            ToolPanelView::ConversationListView,
            ToolPanelView::SshManager,
            ToolPanelView::ServerFileBrowser,
            ToolPanelView::ProjectExplorer,
            ToolPanelView::GlobalSearch {
                entry_focus: GlobalSearchEntryFocus::Results,
            },
            ToolPanelView::SkillManager,
        ]
    );
    let groups: Vec<ToolbeltGroup> = views.iter().map(|view| view.toolbelt_group()).collect();
    assert_eq!(
        toolbelt_separators(&groups),
        vec![false, false, false, true, false, true, false, false]
    );
}

#[test]
fn a_single_group_toolbelt_has_no_hairline() {
    assert_eq!(
        toolbelt_separators(&[ToolbeltGroup::Remote, ToolbeltGroup::Remote]),
        vec![false, false]
    );
    assert!(toolbelt_separators(&[]).is_empty());
}
