//! Unit tests for panel.rs — covers pure logic like tree building, parent resolution, and display sorting.
//!
//! Author: logic

use super::*;
use std::cell::RefCell;
use std::rc::Rc;

use chrono::NaiveDateTime;
use diesel::Connection;
use diesel_migrations::MigrationHarness;
use pathfinder_geometry::rect::RectF;
use pathfinder_geometry::vector::vec2f;
use remote_server::proto::SessionList;
use warp_core::ui::appearance::Appearance;
use warp_ssh_manager::{NodeKind, OneKeyCredentialKind, SshNode};
use warpui::platform::WindowStyle;
use warpui::units::IntoPixels;
use warpui::{App, Event, Presenter, Scene, WindowInvalidation};

use crate::cockpit::favorites::FavoritesStore;
use crate::settings_view::keybindings::KeybindingChangedNotifier;
use crate::test_util::settings::initialize_settings_for_tests;

#[test]
fn connection_server_rows_expose_favorite_connect_disconnect_and_management_actions() {
    assert_eq!(
        connection_row_capabilities(NodeKind::Server, false, false),
        ConnectionRowCapabilities {
            favorite: true,
            connect: true,
            disconnect: false,
            management: true,
        }
    );
    assert_eq!(
        connection_row_capabilities(NodeKind::Server, false, true),
        ConnectionRowCapabilities {
            favorite: true,
            connect: false,
            disconnect: true,
            management: true,
        }
    );
}

#[derive(Clone, Debug)]
enum ConnectionRowTestAction {
    Primary,
    Favorite,
}

struct ConnectionRowTestView {
    primary_state: MouseStateHandle,
    favorite_action: CompactRowAction,
    use_session_layout: bool,
    primary_clicks: usize,
    favorite_clicks: usize,
}

impl ConnectionRowTestView {
    fn new(ctx: &mut ViewContext<Self>) -> Self {
        Self {
            primary_state: MouseStateHandle::default(),
            favorite_action: CompactRowAction::new(
                crate::ui_components::icons::Icon::Star,
                "Favorite",
                ConnectionRowTestAction::Favorite,
                ctx,
            ),
            use_session_layout: false,
            primary_clicks: 0,
            favorite_clicks: 0,
        }
    }
}

impl Entity for ConnectionRowTestView {
    type Event = ();
}

impl TypedActionView for ConnectionRowTestView {
    type Action = ConnectionRowTestAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            ConnectionRowTestAction::Primary => self.primary_clicks += 1,
            ConnectionRowTestAction::Favorite => self.favorite_clicks += 1,
        }
        ctx.notify();
    }
}

impl View for ConnectionRowTestView {
    fn ui_name() -> &'static str {
        "ConnectionRowTestView"
    }

    fn render(&self, _app: &AppContext) -> Box<dyn Element> {
        let primary_target = Hoverable::new(self.primary_state.clone(), |_| {
            ConstrainedBox::new(Empty::new().finish())
                .with_width(240.0)
                .with_height(32.0)
                .finish()
        })
        .on_click(|ctx, _, _| ctx.dispatch_typed_action(ConnectionRowTestAction::Primary))
        .finish();
        let favorite_action = SavePosition::new(
            self.favorite_action.render(),
            "connection_row_test:favorite",
        )
        .finish();

        let row = if self.use_session_layout {
            compose_session_row_targets(primary_target, Some(favorite_action), None)
        } else {
            compose_connection_row_targets(primary_target, Some(favorite_action), None, None, None)
        };
        Stack::new().with_child(row).finish()
    }
}

#[test]
fn compact_connection_secondary_action_survives_rerender_without_triggering_primary_row_click() {
    for use_session_layout in [false, true] {
        App::test((), |mut app| async move {
            app.add_singleton_model(|_| Appearance::mock());
            let (window_id, view) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
                let mut view = ConnectionRowTestView::new(ctx);
                view.use_session_layout = use_session_layout;
                view
            });
            let presenter = Rc::new(RefCell::new(Presenter::new(window_id)));
            let invalidation = WindowInvalidation {
                updated: app.read(|ctx| ctx.view_ids_for_window(window_id).into_iter().collect()),
                ..Default::default()
            };

            let click_position = app.update({
                let presenter = presenter.clone();
                let invalidation = invalidation.clone();
                move |ctx| {
                    presenter.borrow_mut().invalidate(invalidation, ctx);
                    presenter
                        .borrow_mut()
                        .build_scene(vec2f(320.0, 60.0), 1.0, None, ctx);
                    presenter
                        .borrow()
                        .position_cache()
                        .get_position("connection_row_test:favorite")
                        .expect("favorite action should be positioned")
                        .center()
                }
            });

            app.update({
                let presenter = presenter.clone();
                move |ctx| {
                    ctx.simulate_window_event(
                        Event::LeftMouseDown {
                            position: click_position,
                            modifiers: Default::default(),
                            click_count: 1,
                            is_first_mouse: false,
                        },
                        window_id,
                        presenter,
                    );
                }
            });
            app.update({
                let presenter = presenter.clone();
                let invalidation = invalidation.clone();
                move |ctx| {
                    presenter.borrow_mut().invalidate(invalidation, ctx);
                    presenter
                        .borrow_mut()
                        .build_scene(vec2f(320.0, 60.0), 1.0, None, ctx);
                }
            });
            app.update({
                let presenter = presenter.clone();
                move |ctx| {
                    ctx.simulate_window_event(
                        Event::LeftMouseUp {
                            position: click_position,
                            modifiers: Default::default(),
                        },
                        window_id,
                        presenter,
                    );
                }
            });

            view.read(&app, |view, _| {
                assert_eq!(view.favorite_clicks, 1);
                assert_eq!(view.primary_clicks, 0);
            });
            for event in [
                Event::LeftMouseDown {
                    position: vec2f(30.0, 15.0),
                    modifiers: Default::default(),
                    click_count: 1,
                    is_first_mouse: false,
                },
                Event::LeftMouseUp {
                    position: vec2f(30.0, 15.0),
                    modifiers: Default::default(),
                },
            ] {
                app.update(|ctx| {
                    ctx.simulate_window_event(event, window_id, presenter.clone());
                });
            }
            view.read(&app, |view, _| {
                assert_eq!(
                    view.primary_clicks, 1,
                    "the identity must open exactly once"
                );
                assert_eq!(
                    view.favorite_clicks, 1,
                    "the primary must not trigger the sibling icon"
                );
            });
        });
    }
}

