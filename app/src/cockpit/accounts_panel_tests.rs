use super::*;
use pathfinder_geometry::vector::vec2f;
use std::cell::RefCell;
use std::rc::Rc;
use warpui::platform::WindowStyle;
use warpui::{App, Event, Presenter, WindowInvalidation};

use crate::test_util::settings::initialize_settings_for_tests;

#[test]
fn fleet_overview_button_accepts_button_activation_keys_only() {
    for key in ["enter", "numpadenter", " "] {
        assert!(is_fleet_overview_activation_keystroke(
            &warpui::keymap::Keystroke {
                key: key.to_string(),
                ..Default::default()
            }
        ));
    }
    assert!(!is_fleet_overview_activation_keystroke(
        &warpui::keymap::Keystroke {
            key: "right".to_string(),
            ..Default::default()
        }
    ));
    assert!(!is_fleet_overview_activation_keystroke(
        &warpui::keymap::Keystroke {
            ctrl: true,
            key: " ".to_string(),
            ..Default::default()
        }
    ));
}

#[test]
fn focused_fleet_overview_button_handles_real_unmodified_keydown_forms_only() {
    App::test((), |mut app| async move {
        crate::i18n::init(Some("en"));
        initialize_settings_for_tests(&mut app);
        app.add_singleton_model(|_| Appearance::mock());
        let (window_id, button) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
            let button = FleetOverviewButton::new(ctx);
            ctx.focus_self();
            button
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
                    .build_scene(vec2f(250.0, 80.0), 1.0, None, ctx);
            });
        };
        let press = |app: &mut App, keystroke: warpui::keymap::Keystroke, chars: &str| {
            app.update(|ctx| {
                ctx.simulate_window_event(
                    Event::KeyDown {
                        keystroke,
                        chars: chars.to_string(),
                        details: warpui::event::KeyEventDetails::default(),
                        is_composing: false,
                    },
                    window_id,
                    presenter.clone(),
                )
            })
        };

        render(&mut app);
        assert!(press(
            &mut app,
            warpui::keymap::Keystroke {
                key: "enter".to_string(),
                ..Default::default()
            },
            "\r",
        ));
        render(&mut app);
        assert!(press(
            &mut app,
            warpui::keymap::Keystroke {
                key: "numpadenter".to_string(),
                ..Default::default()
            },
            "\r",
        ));
        render(&mut app);
        assert!(press(
            &mut app,
            warpui::keymap::Keystroke {
                key: " ".to_string(),
                ..Default::default()
            },
            " ",
        ));
        render(&mut app);
        let _ = press(
            &mut app,
            warpui::keymap::Keystroke {
                shift: true,
                key: "enter".to_string(),
                ..Default::default()
            },
            "\r",
        );
        button.read(&app, |button, _| assert_eq!(button.activation_count, 3));
    });
}

#[test]
fn accounts_header_shows_count_and_a_cost_free_all_accounts_control() {
    crate::i18n::init(Some("en"));
    let header = accounts_header_presentation(&ScanHealth::Loaded, 4);

    assert_eq!(header.count, Some(4));
    assert_eq!(header.fleet_label, "All accounts");
    // Spend moved to the fleet pane: the header control carries no amount.
    assert!(!header.fleet_label.contains('$'));
    assert!(!header.fleet_label.contains("today"));
    assert!(!header.fleet_tooltip.is_empty());
    assert_eq!(
        accounts_header_presentation(&ScanHealth::Pending, 0).count,
        None
    );
}

#[test]
fn up_and_down_walk_between_the_overview_control_and_the_cards() {
    let keys = vec!["a".to_string(), "b".to_string()];
    assert_eq!(
        account_cursor_step(&keys, None, true).as_deref(),
        Some("a"),
        "Down from the control enters the first card"
    );
    assert_eq!(
        account_cursor_step(&keys, Some("a"), true).as_deref(),
        Some("b")
    );
    assert_eq!(
        account_cursor_step(&keys, Some("b"), true).as_deref(),
        Some("b"),
        "the last card stays put"
    );
    assert_eq!(
        account_cursor_step(&keys, Some("b"), false).as_deref(),
        Some("a")
    );
    assert_eq!(
        account_cursor_step(&keys, Some("a"), false),
        None,
        "Up from the first card returns to the control"
    );
    assert_eq!(account_cursor_step(&keys, None, false), None);
    assert_eq!(
        account_cursor_step(&keys, Some("removed"), true).as_deref(),
        Some("a")
    );
    assert_eq!(account_cursor_step(&[], None, true), None);
}
