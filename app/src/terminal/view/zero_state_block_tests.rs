use warpui::App;
use warpui_extras::user_preferences::in_memory::InMemoryPreferences;

use super::*;

#[test]
fn zero_state_block_retires_after_the_first_sessions() {
    App::test((), |mut app| async move {
        app.add_singleton_model(|_| {
            settings::PrivatePreferences::new(Box::<InMemoryPreferences>::default())
        });
        app.update(|ctx| {
            for shown in 0..ZERO_STATE_MAX_SESSIONS {
                assert!(
                    zero_state_sessions_remaining(ctx),
                    "session {} still shows the tips",
                    shown + 1
                );
                record_zero_state_shown(ctx);
            }
            assert!(!zero_state_sessions_remaining(ctx));
        });
    });
}