#[test]
fn session_rows_keep_flexible_identity_fixed_actions_and_only_semantic_metadata() {
    for width in [250.0, 320.0, 480.0] {
        App::test((), |mut app| async move {
            crate::i18n::init(Some("en"));
            initialize_settings_for_tests(&mut app);
            app.add_singleton_model(|_| Appearance::mock());
            app.add_singleton_model(|_| SshTreeChangedNotifier::new());
            app.add_singleton_model(FavoritesStore::new_for_test);
            app.add_singleton_model(RemoteServerManager::new);

            let sessions = [
                SessionInfo {
                    session_id: "12345678-abcdef-0123456789".into(),
                    title: "A session identity that is much wider than the minimum sidebar".into(),
                    ring_bytes: 223_232,
                    ..Default::default()
                },
                SessionInfo {
                    session_id: "87654321-abcdef-0123456789".into(),
                    cwd: "/srv/a-project-with-a-long-name-to-test-the-shared-short-identity".into(),
                    ring_bytes: 1_048_576,
                    ..Default::default()
                },
            ];
            let multiplexer = MultiplexerSessionInfo {
                name: "A byobu session with a deliberately long descriptive name".into(),
                target: "fixture-session".into(),
                kind: MultiplexerKind::ByobuTmux as i32,
                windows: 12,
                attached_clients: 2,
            };
            let mut keys: Vec<String> = sessions
                .iter()
                .map(|session| session_row_key("fixture-host", session, None))
                .collect();
            let mux_key = multiplexer_row_key("fixture-host", &multiplexer);
            keys.push(mux_key.clone());
            let (window_id, panel) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
                let mut panel = SshManagerPanel::new(ctx);
                panel.set_nodes_for_test(
                    vec![server(
                        "fixture-host",
                        None,
                        "build-node-with-a-long-identity-to-test-the-whole-remaining-width",
                        0,
                    )],
                    ctx,
                );
                panel.resilient_hosts.insert("fixture-host".into());
                panel.sessions_expanded.insert("fixture-host".into());
                let generation = panel.begin_session_fetch("fixture-host").unwrap();
                panel.complete_session_fetch(
                    "fixture-host",
                    generation,
                    Ok(
                        crate::remote_server::session_inventory::HostSessionInventory {
                            daemon: SessionList {
                                sessions: sessions.to_vec(),
                                host_ring_cap_bytes: 268_435_456,
                                ..Default::default()
                            },
                            sessions: sessions
                                .into_iter()
                                .map(|session| {
                                    crate::remote_server::session_inventory::RoutedDaemonSession {
                                        host_id: None,
                                        daemon_runtime: None,
                                        session,
                                        route: None,
                                    }
                                })
                                .collect(),
                            multiplexers: remote_server::proto::MultiplexerSessionList {
                                sessions: vec![multiplexer],
                                ..Default::default()
                            },
                        },
                    ),
                    ctx,
                );
                panel
            });
            let presenter = Rc::new(RefCell::new(Presenter::new(window_id)));
            let invalidation = WindowInvalidation {
                updated: app.read(|ctx| ctx.view_ids_for_window(window_id).into_iter().collect()),
                ..Default::default()
            };
            let render = |app: &mut App| {
                app.update(|ctx| {
                    presenter.borrow_mut().invalidate(invalidation.clone(), ctx);
                    presenter
                        .borrow_mut()
                        .build_scene(vec2f(width, 800.0), 1.0, None, ctx);
                });
            };
            render(&mut app);
            let position = |key: &str, part: &str| {
                presenter
                    .borrow()
                    .position_cache()
                    .get_position(&format!("ssh-manager-session:{key}:{part}"))
                    .expect("the actual session row should be positioned")
            };
            let action = position(&mux_key, "open");
            let first_title = position(&keys[0], "title");
            let host_title = presenter
                .borrow()
                .position_cache()
                .get_position("ssh-manager-node:fixture-host:title")
                .unwrap();
            let refresh = presenter
                .borrow()
                .position_cache()
                .get_position("ssh-manager-node:fixture-host:refresh")
                .unwrap();
            let disclosure = presenter
                .borrow()
                .position_cache()
                .get_position("ssh-manager-node:fixture-host:disclosure")
                .unwrap();
            let persistence_mark_width = app.read(|ctx| Appearance::as_ref(ctx).ui_font_body());
            // The test FontDB has zero intrinsic text width. Check the allocated
            // slot against every fixed neighbor, rather than an estimated minimum.
            let expected_title_start = disclosure.max_x() + ITEM_PADDING_HORIZONTAL;
            let expected_title_end = refresh.min_x()
                - ITEM_PADDING_HORIZONTAL
                - persistence_mark_width
                - ITEM_ICON_TEXT_SPACING;
            let expected_title_width = expected_title_end - expected_title_start;
            assert!((host_title.min_x() - expected_title_start).abs() < 0.5);
            assert!(
                (host_title.width() - expected_title_width).abs() < 0.5,
                "host identity must fill the flexible remainder at {width}px: got {}, expected {expected_title_width}",
                host_title.width()
            );
            assert!((host_title.max_x() - expected_title_end).abs() < 0.5);
            assert!((disclosure.min_x() - ITEM_PADDING_HORIZONTAL).abs() < 0.5);
            assert!((disclosure.width() - ROW_ACTION_SIZE).abs() < 0.5);
            assert!((refresh.width() - ROW_ACTION_SIZE).abs() < 0.5);
            assert!(
                (refresh.min_x() + 3.0 * ROW_ACTION_SIZE + ITEM_PADDING_HORIZONTAL - width).abs()
                    < 0.5,
                "refresh, favorite and connection must retain their fixed trailing slots"
            );
            for key in &keys {
                let title = position(key, "title");
                assert!((title.min_x() - first_title.min_x()).abs() < 0.5);
                assert!(title.width() > 100.0, "identity must retain useful width");
                assert!(title.max_x() <= width - ITEM_PADDING_HORIZONTAL + 0.5);
            }
            for key in &keys[..2] {
                assert!(
                    presenter
                        .borrow()
                        .position_cache()
                        .get_position(&format!("ssh-manager-session:{key}:metadata"))
                        .is_none(),
                    "ordinary native session rows must not expose output-buffer metrics"
                );
            }
            let mux_metadata = position(&mux_key, "metadata");
            assert!((mux_metadata.min_x() - position(&mux_key, "title").min_x()).abs() < 0.5);
            assert!(mux_metadata.max_x() <= width - ITEM_PADDING_HORIZONTAL + 0.5);
            assert!(mux_metadata.min_y() >= position(&mux_key, "title").max_y());
            assert!(position(&mux_key, "title").max_x() <= action.min_x());
            assert!(mux_metadata.max_x() <= action.min_x());
            assert!((action.width() - 22.0).abs() < 0.5);
            assert!(action.max_x() <= width - ITEM_PADDING_HORIZONTAL + 0.5);

            app.update(|ctx| {
                ctx.simulate_window_event(
                    Event::MouseMoved {
                        position: action.center(),
                        cmd: false,
                        shift: false,
                        is_synthetic: false,
                    },
                    window_id,
                    presenter.clone(),
                );
            });
            render(&mut app);
            assert_eq!(
                position(&mux_key, "open"),
                action,
                "hover must not shift actions"
            );
            assert_eq!(position(&keys[0], "title"), first_title);

            let project_title = position(&keys[1], "title");
            app.update(|ctx| {
                ctx.simulate_window_event(
                    Event::MouseMoved {
                        position: project_title.center(),
                        cmd: false,
                        shift: false,
                        is_synthetic: false,
                    },
                    window_id,
                    presenter.clone(),
                );
            });
            render(&mut app);
            assert_eq!(position(&keys[1], "title"), project_title);
            assert_eq!(position(&mux_key, "open"), action);

            let generation = panel.update(&mut app, |panel, ctx| {
                let generation = panel.begin_session_fetch("fixture-host").unwrap();
                ctx.notify();
                generation
            });
            render(&mut app);
            for key in &keys {
                assert!(position(key, "title").width() > 100.0);
            }
            assert_eq!(
                position(&keys[0], "title"),
                first_title,
                "refresh must not move existing rows"
            );
            assert_eq!(
                presenter
                    .borrow()
                    .position_cache()
                    .get_position("ssh-manager-node:fixture-host:refresh")
                    .unwrap(),
                refresh
            );
            panel.update(&mut app, |panel, ctx| {
                panel.set_connecting("fixture-host", true, ctx);
            });
            render(&mut app);
            assert_eq!(
                presenter
                    .borrow()
                    .position_cache()
                    .get_position("ssh-manager-node:fixture-host:title")
                    .unwrap(),
                host_title,
                "connecting feedback must not steal identity width"
            );
            panel.update(&mut app, |panel, ctx| {
                panel.complete_session_fetch(
                    "fixture-host",
                    generation,
                    Err("The inventory refresh timed out.".into()),
                    ctx,
                );
            });
            render(&mut app);
            {
                let presenter = presenter.borrow();
                assert!(presenter
                    .position_cache()
                    .get_position("ssh-manager-session-error:fixture-host")
                    .is_some());
                for key in &keys {
                    assert!(
                        presenter
                            .position_cache()
                            .get_position(&format!("ssh-manager-session:{key}:title"))
                            .is_none(),
                        "failed refresh must not present old inventory as current"
                    );
                }
            }
            let (retry_generation, inventory) = panel.update(&mut app, |panel, ctx| {
                // Cover the first-load failure too: there is no cached inventory
                // available to keep the previous error visible during a retry.
                let inventory = panel
                    .host_session_inventories
                    .remove("fixture-host")
                    .unwrap();
                let generation = panel.begin_session_fetch("fixture-host").unwrap();
                assert_eq!(panel.begin_session_fetch("fixture-host"), None);
                assert_eq!(panel.begin_session_fetch("fixture-host"), None);
                assert_eq!(
                    panel.sessions_error["fixture-host"],
                    "The inventory refresh timed out."
                );
                ctx.notify();
                (generation, inventory)
            });
            render(&mut app);
            assert!(
                presenter
                    .borrow()
                    .position_cache()
                    .get_position("ssh-manager-session-error:fixture-host")
                    .is_some(),
                "a queued retry must not replace a first-load error with loading alone"
            );
            assert!(
                presenter
                    .borrow()
                    .position_cache()
                    .get_position("ssh-manager-sessions-loading:fixture-host")
                    .is_none(),
                "a retry after an error must not add a second status row"
            );
            panel.update(&mut app, |panel, ctx| {
                assert!(panel.complete_session_fetch(
                    "fixture-host",
                    retry_generation,
                    Ok(inventory),
                    ctx
                ));
                assert!(!panel.sessions_error.contains_key("fixture-host"));
            });
            render(&mut app);
            assert!(presenter
                .borrow()
                .position_cache()
                .get_position("ssh-manager-session-error:fixture-host")
                .is_none());
            for key in &keys {
                assert!(position(key, "title").width() > 100.0);
            }
            let mux_events = Rc::new(RefCell::new(0usize));
            app.update(|ctx| {
                let events = mux_events.clone();
                ctx.subscribe_to_view(&panel, move |_, event, _| {
                    if matches!(
                        event,
                        SshManagerPanelEvent::PersistenceError(_)
                            | SshManagerPanelEvent::OpenMultiplexerSession { .. }
                    ) {
                        *events.borrow_mut() += 1;
                    }
                });
            });
            for (key, part, is_mux) in [
                (&keys[0], "open", false),
                (&mux_key, "open", true),
                (&mux_key, "title", true),
            ] {
                let click = position(key, part).center();
                let before = *mux_events.borrow();
                app.update(|ctx| {
                    ctx.simulate_window_event(
                        Event::LeftMouseDown {
                            position: click,
                            modifiers: Default::default(),
                            click_count: 1,
                            is_first_mouse: false,
                        },
                        window_id,
                        presenter.clone(),
                    );
                });
                let inventory = panel.update(&mut app, |panel, ctx| {
                    let inventory = panel.host_session_inventories["fixture-host"].clone();
                    let generation = panel.begin_session_fetch("fixture-host").unwrap();
                    panel.complete_session_fetch(
                        "fixture-host",
                        generation,
                        Ok(inventory.clone()),
                        ctx,
                    );
                    inventory
                });
                render(&mut app);
                app.update(|ctx| {
                    ctx.simulate_window_event(
                        Event::LeftMouseUp {
                            position: click,
                            modifiers: Default::default(),
                        },
                        window_id,
                        presenter.clone(),
                    );
                });
                if is_mux {
                    assert_eq!(
                        *mux_events.borrow(),
                        before + 1,
                        "refresh must preserve the mux title/icon click exactly once"
                    );
                } else {
                    panel.read(&app, |panel, _| {
                        assert!(
                            panel.sessions_error.contains_key("fixture-host"),
                            "refresh must preserve the daemon open click"
                        )
                    });
                }
                panel.update(&mut app, |panel, ctx| {
                    let generation = panel.begin_session_fetch("fixture-host").unwrap();
                    panel.complete_session_fetch("fixture-host", generation, Ok(inventory), ctx);
                });
                render(&mut app);
            }
            for event in [
                Event::LeftMouseDown {
                    position: disclosure.center(),
                    modifiers: Default::default(),
                    click_count: 1,
                    is_first_mouse: false,
                },
                Event::LeftMouseUp {
                    position: disclosure.center(),
                    modifiers: Default::default(),
                },
            ] {
                app.update(|ctx| {
                    ctx.simulate_window_event(event, window_id, presenter.clone());
                });
            }
            render(&mut app);
            panel.read(&app, |panel, _| {
                assert!(!panel.sessions_expanded.contains("fixture-host"));
                assert!(
                    panel.selected_id.is_none(),
                    "disclosure must not bubble to host selection"
                );
            });
            assert!(presenter
                .borrow()
                .position_cache()
                .get_position(&format!("ssh-manager-session:{}:title", keys[0]))
                .is_none());
            assert_eq!(
                presenter
                    .borrow()
                    .position_cache()
                    .get_position("ssh-manager-node:fixture-host:disclosure")
                    .unwrap(),
                disclosure
            );
        });
    }
}

#[test]
fn panel_content_can_scroll_when_ssh_list_is_taller_than_panel() {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        app.add_singleton_model(|_| SshTreeChangedNotifier::new());
        app.add_singleton_model(FavoritesStore::new_for_test);
        app.add_singleton_model(RemoteServerManager::new);

        let nodes = (0..60)
            .map(|i| {
                let name = if i == 0 {
                    "server-with-a-name-that-is-much-wider-than-the-sidebar".to_owned()
                } else {
                    format!("server-{i}")
                };
                server(&format!("s{i}"), None, &name, i)
            })
            .collect::<Vec<_>>();
        let (window_id, panel) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let mut panel = SshManagerPanel::new(ctx);
            panel.set_nodes_for_test(nodes, ctx);
            panel
        });
        let mut presenter = Presenter::new(window_id);
        let mut updated = std::collections::HashSet::new();
        updated.insert(app.root_view_id(window_id).unwrap());
        let invalidation = WindowInvalidation {
            updated,
            ..Default::default()
        };

        app.update(|ctx| {
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(vec2f(240.0, 120.0), 1.0, None, ctx);
        });
        let scroll_state = panel.read(&app, |panel, _| panel.content_scroll_state.clone());

        scroll_state.scroll_by(10_000_f32.into_pixels());
        app.update(|ctx| {
            presenter.invalidate(invalidation, ctx);
            presenter.build_scene(vec2f(240.0, 120.0), 1.0, None, ctx);
        });

        let scroll_start = scroll_state.scroll_start().as_f32();
        assert!(scroll_start > 0.0);
        assert!(scroll_start < 10_000.0);
    });
}

#[test]
fn right_click_moves_visible_focus_to_the_context_menu_target() {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        app.add_singleton_model(|_| SshTreeChangedNotifier::new());
        app.add_singleton_model(FavoritesStore::new_for_test);
        app.add_singleton_model(RemoteServerManager::new);
        let (window_id, panel) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let mut panel = SshManagerPanel::new(ctx);
            panel.set_nodes_for_test(
                vec![
                    server("host-a", None, "Host A", 0),
                    server("host-b", None, "Host B", 1),
                ],
                ctx,
            );
            panel
        });
        let presenter = Rc::new(RefCell::new(Presenter::new(window_id)));
        let render = |app: &mut App| {
            app.update(|ctx| {
                presenter.borrow_mut().invalidate(
                    WindowInvalidation {
                        updated: ctx.view_ids_for_window(window_id).into_iter().collect(),
                        ..Default::default()
                    },
                    ctx,
                );
                presenter
                    .borrow_mut()
                    .build_scene(vec2f(320.0, 500.0), 1.0, None, ctx)
            })
        };
        let position = |id: &str| {
            presenter
                .borrow()
                .position_cache()
                .get_position(&format!("ssh-manager-node:{id}:title"))
                .expect("the real host title must be laid out")
                .center()
        };
        render(&mut app);
        let host_a = position("host-a");
        let host_b = position("host-b");
        for event in [
            Event::LeftMouseDown {
                position: host_a,
                modifiers: Default::default(),
                click_count: 1,
                is_first_mouse: false,
            },
            Event::LeftMouseUp {
                position: host_a,
                modifiers: Default::default(),
            },
        ] {
            app.update(|ctx| {
                ctx.simulate_window_event(event, window_id, presenter.clone());
            });
        }
        let selection_background: ElementFill = app.read(|ctx| {
            ItemHighlightState::Selected
                .background_color(Appearance::as_ref(ctx))
                .unwrap()
                .into()
        });
        let scene = render(&mut app);
        assert!(
            scene.layers().flat_map(|layer| &layer.rects).any(|rect| {
                rect.bounds.contains_point(host_a) && rect.background == selection_background
            }),
            "left click must visibly focus host A before opening the other menu"
        );
        panel.read(&app, |panel, _| {
            assert!(panel.keyboard_focused);
            assert_eq!(panel.focused_row, Some(FocusedRow::Node("host-a".into())));
        });
        app.update(|ctx| {
            ctx.simulate_window_event(
                Event::RightMouseDown {
                    position: host_b,
                    cmd: false,
                    shift: false,
                    click_count: 1,
                },
                window_id,
                presenter.clone(),
            );
        });
        let scene = render(&mut app);
        panel.read(&app, |panel, app| {
            // The shared menu holds the keyboard while it is open.
            assert!(panel.context_menu.as_ref(app).items_len() > 0);
            assert_eq!(panel.selected_id.as_deref(), Some("host-b"));
            assert_eq!(panel.focused_row, Some(FocusedRow::Node("host-b".into())));
            assert_eq!(panel.context_menu_target.as_deref(), Some("host-b"));
            assert!(panel.context_menu_position.is_some());
        });
        assert!(
            scene.layers().flat_map(|layer| &layer.rects).any(|rect| {
                rect.bounds.contains_point(host_b) && rect.background == selection_background
            }),
            "the highlighted host must be the host affected by context-menu actions"
        );
        assert!(
            !scene.layers().flat_map(|layer| &layer.rects).any(|rect| {
                rect.bounds.contains_point(host_a) && rect.background == selection_background
            }),
            "the previous host must not retain the selection highlight"
        );
        panel.update(&mut app, |panel, ctx| {
            panel.on_open_context_menu(None, vec2f(0.0, 400.0), ctx);
            assert!(panel.selected_id.is_none());
            assert!(panel.focused_row.is_none());
            assert!(panel.context_menu_target.is_none());
        });
    });
}

#[test]
fn keyboard_navigation_reaches_both_session_kinds_and_enter_uses_the_exact_session() {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        app.add_singleton_model(|_| SshTreeChangedNotifier::new());
        app.add_singleton_model(FavoritesStore::new_for_test);
        app.add_singleton_model(RemoteServerManager::new);
        app.update(init);
        let daemon = SessionInfo {
            session_id: "keyboard-pty".into(),
            generation: 7,
            ..Default::default()
        };
        let mux = MultiplexerSessionInfo {
            name: "keyboard-mux".into(),
            target: "exact-mux".into(),
            kind: MultiplexerKind::Tmux as i32,
            ..Default::default()
        };
        let daemon_key = session_row_key("keyboard-host", &daemon, None);
        let mux_key = multiplexer_row_key("keyboard-host", &mux);
        let (window_id, panel) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let mut panel = SshManagerPanel::new(ctx);
            panel.set_nodes_for_test(vec![server("keyboard-host", None, "Keyboard host", 0)], ctx);
            panel.resilient_hosts.insert("keyboard-host".into());
            panel.sessions_expanded.insert("keyboard-host".into());
            let generation = panel.begin_session_fetch("keyboard-host").unwrap();
            panel.complete_session_fetch(
                "keyboard-host",
                generation,
                Ok(
                    crate::remote_server::session_inventory::HostSessionInventory {
                        daemon: SessionList::default(),
                        sessions: vec![
                            crate::remote_server::session_inventory::RoutedDaemonSession {
                                host_id: None,
                                daemon_runtime: None,
                                session: daemon,
                                route: None,
                            },
                        ],
                        multiplexers: remote_server::proto::MultiplexerSessionList {
                            sessions: vec![mux],
                            ..Default::default()
                        },
                    },
                ),
                ctx,
            );
            ctx.focus_self();
            panel
        });
        let presenter = Rc::new(RefCell::new(Presenter::new(window_id)));
        let render = |app: &mut App| {
            app.update(|ctx| {
                presenter.borrow_mut().invalidate(
                    WindowInvalidation {
                        updated: ctx.view_ids_for_window(window_id).into_iter().collect(),
                        ..Default::default()
                    },
                    ctx,
                );
                presenter
                    .borrow_mut()
                    .build_scene(vec2f(250.0, 300.0), 1.0, None, ctx);
            })
        };
        let key = |app: &mut App, key: &str| {
            app.update(|ctx| {
                ctx.simulate_window_event(
                    Event::KeyDown {
                        keystroke: warpui::keymap::Keystroke::parse(key).unwrap(),
                        chars: key.to_string(),
                        details: warpui::event::KeyEventDetails::default(),
                        is_composing: false,
                    },
                    window_id,
                    presenter.clone(),
                )
            })
        };
        render(&mut app);
        assert!(key(&mut app, "down"));
        render(&mut app);
        panel.read(&app, |panel, _| {
            assert_eq!(
                panel.focused_row,
                Some(FocusedRow::Session(daemon_key.clone()))
            )
        });
        assert!(key(&mut app, "down"));
        render(&mut app);
        panel.read(&app, |panel, _| {
            assert_eq!(panel.focused_row, Some(FocusedRow::Session(mux_key.clone())));
            let rows = panel.navigation_rows();
            assert!(matches!(&rows[2].1, SshManagerPanelAction::OpenMultiplexerSession { session, .. } if session.target == "exact-mux"));
        });
        assert!(key(&mut app, "up"));
        render(&mut app);
        assert!(key(&mut app, "enter"));
        panel.read(&app, |panel, _| {
            // This fixture intentionally has no saved database host. Reaching the
            // daemon's missing-host error proves Enter dispatched adoption, not Connect.
            assert!(panel.sessions_error.contains_key("keyboard-host"));
            assert_eq!(
                panel.focused_row,
                Some(FocusedRow::Node("keyboard-host".into()))
            );
            assert_eq!(panel.focused_node_id().as_deref(), Some("keyboard-host"));
            assert_eq!(
                panel.navigation_rows().len(),
                1,
                "stale/error sessions must not remain keyboard targets"
            );
        });
    });
}

fn keyboard_panel_fixture(
    app: &mut App,
    nodes: Vec<SshNode>,
    sessions: Vec<crate::remote_server::session_inventory::RoutedDaemonSession>,
) -> (
    warpui::WindowId,
    warpui::ViewHandle<SshManagerPanel>,
    Rc<RefCell<Presenter>>,
) {
    crate::i18n::init(Some("en"));
    initialize_settings_for_tests(app);
    app.add_singleton_model(|_| Appearance::mock());
    app.add_singleton_model(|_| SshTreeChangedNotifier::new());
    app.add_singleton_model(FavoritesStore::new_for_test);
    app.add_singleton_model(RemoteServerManager::new);
    app.add_singleton_model(|_| KeybindingChangedNotifier::mock());
    app.update(init);
    app.update(crate::menu::init);
    let (window_id, panel) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
        let mut panel = SshManagerPanel::new(ctx);
        let host_id = nodes
            .iter()
            .find(|node| node.kind == NodeKind::Server)
            .map(|node| node.id.clone());
        panel.set_nodes_for_test(nodes, ctx);
        if let (Some(host_id), false) = (host_id, sessions.is_empty()) {
            panel.resilient_hosts.insert(host_id.clone());
            panel.sessions_expanded.insert(host_id.clone());
            let generation = panel.begin_session_fetch(&host_id).unwrap();
            panel.complete_session_fetch(
                &host_id,
                generation,
                Ok(
                    crate::remote_server::session_inventory::HostSessionInventory {
                        daemon: SessionList::default(),
                        sessions,
                        multiplexers: Default::default(),
                    },
                ),
                ctx,
            );
        }
        ctx.focus_self();
        panel
    });
    (
        window_id,
        panel,
        Rc::new(RefCell::new(Presenter::new(window_id))),
    )
}

fn render_keyboard_panel(
    app: &mut App,
    window_id: warpui::WindowId,
    presenter: &Rc<RefCell<Presenter>>,
) {
    app.update(|ctx| {
        presenter.borrow_mut().invalidate(
            WindowInvalidation {
                updated: ctx.view_ids_for_window(window_id).into_iter().collect(),
                ..Default::default()
            },
            ctx,
        );
        presenter
            .borrow_mut()
            .build_scene(vec2f(250.0, 300.0), 1.0, None, ctx);
    })
}

fn press_panel_key(
    app: &mut App,
    window_id: warpui::WindowId,
    presenter: &Rc<RefCell<Presenter>>,
    key: &str,
) -> bool {
    let handled = app.update(|ctx| {
        ctx.simulate_window_event(
            Event::KeyDown {
                keystroke: warpui::keymap::Keystroke::parse(key).unwrap(),
                chars: String::new(),
                details: warpui::event::KeyEventDetails::default(),
                is_composing: false,
            },
            window_id,
            presenter.clone(),
        )
    });
    render_keyboard_panel(app, window_id, presenter);
    handled
}

#[test]
fn f2_renames_the_focused_folder_and_shift_f10_opens_a_keyboard_menu() {
    App::test((), |mut app| async move {
        let (window_id, panel, presenter) = keyboard_panel_fixture(
            &mut app,
            vec![
                folder("folder-a", None, "Folder A", 0),
                server("host-b", None, "Host B", 1),
            ],
            vec![],
        );
        render_keyboard_panel(&mut app, window_id, &presenter);
        panel.read(&app, |panel, _| {
            assert_eq!(panel.focused_row, Some(FocusedRow::Node("folder-a".into())));
        });

        assert!(press_panel_key(&mut app, window_id, &presenter, "f2"));
        panel.update(&mut app, |panel, ctx| {
            assert_eq!(
                panel.rename_state.as_ref().map(|rs| rs.node_id.as_str()),
                Some("folder-a")
            );
            panel.cancel_rename(ctx);
            ctx.focus_self();
        });
        render_keyboard_panel(&mut app, window_id, &presenter);

        assert!(press_panel_key(
            &mut app,
            window_id,
            &presenter,
            "shift-f10"
        ));
        panel.read(&app, |panel, app| {
            assert_eq!(panel.context_menu_target.as_deref(), Some("folder-a"));
            assert!(panel.context_menu_position.is_some());
            assert_eq!(
                panel.context_menu.as_ref(app).selected_index(),
                Some(0),
                "a keyboard-opened menu starts on its first entry"
            );
        });
        assert!(press_panel_key(&mut app, window_id, &presenter, "down"));
        panel.read(&app, |panel, app| {
            assert_eq!(panel.context_menu.as_ref(app).selected_index(), Some(1));
            assert_eq!(
                panel.focused_row,
                Some(FocusedRow::Node("folder-a".into())),
                "arrow keys move inside the open menu, not through the tree"
            );
        });
        assert!(press_panel_key(&mut app, window_id, &presenter, "escape"));
        panel.read(&app, |panel, _| {
            assert!(panel.context_menu_position.is_none());
            assert!(
                panel.keyboard_focused,
                "closing the menu returns the keyboard to the tree"
            );
        });

        // Folder menu: New folder, New server, Rename, Delete.
        assert!(press_panel_key(
            &mut app,
            window_id,
            &presenter,
            "shift-f10"
        ));
        assert!(press_panel_key(&mut app, window_id, &presenter, "down"));
        assert!(press_panel_key(&mut app, window_id, &presenter, "down"));
        assert!(press_panel_key(&mut app, window_id, &presenter, "enter"));
        panel.read(&app, |panel, _| {
            assert!(panel.context_menu_position.is_none());
            assert_eq!(
                panel.rename_state.as_ref().map(|rs| rs.node_id.as_str()),
                Some("folder-a"),
                "Enter runs the highlighted menu entry"
            );
        });
    });
}

#[test]
fn delete_on_a_focused_session_row_asks_to_end_that_session() {
    App::test((), |mut app| async move {
        let session = SessionInfo {
            session_id: "delete-pty".into(),
            generation: 3,
            ..Default::default()
        };
        let session_key = session_row_key("delete-host", &session, None);
        let (window_id, panel, presenter) = keyboard_panel_fixture(
            &mut app,
            vec![server("delete-host", None, "Delete host", 0)],
            vec![
                crate::remote_server::session_inventory::RoutedDaemonSession {
                    host_id: Some("daemon-host-id".into()),
                    daemon_runtime: None,
                    session,
                    route: None,
                },
            ],
        );
        render_keyboard_panel(&mut app, window_id, &presenter);
        assert!(press_panel_key(&mut app, window_id, &presenter, "down"));
        panel.read(&app, |panel, _| {
            assert_eq!(
                panel.focused_row,
                Some(FocusedRow::Session(session_key.clone()))
            );
            assert!(panel.pending_end.is_none());
        });
        assert!(press_panel_key(&mut app, window_id, &presenter, "delete"));
        panel.read(&app, |panel, _| {
            let pending = panel
                .pending_end
                .as_ref()
                .expect("Delete asks for confirmation");
            assert_eq!(pending.pty_session_id, "delete-pty");
            assert_eq!(pending.pty_generation, 3);
        });

        // The confirmation answers to Escape and Enter like every modal.
        assert!(press_panel_key(&mut app, window_id, &presenter, "escape"));
        panel.read(&app, |panel, _| {
            assert!(panel.pending_end.is_none());
            assert!(
                !panel.sessions_error.contains_key("delete-host"),
                "Escape must not end the session"
            );
        });
        assert!(press_panel_key(&mut app, window_id, &presenter, "delete"));
        assert!(press_panel_key(&mut app, window_id, &presenter, "enter"));
        panel.read(&app, |panel, _| {
            assert!(panel.pending_end.is_none());
            // The fixture has no saved host, so a confirmed end reports that
            // instead of reaching a daemon.
            assert!(panel.sessions_error.contains_key("delete-host"));
        });
    });
}

// --- Test helpers -------------------------------------------------------

fn ts() -> NaiveDateTime {
    chrono::DateTime::from_timestamp(0, 0).unwrap().naive_utc()
}

fn folder(id: &str, parent_id: Option<&str>, name: &str, sort_order: i32) -> SshNode {
    SshNode {
        id: id.to_string(),
        parent_id: parent_id.map(|s| s.to_string()),
        kind: NodeKind::Folder,
        name: name.to_string(),
        sort_order,
        created_at: ts(),
        updated_at: ts(),
        is_collapsed: false,
    }
}

fn server(id: &str, parent_id: Option<&str>, name: &str, sort_order: i32) -> SshNode {
    SshNode {
        id: id.to_string(),
        parent_id: parent_id.map(|s| s.to_string()),
        kind: NodeKind::Server,
        name: name.to_string(),
        sort_order,
        created_at: ts(),
        updated_at: ts(),
        is_collapsed: false,
    }
}

#[cfg(unix)]
#[tokio::test]
async fn discover_tailscale_action_never_calls_blocking_factory() {
    use std::io::Write as _;
    use std::os::unix::fs::PermissionsExt as _;
    use std::sync::Mutex;
    use warp_ssh_manager::WorkspaceCommandFactory;

    struct RecordingCommandFactory {
        script: std::path::PathBuf,
        programs: Mutex<Vec<String>>,
    }

    impl WorkspaceCommandFactory for RecordingCommandFactory {
        fn async_command(&self, program: &str) -> command::r#async::Command {
            self.programs.lock().unwrap().push(program.to_string());
            let mut command = command::r#async::Command::new(&self.script);
            command.arg(program);
            command
        }

        fn blocking_command(&self, program: &str) -> command::blocking::Command {
            panic!("blocking command factory must not be called for {program}")
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("fake-command");
    let mut file = std::fs::File::create(&script).unwrap();
    file.write_all(b"#!/bin/sh\nprintf '%s\\n' \"$@\"\n")
        .unwrap();
    let mut permissions = file.metadata().unwrap().permissions();
    permissions.set_mode(0o700);
    std::fs::set_permissions(&script, permissions).unwrap();
    drop(file);
    let factory = Arc::new(RecordingCommandFactory {
        script,
        programs: Mutex::new(Vec::new()),
    });

    let output = tailscale_status_output(factory.clone()).await.unwrap();

    assert!(output.status.success());
    assert_eq!(factory.programs.lock().unwrap().as_slice(), ["tailscale"]);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "tailscale\nstatus\n--json\n"
    );
}

#[test]
fn invalid_import_port_is_rejected_without_fallback() {
    let candidate = SshConfigCandidate {
        alias: "example.com".to_string(),
        hostname: None,
        user: None,
        port: None,
        invalid_port: Some("70000".to_string()),
        identity_file: None,
    };

    assert_eq!(
        validate_candidate_endpoint(&candidate),
        Err(SshEndpointValidationError::InvalidPort)
    );
}

#[test]
fn missing_import_port_still_uses_the_explicit_default() {
    let candidate = SshConfigCandidate {
        alias: "example.com".to_string(),
        hostname: None,
        user: None,
        port: None,
        invalid_port: None,
        identity_file: None,
    };

    assert_eq!(validate_candidate_endpoint(&candidate).unwrap().port, 22);
}

// --- resolve_parent_for_new_node tests ----------------------------------------

#[test]
fn parent_deeply_nested_folder_selected_returns_immediate_parent() {
    // f1(root) → f2(child) → s1(grandchild server)
    let nodes = vec![
        folder("f1", None, "L0", 0),
        folder("f2", Some("f1"), "L1", 0),
        server("s1", Some("f2"), "srv", 0),
    ];
    // Select f2 → new node created under f2
    assert_eq!(
        resolve_parent_for_new_node(Some("f2"), &nodes),
        Some("f2".to_string())
    );
    // Select s1 → new node created under s1's parent (f2) (sibling semantics)
    assert_eq!(
        resolve_parent_for_new_node(Some("s1"), &nodes),
        Some("f2".to_string())
    );
}

#[test]
fn delete_confirmation_lists_all_descendant_hosts() {
    let nodes = vec![
        folder("f1", None, "Production", 0),
        server("s1", Some("f1"), "web", 0),
        folder("f2", Some("f1"), "Databases", 1),
        server("s2", Some("f2"), "db", 0),
        server("s3", None, "unrelated", 1),
    ];
    let credential_labels = HashMap::from([
        ("s1".to_string(), vec!["Deploy key (ops)".to_string()]),
        ("s3".to_string(), vec!["Unrelated key".to_string()]),
    ]);

    let impact = build_delete_impact(&nodes, "f1", &credential_labels).unwrap();

    assert_eq!(impact.node_name, "Production");
    assert_eq!(impact.node_kind, NodeKind::Folder);
    assert_eq!(impact.host_names, vec!["web", "db"]);
    assert_eq!(
        impact.credential_impacts,
        vec![DeleteCredentialImpact {
            host_name: "web".to_string(),
            credential_label: "Deploy key (ops)".to_string(),
        }]
    );
}

#[test]
fn delete_confirmation_lists_every_credential_impact_for_mixed_auth_hosts() {
    let nodes = vec![
        folder("f1", None, "Mixed", 0),
        server("s1", Some("f1"), "password", 0),
        server("s2", Some("f1"), "key", 1),
        server("s3", Some("f1"), "onekey", 2),
    ];
    let password_impacts = delete_credential_impacts(
        &DeleteHostExpectation {
            node_id: "s1".to_string(),
            auth_type: AuthType::Password,
            key_path: None,
            credential_id: None,
            secret_kinds: vec![SecretKind::Password, SecretKind::RootPassword],
        },
        &HashMap::new(),
    );
    let key_impacts = delete_credential_impacts(
        &DeleteHostExpectation {
            node_id: "s2".to_string(),
            auth_type: AuthType::Key,
            key_path: Some("/keys/id_ed25519".to_string()),
            credential_id: None,
            secret_kinds: vec![SecretKind::Passphrase],
        },
        &HashMap::new(),
    );
    let onekey_impacts = delete_credential_impacts(
        &DeleteHostExpectation {
            node_id: "s3".to_string(),
            auth_type: AuthType::OneKey,
            key_path: None,
            credential_id: Some("credential-1".to_string()),
            secret_kinds: Vec::new(),
        },
        &HashMap::from([("credential-1".to_string(), "Shared credential".to_string())]),
    );
    let credential_impacts = HashMap::from([
        ("s1".to_string(), password_impacts.clone()),
        ("s2".to_string(), key_impacts.clone()),
        ("s3".to_string(), onekey_impacts.clone()),
    ]);

    assert_eq!(
        password_impacts,
        vec![
            crate::t!("workspace-left-panel-ssh-manager-delete-credential-password"),
            crate::t!("workspace-left-panel-ssh-manager-delete-credential-root-password"),
        ]
    );
    assert_eq!(
        key_impacts,
        vec![
            crate::t!(
                "workspace-left-panel-ssh-manager-delete-credential-identity-file",
                path = "/keys/id_ed25519"
            ),
            crate::t!("workspace-left-panel-ssh-manager-delete-credential-passphrase"),
        ]
    );
    assert_eq!(
        onekey_impacts,
        vec![crate::t!(
            "workspace-left-panel-ssh-manager-delete-credential-onekey-assignment",
            label = "Shared credential"
        )]
    );

    let impact = build_delete_impact(&nodes, "f1", &credential_impacts).unwrap();

    assert_eq!(impact.host_names, vec!["password", "key", "onekey"]);
    assert_eq!(
        impact.credential_impacts,
        vec![
            DeleteCredentialImpact {
                host_name: "password".to_string(),
                credential_label: password_impacts[0].clone(),
            },
            DeleteCredentialImpact {
                host_name: "password".to_string(),
                credential_label: password_impacts[1].clone(),
            },
            DeleteCredentialImpact {
                host_name: "key".to_string(),
                credential_label: key_impacts[0].clone(),
            },
            DeleteCredentialImpact {
                host_name: "key".to_string(),
                credential_label: key_impacts[1].clone(),
            },
            DeleteCredentialImpact {
                host_name: "onekey".to_string(),
                credential_label: onekey_impacts[0].clone(),
            },
        ]
    );
}

#[test]
fn large_folder_delete_impact_keeps_every_host_and_credential_impact() {
    let mut nodes = vec![folder("f1", None, "Large fleet", 0)];
    let mut credential_impacts = HashMap::new();
    for index in 0..100 {
        let id = format!("s{index}");
        nodes.push(server(&id, Some("f1"), &format!("host-{index:03}"), index));
        if index % 2 == 0 {
            credential_impacts.insert(id, vec![format!("credential-{index:03}")]);
        }
    }

    let impact = build_delete_impact(&nodes, "f1", &credential_impacts).unwrap();

    assert_eq!(impact.host_names.len(), 100);
    assert_eq!(
        impact.host_names.first().map(String::as_str),
        Some("host-000")
    );
    assert_eq!(
        impact.host_names.last().map(String::as_str),
        Some("host-099")
    );
    assert_eq!(impact.credential_impacts.len(), 50);
}

// --- sort_for_display tests -----------------------------------------------

#[test]
fn sort_preserves_existing_folder_children_in_tree_order() {
    let nodes = vec![
        server("s2", Some("f2"), "db", 1),
        folder("f2", None, "Stage", 1),
        server("s1", Some("f1"), "web", 0),
        folder("f1", None, "Prod", 0),
    ];
    let depths = compute_depths(&nodes);
    let sorted = sort_for_display(nodes, &depths);
    let ids: Vec<&str> = sorted.iter().map(|n| n.id.as_str()).collect();

    assert_eq!(ids, &["f1", "s1", "f2", "s2"]);
    assert_eq!(depths["s1"], 1);
    assert_eq!(depths["s2"], 1);
}

#[test]
fn identical_pty_identities_on_two_daemons_have_distinct_row_state() {
    let session = remote_server::proto::SessionInfo {
        session_id: "pty-1".to_string(),
        generation: 7,
        ..Default::default()
    };
    let old_route = remote_server::transport::DaemonRuntimeRoute::new(
        "server-v1.0.28.sock".to_string(),
        "v1.0.28".to_string(),
    )
    .unwrap();
    let current_route = remote_server::transport::DaemonRuntimeRoute::new(
        "server-v1.0.29.sock".to_string(),
        "v1.0.29".to_string(),
    )
    .unwrap();

    assert_ne!(
        session_row_key("devhost", &session, Some(&old_route)),
        session_row_key("devhost", &session, Some(&current_route))
    );
}

#[test]
fn one_registry_node_keeps_every_connected_daemon_identity() {
    let grouped = connected_hosts_by_registry_node([
        (
            "node-dev".to_string(),
            HostId::new("daemon-current".to_string()),
        ),
        (
            "node-dev".to_string(),
            HostId::new("daemon-old".to_string()),
        ),
    ]);

    assert_eq!(
        grouped["node-dev"],
        vec!["daemon-current".to_string(), "daemon-old".to_string()]
    );
}

fn with_session_panel(
    test: impl FnOnce(&mut SshManagerPanel, &mut ViewContext<SshManagerPanel>) + 'static,
) {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        app.add_singleton_model(|_| SshTreeChangedNotifier::new());
        app.add_singleton_model(FavoritesStore::new_for_test);
        app.add_singleton_model(RemoteServerManager::new);
        let (_, panel) = app.add_window(WindowStyle::NotStealFocus, SshManagerPanel::new);
        panel.update(&mut app, |panel, ctx| {
            panel.set_nodes_for_test(vec![server("devhost", None, "Development", 0)], ctx);
            test(panel, ctx);
        });
    });
}

#[test]
fn inventory_refresh_preserves_control_views_and_mouse_state_but_uses_fresh_mux_metadata() {
    with_session_panel(|panel, ctx| {
        panel.sessions_expanded.insert("devhost".into());
        let mux = MultiplexerSessionInfo {
            target: "same-screen".into(),
            kind: MultiplexerKind::ByobuScreen as i32,
            attached_clients: 0,
            ..Default::default()
        };
        let key = multiplexer_row_key("devhost", &mux);
        let mut inventory = crate::remote_server::session_inventory::HostSessionInventory {
            multiplexers: remote_server::proto::MultiplexerSessionList {
                sessions: vec![mux],
                ..Default::default()
            },
            ..Default::default()
        };
        let generation = panel.begin_session_fetch("devhost").unwrap();
        panel.complete_session_fetch("devhost", generation, Ok(inventory.clone()), ctx);
        let mouse = panel.session_row_states[&key].clone();
        let views: std::collections::HashSet<_> = ctx
            .view_ids_for_window(ctx.window_id())
            .into_iter()
            .collect();
        inventory.multiplexers.sessions[0].attached_clients = 2;
        let generation = panel.begin_session_fetch("devhost").unwrap();
        panel.complete_session_fetch("devhost", generation, Ok(inventory), ctx);
        assert!(Arc::ptr_eq(&mouse, &panel.session_row_states[&key]));
        assert_eq!(
            views,
            ctx.view_ids_for_window(ctx.window_id())
                .into_iter()
                .collect::<std::collections::HashSet<_>>()
        );
        assert!(matches!(
            panel.session_row_action(&key),
            Some(SshManagerPanelAction::OpenMultiplexerSession {
                session,
                ..
            }) if session.attached_clients == 2
        ));
        panel.focused_row = Some(FocusedRow::Session(key));
        let generation = panel.begin_session_fetch("devhost").unwrap();
        panel.complete_session_fetch("devhost", generation, Err("timeout".into()), ctx);
        assert_eq!(panel.focused_row, Some(FocusedRow::Node("devhost".into())));
        assert_eq!(panel.focused_node_id().as_deref(), Some("devhost"));
        panel.handle_action(&SshManagerPanelAction::RefreshFocused, ctx);
        assert!(panel.sessions_expanded.contains("devhost"));
    });
}

#[test]
fn persistent_disclosures_refresh_after_disconnect_without_reopening_collapsed_hosts() {
    with_session_panel(|panel, _ctx| {
        panel.resilient_hosts.insert("devhost".to_string());
        panel
            .connected_host_ids
            .insert("devhost".to_string(), vec!["daemon-current".to_string()]);
        panel.auto_reveal_connected_sessions();
        assert!(panel.sessions_expanded.contains("devhost"));

        panel.connected_host_ids.clear();
        assert_eq!(panel.session_refresh_ids(), ["devhost"]);

        panel.sessions_expanded.remove("devhost");
        panel
            .connected_host_ids
            .insert("devhost".to_string(), vec!["daemon-current".to_string()]);
        panel.auto_reveal_connected_sessions();
        assert!(!panel.sessions_expanded.contains("devhost"));
        assert!(panel.session_refresh_ids().is_empty());
    });
}

#[test]
fn session_lifecycle_events_during_inventory_fetch_coalesce_into_one_followup() {
    with_session_panel(|panel, ctx| {
        let generation = panel.begin_session_fetch("devhost").unwrap();
        assert_eq!(panel.begin_session_fetch("devhost"), None);
        assert_eq!(panel.begin_session_fetch("devhost"), None);
        assert_eq!(panel.sessions_loading.len(), 1);
        assert!(panel.complete_session_fetch("devhost", generation, Ok(Default::default()), ctx));

        let next_generation = panel.begin_session_fetch("devhost").unwrap();
        let inventory = crate::remote_server::session_inventory::HostSessionInventory {
            sessions: vec![
                crate::remote_server::session_inventory::RoutedDaemonSession {
                    host_id: None,
                    daemon_runtime: None,
                    session: SessionInfo {
                        session_id: "newly-opened-session".to_string(),
                        ..Default::default()
                    },
                    route: None,
                },
            ],
            ..Default::default()
        };
        assert!(!panel.complete_session_fetch("devhost", next_generation, Ok(inventory), ctx));
        assert_eq!(
            panel.host_session_inventories["devhost"].sessions[0]
                .session
                .session_id,
            "newly-opened-session"
        );
        assert!(panel.sessions_loading.is_empty());
        assert!(panel.sessions_refresh_pending.is_empty());
    });
}

#[test]
fn changed_or_deleted_hosts_reject_old_inventory_results() {
    with_session_panel(|panel, ctx| {
        let old_generation = panel.begin_session_fetch("devhost").unwrap();
        panel.invalidate_session_inventory("devhost");
        assert_eq!(panel.begin_session_fetch("devhost"), None);
        assert!(panel.complete_session_fetch(
            "devhost",
            old_generation,
            Ok(Default::default()),
            ctx
        ));
        assert!(!panel.host_session_inventories.contains_key("devhost"));

        let changed_generation = panel.begin_session_fetch("devhost").unwrap();
        panel.set_nodes_for_test(Vec::new(), ctx);
        assert!(!panel.complete_session_fetch(
            "devhost",
            changed_generation,
            Err("old endpoint".to_string()),
            ctx
        ));
        assert!(!panel.sessions_error.contains_key("devhost"));
        assert!(panel.sessions_loading.is_empty());

        panel.set_nodes_for_test(vec![server("devhost", None, "Replacement", 0)], ctx);
        let replacement_generation = panel.begin_session_fetch("devhost").unwrap();
        assert!(!panel.complete_session_fetch(
            "devhost",
            changed_generation,
            Ok(Default::default()),
            ctx
        ));
        assert_eq!(
            panel.sessions_loading.get("devhost"),
            Some(&replacement_generation)
        );
        assert!(!panel.host_session_inventories.contains_key("devhost"));
        assert!(!panel.complete_session_fetch(
            "devhost",
            replacement_generation,
            Ok(Default::default()),
            ctx
        ));
        assert!(panel.host_session_inventories.contains_key("devhost"));
    });
}

#[test]
fn stale_daemon_adoption_cannot_resolve_a_different_inventory_row() {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        app.add_singleton_model(|_| SshTreeChangedNotifier::new());
        app.add_singleton_model(FavoritesStore::new_for_test);
        app.add_singleton_model(RemoteServerManager::new);
        app.add_singleton_model(|_| ToastStack);
        app.update(init);
        let route = remote_server::transport::DaemonRuntimeRoute::new(
            "server-v1.0.28.sock".to_string(),
            "v1.0.28".to_string(),
        )
        .unwrap();
        let (_, panel) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let mut panel = SshManagerPanel::new(ctx);
            panel.host_session_inventories.insert(
                "missing-database-host".to_string(),
                crate::remote_server::session_inventory::HostSessionInventory {
                    sessions: vec![
                        crate::remote_server::session_inventory::RoutedDaemonSession {
                            session: SessionInfo {
                                session_id: "pty-1".into(),
                                generation: 7,
                                ..Default::default()
                            },
                            route: Some(route.clone()),
                            host_id: Some("stable-host".into()),
                            daemon_runtime: Some(route.clone()),
                        },
                    ],
                    ..Default::default()
                },
            );
            panel
        });
        panel.update(&mut app, |panel, ctx| {
            for (host, id, generation, requested_route) in [
                ("other-host", "pty-1", 7, Some(route.clone())),
                ("missing-database-host", "other-pty", 7, Some(route.clone())),
                ("missing-database-host", "pty-1", 8, Some(route.clone())),
                ("missing-database-host", "pty-1", 7, None),
            ] {
                panel.on_adopt_session(host.into(), id.into(), generation, requested_route, ctx);
                assert!(
                    panel.sessions_error.is_empty(),
                    "stale actions must not resolve another row"
                );
            }
            panel.on_adopt_session(
                "missing-database-host".into(),
                "pty-1".into(),
                7,
                Some(route),
                ctx,
            );
            // Only the matching inventory row reaches database host resolution.
            assert!(panel.sessions_error.contains_key("missing-database-host"));
        });
    });
}

#[test]
fn stale_session_row_click_is_reported_and_the_reloaded_row_opens() {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        app.add_singleton_model(|_| SshTreeChangedNotifier::new());
        app.add_singleton_model(FavoritesStore::new_for_test);
        app.add_singleton_model(RemoteServerManager::new);
        app.add_singleton_model(|_| ToastStack);
        let toasts = Arc::new(std::sync::Mutex::new(Vec::new()));
        let observed = toasts.clone();
        app.update(|ctx| {
            ctx.subscribe_to_model(&ToastStack::handle(ctx), move |_, event, _| {
                if let crate::workspace::ToastStackEvent::AddEphemeralToast { window_id, toast } =
                    event
                {
                    observed
                        .lock()
                        .unwrap()
                        .push((*window_id, toast.main_text_for_test().to_owned()));
                }
            });
        });
        let listed = |generation| crate::remote_server::session_inventory::HostSessionInventory {
            sessions: vec![RoutedDaemonSession {
                host_id: None,
                daemon_runtime: None,
                session: SessionInfo {
                    session_id: "pty-restarted".into(),
                    generation,
                    ..Default::default()
                },
                route: None,
            }],
            ..Default::default()
        };
        let rendered_key = session_row_key("devhost", &listed(7).sessions[0].session, None);
        let reloaded_key = session_row_key("devhost", &listed(8).sessions[0].session, None);
        let (window_id, panel) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let mut panel = SshManagerPanel::new(ctx);
            panel.set_nodes_for_test(vec![server("devhost", None, "Development", 0)], ctx);
            panel.sessions_expanded.insert("devhost".into());
            let generation = panel.begin_session_fetch("devhost").unwrap();
            panel.complete_session_fetch("devhost", generation, Ok(listed(7)), ctx);
            panel
        });

        panel.update(&mut app, |panel, ctx| {
            // The daemon restarted and the list changed before the click on
            // the row rendered for the old generation arrived.
            let generation = panel.begin_session_fetch("devhost").unwrap();
            panel.complete_session_fetch("devhost", generation, Ok(listed(8)), ctx);
            panel.handle_action(&SshManagerPanelAction::OpenSessionRow(rendered_key), ctx);
            panel.on_adopt_session("devhost".into(), "pty-restarted".into(), 7, None, ctx);
            assert!(
                panel.sessions_error.is_empty(),
                "a stale row must not open any session"
            );
        });
        {
            let toasts = toasts.lock().unwrap();
            assert_eq!(toasts.len(), 2, "every stale click is answered");
            assert!(toasts
                .iter()
                .all(|(toast_window, _)| *toast_window == window_id));
        }

        panel.update(&mut app, |panel, ctx| {
            panel.handle_action(&SshManagerPanelAction::OpenSessionRow(reloaded_key), ctx);
            // Without a saved database host, reaching host resolution proves
            // that the reloaded row opens its session again.
            assert!(panel.sessions_error.contains_key("devhost"));
        });
        assert_eq!(toasts.lock().unwrap().len(), 2);
    });
}

#[test]
fn empty_titles_use_known_cwd_and_retain_the_full_path() {
    crate::i18n::init(Some("en"));
    for title in ["", "  "] {
        let session = SessionInfo {
            session_id: "12345678-abcdef".to_string(),
            title: title.to_string(),
            cwd: "/srv/project/".to_string(),
            ..Default::default()
        };
        let identity = daemon_session_identity("devhost", &session);
        assert_eq!(identity.short, "devhost · project");
        assert_eq!(identity.full, "devhost · /srv/project/");
    }
}

#[test]
fn unknown_cwd_keeps_the_session_id_out_of_the_visible_title() {
    crate::i18n::init(Some("en"));
    for cwd in ["", "  "] {
        let session = SessionInfo {
            session_id: "12345678-abcdef".to_string(),
            cwd: cwd.to_string(),
            ..Default::default()
        };
        let identity = daemon_session_identity("devhost", &session);
        assert_eq!(identity.short, "devhost · Terminal");
        assert_eq!(
            identity.full,
            "devhost · Terminal\nSession ID: \u{2068}12345678-abcdef\u{2069}"
        );
    }
}

#[test]
fn connections_row_uses_pane_identity_for_locally_open_session() {
    crate::i18n::init(Some("en"));
    let session = SessionInfo {
        session_id: "12345678-abcdef".to_string(),
        title: "Codex · release checks".to_string(),
        cwd: "/srv/launch-directory".to_string(),
        last_attached_epoch_millis: 1_000,
        ..Default::default()
    };
    let pane = LocalSessionPane {
        title: "devhost · api".to_string(),
        tooltip: "devhost · /srv/services/api".to_string(),
    };

    let open_here = daemon_session_row("devhost", &session, Some(&pane), 7_200_000);
    assert_eq!(open_here.identity.short, "devhost · api");
    assert_eq!(
        open_here.identity.full,
        "devhost · /srv/services/api\nOpen in this window"
    );
    assert_eq!(open_here.metadata, None);
    assert!(open_here.open_here);

    let untitled_pane = LocalSessionPane {
        title: " ".to_string(),
        tooltip: String::new(),
    };
    let untitled = daemon_session_row("devhost", &session, Some(&untitled_pane), 7_200_000);
    assert_eq!(untitled.identity.short, "Codex · release checks");
    assert!(untitled.open_here);

    let elsewhere = daemon_session_row("devhost", &session, None, 7_200_000);
    assert_eq!(elsewhere.identity.short, "Codex · release checks");
    // This daemon reports no detach time, so its attach-based end is named.
    assert_eq!(
        elsewhere.metadata.as_deref(),
        Some(
            "\u{2068}last opened 1 hour ago\u{2069} · \
             \u{2068}ends in \u{2068}22\u{2069} hours unless attached\u{2069}"
        )
    );
    assert!(!elsewhere.open_here);
}

#[test]
fn detached_session_row_uses_daemon_live_cwd_and_foreground_command() {
    crate::i18n::init(Some("en"));
    let now = 30 * 86_400_000;
    let mut session = SessionInfo {
        session_id: "12345678-abcdef".to_string(),
        cwd: "/srv/launch-directory".to_string(),
        last_attached_epoch_millis: now - 3 * 3_600_000,
        live: Some(remote_server::proto::SessionLiveMetadata {
            cwd: "/srv/projects/api".to_string(),
            foreground_command: "claude".to_string(),
        }),
        ..Default::default()
    };

    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(row.identity.short, "devhost · api");
    assert_eq!(row.identity.full, "devhost · /srv/projects/api");
    assert_eq!(
        row.metadata.as_deref(),
        Some(
            "\u{2068}claude\u{2069} · \u{2068}\u{2068}last opened \u{2068}3\u{2069} hours ago\u{2069} · \
             \u{2068}ends in \u{2068}21\u{2069} hours unless attached\u{2069}\u{2069}"
        )
    );

    // An agent title already names the foreground program.
    session.title = "Claude · release checks".to_string();
    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(row.identity.short, "Claude · release checks");
    assert_eq!(
        row.metadata.as_deref(),
        Some(
            "\u{2068}last opened \u{2068}3\u{2069} hours ago\u{2069} · \
             \u{2068}ends in \u{2068}21\u{2069} hours unless attached\u{2069}"
        )
    );

    // A never-attached session still shows its command in the metadata line.
    session.title.clear();
    session.last_attached_epoch_millis = 0;
    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(row.metadata.as_deref(), Some("claude"));
}

#[test]
fn old_daemon_without_live_metadata_falls_back_honestly() {
    crate::i18n::init(Some("en"));
    let mut session = SessionInfo {
        session_id: "12345678-abcdef".to_string(),
        cwd: "/srv/launch-directory".to_string(),
        ..Default::default()
    };

    // An old daemon reports only the directory the session was opened in.
    let row = daemon_session_row("devhost", &session, None, 0);
    assert_eq!(row.identity.short, "devhost · launch-directory");
    assert_eq!(row.metadata, None);

    // An unreadable live directory keeps that launch directory.
    session.live = Some(remote_server::proto::SessionLiveMetadata::default());
    let row = daemon_session_row("devhost", &session, None, 0);
    assert_eq!(row.identity.short, "devhost · launch-directory");
    assert_eq!(row.metadata, None);

    // Without any directory the row says so instead of inventing one.
    session.cwd.clear();
    let row = daemon_session_row("devhost", &session, None, 0);
    assert_eq!(row.identity.short, "devhost · Terminal");
    assert!(!row.identity.short.contains("12345678"));
}

#[test]
fn detached_session_row_reports_detach_time_and_expiry() {
    crate::i18n::init(Some("en"));
    let now = 30 * 86_400_000;
    let mut session = SessionInfo {
        session_id: "12345678-abcdef".to_string(),
        cwd: "/srv/projects/api".to_string(),
        // Attached for days before the drop; the line never counts from here.
        last_attached_epoch_millis: now - 5 * 86_400_000,
        retention: Some(SessionRetention {
            detached_since_epoch_millis: now - 2 * 3_600_000,
            expires_at_epoch_millis: now + 22 * 3_600_000,
            ..Default::default()
        }),
        ..Default::default()
    };

    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(
        row.metadata.as_deref(),
        Some(
            "\u{2068}detached for \u{2068}2\u{2069} hours\u{2069} · \
             \u{2068}ends in \u{2068}22\u{2069} hours\u{2069}"
        )
    );

    // A running agent keeps its session; the agent title names the program.
    session.title = "Claude · api".to_string();
    session.retention = Some(SessionRetention {
        detached_since_epoch_millis: now - 3 * 86_400_000,
        keep_reason: SessionKeepReason::AgentRunning.into(),
        ..Default::default()
    });
    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(
        row.metadata.as_deref(),
        Some(
            "\u{2068}detached for \u{2068}3\u{2069} days\u{2069} · \
             \u{2068}kept while the agent runs\u{2069}"
        )
    );

    // Past its deadline the next sweep ends it; an unreadable foreground
    // keeps it because it might be an agent.
    session.title.clear();
    session.retention = Some(SessionRetention {
        detached_since_epoch_millis: now - 25 * 3_600_000,
        expires_at_epoch_millis: now - 3_600_000,
        ..Default::default()
    });
    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(
        row.metadata.as_deref(),
        Some("\u{2068}detached for 1 day\u{2069} · \u{2068}ends shortly\u{2069}")
    );
    session.retention = Some(SessionRetention {
        detached_since_epoch_millis: now - 30 * 60_000,
        keep_reason: SessionKeepReason::ForegroundUnknown.into(),
        ..Default::default()
    });
    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(
        row.metadata.as_deref(),
        Some(
            "\u{2068}detached for \u{2068}30\u{2069} minutes\u{2069} · \
             \u{2068}kept, program unknown\u{2069}"
        )
    );

    // A session another client still holds keeps its last-opened time.
    session.retention = Some(SessionRetention::default());
    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(
        row.metadata.as_deref(),
        Some("last opened \u{2068}5\u{2069} days ago")
    );
}

#[test]
fn older_daemon_row_names_its_attach_based_end() {
    crate::i18n::init(Some("en"));
    let now = 30 * 86_400_000;
    // A daemon before session-detach-retention-v1 ends an unattached session
    // 24 h after its last attach (#510).
    let mut session = SessionInfo {
        session_id: "12345678-abcdef".to_string(),
        cwd: "/srv/projects/api".to_string(),
        last_attached_epoch_millis: now - 23 * 3_600_000 - 30 * 60_000,
        ..Default::default()
    };
    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(
        row.metadata.as_deref(),
        Some(
            "\u{2068}last opened \u{2068}23\u{2069} hours ago\u{2069} · \
             \u{2068}ends in \u{2068}30\u{2069} minutes unless attached\u{2069}"
        )
    );

    session.last_attached_epoch_millis = now - 25 * 3_600_000;
    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(
        row.metadata.as_deref(),
        Some(
            "\u{2068}last opened 1 day ago\u{2069} · \
             \u{2068}ends shortly unless attached\u{2069}"
        )
    );

    // Older daemons never ended managed sessions by age either.
    session.managed = Some(remote_server::proto::ManagedSessionInfo::default());
    let row = daemon_session_row("devhost", &session, None, now);
    assert_eq!(row.metadata.as_deref(), Some("last opened 1 day ago"));
}

#[test]
fn sessions_open_here_come_first_and_the_rest_follow_by_most_recent_attach() {
    let routed = |id: &str, last_attached_epoch_millis: u64| RoutedDaemonSession {
        session: SessionInfo {
            session_id: id.to_string(),
            generation: 1,
            last_attached_epoch_millis,
            ..Default::default()
        },
        route: None,
        host_id: None,
        daemon_runtime: None,
    };
    let sessions = vec![
        routed("never-attached", 0),
        routed("older", 1_000),
        routed("open-beta", 0),
        routed("newer", 5_000),
        routed("open-alpha", 9_000),
    ];
    let pane = |title: &str| LocalSessionPane {
        title: title.to_string(),
        tooltip: title.to_string(),
    };
    let local = HashMap::from([
        (
            session_row_key("devhost", &sessions[2].session, None),
            pane("devhost · beta"),
        ),
        (
            session_row_key("devhost", &sessions[4].session, None),
            pane("devhost · Alpha"),
        ),
    ]);

    let order: Vec<&str> = ordered_daemon_sessions("devhost", &sessions, &local)
        .into_iter()
        .map(|(_, routed)| routed.session.session_id.as_str())
        .collect();

    assert_eq!(
        order,
        [
            "open-alpha",
            "open-beta",
            "newer",
            "older",
            "never-attached"
        ]
    );
}

#[test]
fn last_opened_time_is_reported_in_coarse_honest_steps() {
    crate::i18n::init(Some("en"));
    let now = 30 * 86_400_000;
    assert_eq!(last_opened_label(0, now), None);
    assert_eq!(
        last_opened_label(now - 59_000, now).as_deref(),
        Some("last opened just now")
    );
    assert_eq!(
        last_opened_label(now - 60_000, now).as_deref(),
        Some("last opened 1 minute ago")
    );
    assert_eq!(
        last_opened_label(now - 59 * 60_000, now).as_deref(),
        Some("last opened \u{2068}59\u{2069} minutes ago")
    );
    assert_eq!(
        last_opened_label(now - 3 * 3_600_000, now).as_deref(),
        Some("last opened \u{2068}3\u{2069} hours ago")
    );
    assert_eq!(
        last_opened_label(now - 2 * 86_400_000, now).as_deref(),
        Some("last opened \u{2068}2\u{2069} days ago")
    );
    // A daemon clock ahead of the client never yields a future time.
    assert_eq!(
        last_opened_label(now + 60_000, now).as_deref(),
        Some("last opened just now")
    );
}

#[test]
fn inventory_rows_resolve_the_exact_daemon_pty_claim_identity() {
    let runtime = remote_server::transport::DaemonRuntimeRoute::new(
        "server-v1.0.29.sock".to_string(),
        "v1.0.29".to_string(),
    )
    .unwrap();
    let routed = RoutedDaemonSession {
        session: SessionInfo {
            session_id: "pty-1".to_string(),
            generation: 7,
            ..Default::default()
        },
        route: None,
        host_id: Some("daemon-a".to_string()),
        daemon_runtime: Some(runtime),
    };

    assert_eq!(
        daemon_pty_identity(&routed),
        Some(DaemonPtyIdentity {
            daemon_host_id: "daemon-a".to_string(),
            runtime_filename: "server-v1.0.29.sock".to_string(),
            server_version: "v1.0.29".to_string(),
            pty_session_id: "pty-1".to_string(),
            pty_generation: 7,
        })
    );
    // Without the authenticated handshake identity no claim can match.
    for host_id in [None, Some(String::new())] {
        assert_eq!(
            daemon_pty_identity(&RoutedDaemonSession {
                host_id,
                ..routed.clone()
            }),
            None
        );
    }
}

#[test]
fn connections_row_marks_locally_open_session() {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        app.add_singleton_model(|_| SshTreeChangedNotifier::new());
        app.add_singleton_model(FavoritesStore::new_for_test);
        app.add_singleton_model(RemoteServerManager::new);

        // The daemon happens to list the session open here last.
        let sessions = [
            SessionInfo {
                session_id: "detached-pty".into(),
                cwd: "/srv/worker".into(),
                last_attached_epoch_millis: 1,
                generation: 1,
                ..Default::default()
            },
            SessionInfo {
                session_id: "open-pty".into(),
                generation: 2,
                ..Default::default()
            },
        ];
        let keys: Vec<String> = sessions
            .iter()
            .map(|session| session_row_key("fixture-host", session, None))
            .collect();
        let open_key = keys[1].clone();
        let (window_id, panel) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let mut panel = SshManagerPanel::new(ctx);
            panel.set_nodes_for_test(vec![server("fixture-host", None, "build-node", 0)], ctx);
            panel.resilient_hosts.insert("fixture-host".into());
            panel.sessions_expanded.insert("fixture-host".into());
            let generation = panel.begin_session_fetch("fixture-host").unwrap();
            panel.complete_session_fetch(
                "fixture-host",
                generation,
                Ok(
                    crate::remote_server::session_inventory::HostSessionInventory {
                        sessions: sessions
                            .into_iter()
                            .map(|session| RoutedDaemonSession {
                                session,
                                route: None,
                                host_id: None,
                                daemon_runtime: None,
                            })
                            .collect(),
                        ..Default::default()
                    },
                ),
                ctx,
            );
            // The claim projection needs a live terminal; supply its result.
            panel.local_session_panes.insert(
                open_key.clone(),
                LocalSessionPane {
                    title: "build-node · api".into(),
                    tooltip: "build-node · /srv/api".into(),
                },
            );
            panel.sync_session_open_actions("fixture-host", ctx);
            panel
        });
        let presenter = Rc::new(RefCell::new(Presenter::new(window_id)));
        let invalidation = WindowInvalidation {
            updated: app.read(|ctx| ctx.view_ids_for_window(window_id).into_iter().collect()),
            ..Default::default()
        };
        app.update(|ctx| {
            presenter.borrow_mut().invalidate(invalidation, ctx);
            presenter
                .borrow_mut()
                .build_scene(vec2f(320.0, 800.0), 1.0, None, ctx);
        });
        let position = |key: &str, part: &str| {
            presenter
                .borrow()
                .position_cache()
                .get_position(&format!("ssh-manager-session:{key}:{part}"))
        };
        let open_title = position(&keys[1], "title").expect("open-here title");
        let detached_title = position(&keys[0], "title").expect("detached title");
        assert!(
            open_title.max_y() <= detached_title.min_y(),
            "the session open here is listed first"
        );
        assert!(
            (open_title.min_x() - detached_title.min_x()).abs() < 0.5,
            "marked and unmarked rows share one text axis"
        );
        let mark = position(&keys[1], "open-here").expect("open-here mark");
        let open_row = position(&keys[1], "row").expect("open-here row");
        assert!(
            mark.min_x() >= open_row.min_x()
                && mark.max_x() <= open_title.min_x() + 0.5
                && mark.min_y() >= open_row.min_y()
                && mark.max_y() <= open_row.max_y(),
            "the mark sits in its own row, before the title"
        );
        assert!(position(&keys[0], "open-here").is_none());
        assert!(position(&keys[1], "metadata").is_none());
        assert!(
            position(&keys[0], "metadata").is_some(),
            "a session not open here keeps its metadata line"
        );

        panel.read(&app, |panel, _| {
            let order: Vec<FocusedRow> = panel
                .session_navigation_rows("fixture-host")
                .into_iter()
                .map(|(row, _)| row)
                .collect();
            assert_eq!(
                order,
                vec![
                    FocusedRow::Session(keys[1].clone()),
                    FocusedRow::Session(keys[0].clone())
                ],
                "keyboard order must follow the visible order"
            );
            assert!(panel.session_open_actions[&keys[1]].0);
            assert!(!panel.session_open_actions[&keys[0]].0);
        });
    });
}

#[test]
fn normalized_agent_titles_are_preserved_with_known_cwd_in_the_tooltip() {
    crate::i18n::init(Some("en"));
    let mut session = SessionInfo {
        title: "Codex · zaplex".to_string(),
        ..Default::default()
    };
    let identity = daemon_session_identity("devhost", &session);
    assert_eq!(identity.short, "Codex · zaplex");
    assert_eq!(identity.full, "Codex · zaplex");
    session.cwd = "/srv/project".to_string();
    let identity = daemon_session_identity("devhost", &session);
    assert_eq!(identity.short, "Codex · zaplex");
    assert_eq!(identity.full, "Codex · zaplex\ndevhost · /srv/project");
}

#[test]
fn multiplexer_kind_selects_only_non_destructive_attach_modes() {
    assert_eq!(
        multiplexer_attach_mode(MultiplexerKind::Tmux as i32, 0),
        Some(MultiplexerAttachMode::Tmux)
    );
    assert_eq!(
        multiplexer_attach_mode(MultiplexerKind::ByobuTmux as i32, 2),
        Some(MultiplexerAttachMode::Tmux)
    );
    assert_eq!(
        multiplexer_attach_mode(MultiplexerKind::ByobuScreen as i32, 0),
        Some(MultiplexerAttachMode::ScreenDetached)
    );
    assert_eq!(
        multiplexer_attach_mode(MultiplexerKind::ByobuScreen as i32, 1),
        Some(MultiplexerAttachMode::ScreenAttached)
    );
    assert_eq!(
        multiplexer_attach_mode(MultiplexerKind::Unspecified as i32, 0),
        None
    );
}

#[test]
fn multiplexer_connection_resolves_onekey_to_effective_ssh_auth() {
    let mut conn = diesel::sqlite::SqliteConnection::establish(":memory:").unwrap();
    conn.run_pending_migrations(persistence::MIGRATIONS)
        .unwrap();
    let credential = SshRepository::create_onekey_credential(
        &mut conn,
        "shared-key",
        "deploy",
        OneKeyCredentialKind::Key,
        Some("/home/deploy/.ssh/id_ed25519"),
    )
    .unwrap();
    let mut info = SshServerInfo::new_default(String::new());
    info.host = "edge.example.com".into();
    info.auth_type = AuthType::OneKey;
    info.username = "ignored-local-user".into();
    info.credential_id = Some(credential.id);
    let node = SshRepository::create_server(&mut conn, None, "edge", &info).unwrap();

    let resolved = resolve_server_for_node(&mut conn, &node.id)
        .unwrap()
        .unwrap();

    assert_eq!(resolved.username, "deploy");
    assert_eq!(resolved.auth_type, AuthType::Key);
    assert_eq!(
        resolved.key_path.as_deref(),
        Some("/home/deploy/.ssh/id_ed25519")
    );
}

#[test]
fn tailscale_import_rolls_back_earlier_hosts_when_a_later_host_fails() {
    use diesel::connection::SimpleConnection;
    let mut conn = diesel::sqlite::SqliteConnection::establish(":memory:").unwrap();
    conn.run_pending_migrations(persistence::MIGRATIONS)
        .unwrap();
    conn.batch_execute(
        "CREATE TRIGGER reject_second_discovered_host BEFORE INSERT ON ssh_servers
         WHEN NEW.host = 'second.example' BEGIN SELECT RAISE(ABORT, 'fixture failure'); END;",
    )
    .unwrap();
    let candidates = ["first.example", "second.example"].map(|host| TailscaleHost {
        hostname: host.to_string(),
        dns_name: host.to_string(),
        os: "linux".to_string(),
        online: true,
        ipv4: String::new(),
    });
    assert!(import_tailscale_hosts(&mut conn, None, &candidates).is_err());
    assert!(SshRepository::list_nodes(&mut conn).unwrap().is_empty());
    conn.batch_execute("DROP TRIGGER reject_second_discovered_host;")
        .unwrap();
    assert_eq!(
        import_tailscale_hosts(&mut conn, None, &candidates).unwrap(),
        2
    );
    assert_eq!(
        import_tailscale_hosts(&mut conn, None, &candidates).unwrap(),
        0
    );
    assert_eq!(SshRepository::list_nodes(&mut conn).unwrap().len(), 2);
}

#[test]
fn session_setup_recovery_remains_expanded_until_connection_refreshes_inventory() {
    with_session_panel(|panel, ctx| {
        let id = "fixture-recovery";
        panel.set_nodes_for_test(vec![server(id, None, "Remote", 0)], ctx);
        panel.resilient_hosts.insert(id.to_string());
        let generation = panel.begin_session_fetch(id).unwrap();
        panel.complete_session_fetch(
            id,
            generation,
            Err(crate::t!(
                "workspace-left-panel-ssh-manager-sessions-needs-install"
            )),
            ctx,
        );
        assert!(panel.session_recovery_actions.contains_key(id));
        panel.handle_action(
            &SshManagerPanelAction::ConnectForSessions(id.to_string()),
            ctx,
        );
        assert_eq!(panel.session_refresh_ids(), [id]);
        let generation = panel.begin_session_fetch(id).unwrap();
        panel.complete_session_fetch(id, generation, Ok(Default::default()), ctx);
        assert!(!panel.sessions_error.contains_key(id));
        assert!(panel.host_session_inventories.contains_key(id));
    });
}

fn render_panel_scene(
    app: &mut App,
    presenter: &Rc<RefCell<Presenter>>,
    window_id: WindowId,
    size: Vector2F,
) -> Rc<Scene> {
    app.update(|ctx| {
        presenter.borrow_mut().invalidate(
            WindowInvalidation {
                updated: ctx.view_ids_for_window(window_id).into_iter().collect(),
                ..Default::default()
            },
            ctx,
        );
        presenter.borrow_mut().build_scene(size, 1.0, None, ctx)
    })
}

#[test]
fn clicking_host_and_folder_rows_never_leaves_a_name_tooltip() {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        app.add_singleton_model(|_| SshTreeChangedNotifier::new());
        app.add_singleton_model(FavoritesStore::new_for_test);
        app.add_singleton_model(RemoteServerManager::new);
        let (window_id, panel) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let mut panel = SshManagerPanel::new(ctx);
            panel.set_nodes_for_test(
                vec![
                    server("top", None, "Top", 0),
                    folder("folder", None, "Folder", 1),
                    server("host", Some("folder"), "Host", 0),
                ],
                ctx,
            );
            panel
        });
        let presenter = Rc::new(RefCell::new(Presenter::new(window_id)));
        let size = vec2f(320.0, 500.0);
        let tooltip_background =
            app.read(|ctx| ElementFill::from(Appearance::as_ref(ctx).theme().tooltip_background()));
        let tooltips = |scene: &Scene| -> Vec<RectF> {
            scene
                .layers()
                .flat_map(|layer| &layer.rects)
                .filter(|rect| rect.background == tooltip_background)
                .map(|rect| rect.bounds)
                .collect()
        };
        let move_to = |app: &mut App, position: Vector2F| {
            app.update(|ctx| {
                ctx.simulate_window_event(
                    Event::MouseMoved {
                        position,
                        cmd: false,
                        shift: false,
                        is_synthetic: false,
                    },
                    window_id,
                    presenter.clone(),
                );
            });
        };
        let away = vec2f(160.0, 480.0);
        let baseline = tooltips(&*render_panel_scene(&mut app, &presenter, window_id, size));
        for id in ["host", "folder"] {
            let title = presenter
                .borrow()
                .position_cache()
                .get_position(&format!("ssh-manager-node:{id}:title"))
                .expect("the row title must be laid out");
            for event in [
                Event::LeftMouseDown {
                    position: title.center(),
                    modifiers: Default::default(),
                    click_count: 1,
                    is_first_mouse: false,
                },
                Event::LeftMouseUp {
                    position: title.center(),
                    modifiers: Default::default(),
                },
            ] {
                app.update(|ctx| {
                    ctx.simulate_window_event(event, window_id, presenter.clone());
                });
            }
            panel.read(&app, |panel, _| {
                assert!(panel.keyboard_focused);
                assert_eq!(panel.focused_row, Some(FocusedRow::Node(id.into())));
            });
            move_to(&mut app, away);
            assert_eq!(
                tooltips(&*render_panel_scene(&mut app, &presenter, window_id, size)),
                baseline,
                "a clicked and focused {id} row must not keep a name tooltip"
            );

            move_to(&mut app, title.center());
            let hovered = tooltips(&*render_panel_scene(&mut app, &presenter, window_id, size));
            let added: Vec<_> = hovered
                .iter()
                .filter(|bounds| !baseline.contains(bounds))
                .collect();
            assert_eq!(added.len(), 1, "hovering the {id} label shows its name");
            assert!(
                added[0].max_y() <= title.min_y() + 0.5,
                "the {id} name tooltip must sit above the label, not over the list"
            );
            move_to(&mut app, away);
            render_panel_scene(&mut app, &presenter, window_id, size);
        }
    });
}

fn session_endpoint(host: &str) -> SessionEndpoint {
    SessionEndpoint {
        host: host.to_string(),
        port: 22,
        username: "dev".to_string(),
        auth_type: AuthType::Key,
        key_path: Some("~/.ssh/id_ed25519".to_string()),
        session_resilience: SessionResilience::PersistOnly,
    }
}

fn single_session_inventory(
    session_id: &str,
) -> crate::remote_server::session_inventory::HostSessionInventory {
    crate::remote_server::session_inventory::HostSessionInventory {
        sessions: vec![RoutedDaemonSession {
            host_id: None,
            daemon_runtime: None,
            session: SessionInfo {
                session_id: session_id.to_string(),
                ..Default::default()
            },
            route: None,
        }],
        ..Default::default()
    }
}

#[test]
fn tree_changes_keep_inventories_of_hosts_whose_endpoint_did_not_change() {
    with_session_panel(|panel, ctx| {
        let mut nodes = vec![
            folder("folder", None, "Folder", 0),
            server("in-folder", Some("folder"), "A", 0),
            server("other", None, "B", 1),
        ];
        let endpoints = HashMap::from([
            ("in-folder".to_string(), session_endpoint("a.example")),
            ("other".to_string(), session_endpoint("b.example")),
        ]);
        let resilient: std::collections::HashSet<String> = endpoints.keys().cloned().collect();
        panel.apply_tree(nodes.clone(), endpoints.clone(), resilient.clone(), ctx);
        for id in ["in-folder", "other"] {
            panel.sessions_expanded.insert(id.to_string());
            let token = panel.begin_session_fetch(id).unwrap();
            panel.complete_session_fetch(
                id,
                token,
                Ok(single_session_inventory(&format!("{id}-pty"))),
                ctx,
            );
        }
        let kept_key = session_row_key(
            "in-folder",
            &single_session_inventory("in-folder-pty").sessions[0].session,
            None,
        );
        let kept_state = panel.session_row_states[&kept_key].clone();

        // Collapsing the folder and renaming a host change no endpoint.
        nodes[0].is_collapsed = true;
        nodes[2].name = "Renamed".to_string();
        panel.apply_tree(nodes.clone(), endpoints.clone(), resilient.clone(), ctx);
        for id in ["in-folder", "other"] {
            assert_eq!(
                panel.host_session_inventories[id].sessions[0]
                    .session
                    .session_id,
                format!("{id}-pty"),
                "a tree change must keep the inventory of {id}"
            );
        }
        assert!(Arc::ptr_eq(
            &kept_state,
            &panel.session_row_states[&kept_key]
        ));
        assert!(
            panel
                .sessions_to_fetch_after_tree_change(&Default::default())
                .is_empty(),
            "listed hosts with unchanged endpoints are not fetched again"
        );

        // A changed endpoint drops only that host's listing and fetches it again.
        let mut moved = endpoints;
        moved.insert("other".to_string(), session_endpoint("c.example"));
        panel.apply_tree(nodes, moved, resilient, ctx);
        assert!(!panel.host_session_inventories.contains_key("other"));
        assert_eq!(
            panel.host_session_inventories["in-folder"].sessions[0]
                .session
                .session_id,
            "in-folder-pty"
        );
        assert!(Arc::ptr_eq(
            &kept_state,
            &panel.session_row_states[&kept_key]
        ));
        let changed = std::collections::HashSet::from(["other".to_string()]);
        assert_eq!(
            panel.sessions_to_fetch_after_tree_change(&changed),
            ["other"]
        );
    });
}

#[test]
fn endpoint_change_during_a_fetch_discards_only_that_hosts_result() {
    with_session_panel(|panel, ctx| {
        let nodes = vec![server("a", None, "A", 0), server("b", None, "B", 1)];
        let endpoints = HashMap::from([
            ("a".to_string(), session_endpoint("a.example")),
            ("b".to_string(), session_endpoint("b.example")),
        ]);
        let resilient: std::collections::HashSet<String> = endpoints.keys().cloned().collect();
        panel.apply_tree(nodes.clone(), endpoints.clone(), resilient.clone(), ctx);
        let token_a = panel.begin_session_fetch("a").unwrap();
        let token_b = panel.begin_session_fetch("b").unwrap();

        let mut moved = endpoints;
        moved.insert("b".to_string(), session_endpoint("moved.example"));
        panel.apply_tree(nodes, moved, resilient, ctx);

        panel.complete_session_fetch("a", token_a, Ok(single_session_inventory("a-pty")), ctx);
        panel.complete_session_fetch("b", token_b, Ok(single_session_inventory("old-b")), ctx);
        assert!(panel.host_session_inventories.contains_key("a"));
        assert!(
            !panel.host_session_inventories.contains_key("b"),
            "a listing of the previous endpoint must not appear as current"
        );
        assert!(panel.sessions_loading.is_empty());
    });
}

#[test]
fn refetch_keeps_previous_rows_or_error_and_loading_shows_only_on_first_load() {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        app.add_singleton_model(|_| SshTreeChangedNotifier::new());
        app.add_singleton_model(FavoritesStore::new_for_test);
        app.add_singleton_model(RemoteServerManager::new);
        let (window_id, panel) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let mut panel = SshManagerPanel::new(ctx);
            panel.set_nodes_for_test(vec![server("devhost", None, "Development", 0)], ctx);
            panel.resilient_hosts.insert("devhost".into());
            panel.sessions_expanded.insert("devhost".into());
            panel
        });
        let presenter = Rc::new(RefCell::new(Presenter::new(window_id)));
        let size = vec2f(320.0, 500.0);
        let positioned = |id: &str| {
            presenter
                .borrow()
                .position_cache()
                .get_position(id)
                .is_some()
        };
        let session_key = session_row_key(
            "devhost",
            &single_session_inventory("pty-1").sessions[0].session,
            None,
        );
        let loading = "ssh-manager-sessions-loading:devhost";
        let error = "ssh-manager-session-error:devhost";
        let title = format!("ssh-manager-session:{session_key}:title");

        let first = panel.update(&mut app, |panel, ctx| {
            let token = panel.begin_session_fetch("devhost").unwrap();
            ctx.notify();
            token
        });
        render_panel_scene(&mut app, &presenter, window_id, size);
        assert!(
            positioned(loading),
            "the first load has nothing else to show"
        );
        assert!(!positioned(error));

        let retry = panel.update(&mut app, |panel, ctx| {
            panel.complete_session_fetch("devhost", first, Err("timeout".into()), ctx);
            panel.begin_session_fetch("devhost").unwrap()
        });
        render_panel_scene(&mut app, &presenter, window_id, size);
        assert!(positioned(error), "the previous error stays during a retry");
        assert!(!positioned(loading), "a retry adds no second status row");

        let refresh = panel.update(&mut app, |panel, ctx| {
            panel.complete_session_fetch(
                "devhost",
                retry,
                Ok(single_session_inventory("pty-1")),
                ctx,
            );
            panel.begin_session_fetch("devhost").unwrap()
        });
        render_panel_scene(&mut app, &presenter, window_id, size);
        assert!(
            positioned(&title),
            "the previous rows stay during a refetch"
        );
        assert!(!positioned(loading));
        assert!(!positioned(error));
        panel.update(&mut app, |panel, ctx| {
            panel.complete_session_fetch(
                "devhost",
                refresh,
                Ok(single_session_inventory("pty-1")),
                ctx,
            );
        });
    });
}

#[test]
fn multiplexer_metadata_names_only_reported_counts() {
    crate::i18n::init(Some("en"));
    let session = |windows, attached_clients| MultiplexerSessionInfo {
        kind: MultiplexerKind::Tmux as i32,
        target: "main".into(),
        windows,
        attached_clients,
        ..Default::default()
    };
    assert_eq!(multiplexer_metadata(&session(0, 0)), "tmux");
    assert_eq!(
        multiplexer_metadata(&session(3, 0)),
        "tmux · \u{2068}3\u{2069} windows"
    );
    assert_eq!(
        multiplexer_metadata(&session(0, 2)),
        "tmux · \u{2068}2\u{2069} clients"
    );
    assert_eq!(
        multiplexer_metadata(&session(1, 1)),
        "tmux · \u{2068}1\u{2069} window · \u{2068}1\u{2069} client"
    );
}

#[test]
fn git_service_hosts_are_marked_but_shell_servers_are_not() {
    assert!(is_git_service_endpoint(Some("git"), Some("github.com")));
    assert!(is_git_service_endpoint(None, Some("GitLab.com")));
    assert!(is_git_service_endpoint(
        Some("deploy"),
        Some("ssh.github.com")
    ));
    assert!(is_git_service_endpoint(
        Some("git"),
        Some("git.internal.example")
    ));
    assert!(!is_git_service_endpoint(
        Some("developer"),
        Some("buildnode")
    ));
    assert!(!is_git_service_endpoint(
        Some("developer"),
        Some("notgithub.com")
    ));
    assert!(!is_git_service_endpoint(None, None));
}

#[test]
fn candidate_endpoint_label_shows_only_configured_parts() {
    assert_eq!(
        candidate_endpoint_label(Some("developer"), Some("buildnode"), Some(2222)).as_deref(),
        Some("developer@buildnode:2222")
    );
    assert_eq!(
        candidate_endpoint_label(None, Some("buildnode"), None).as_deref(),
        Some("buildnode")
    );
    assert_eq!(
        candidate_endpoint_label(Some("developer"), None, None).as_deref(),
        Some("developer")
    );
    assert_eq!(candidate_endpoint_label(None, None, None), None);
}

#[test]
fn typed_endpoint_needs_user_and_host_and_accepts_a_port() {
    assert_eq!(
        parse_typed_endpoint(" developer@buildnode:2222 "),
        Some(TypedEndpoint {
            user: "developer".to_string(),
            host: "buildnode".to_string(),
            port: Some(2222),
        })
    );
    assert_eq!(
        parse_typed_endpoint("developer@buildnode.example").map(|e| e.port),
        Some(None)
    );
    // A search term without user@host is a filter, not a new host.
    assert_eq!(parse_typed_endpoint("buildnode"), None);
    assert_eq!(parse_typed_endpoint("@buildnode"), None);
    assert_eq!(parse_typed_endpoint("developer@"), None);
    assert_eq!(parse_typed_endpoint("developer@buildnode:0"), None);
    assert_eq!(parse_typed_endpoint("developer@buildnode:ssh"), None);
    assert_eq!(parse_typed_endpoint("developer@build node"), None);
    assert_eq!(parse_typed_endpoint("a@b@c"), None);
}

#[test]
fn add_search_matches_any_field_case_insensitively() {
    let fields = [Some("BuildNode"), Some("developer"), None];
    assert!(matches_add_search("", &fields));
    assert!(matches_add_search("  build", &fields));
    assert!(matches_add_search("DEV", &fields));
    assert!(!matches_add_search("worknode", &fields));
}
