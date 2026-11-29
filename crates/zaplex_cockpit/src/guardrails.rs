//! Guardrails (cockpit step 7): pause / stop / kill any agent, plus a
//! fleet-wide stop-all — so the user trusts nothing runs unattended out of
//! control. This module carries only the **pure decisions**: which POSIX
//! signal a verb sends, whether a session's host executes it locally or over
//! the daemon, and the exact confirm-dialog / toast text. The process-identity
//! module owns verified local signalling; the app wires these decisions to it
//! and to the remote-server client; see `app/src/workspace/view.rs`.

use crate::types::SessionSnapshot;

/// The two signals the cockpit ever sends from a guardrail verb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardrailSignal {
    /// Graceful interrupt (Ctrl-C) — the row's "pause" verb and stop-all.
    Interrupt,
    /// Forced kill — the row's "kill" verb, always behind a confirmation.
    Kill,
}

impl GuardrailSignal {
    /// The POSIX signal number (`SIGINT` = 2, `SIGKILL` = 9).
    pub fn signal_number(self) -> i32 {
        match self {
            GuardrailSignal::Interrupt => 2,
            GuardrailSignal::Kill => 9,
        }
    }
}

/// Where a guardrail signal for a given host executes: `Local` uses verified
/// in-process signalling; `Remote` asks that host's daemon to perform the same
/// identity verification before signalling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardrailTarget {
    Local,
    Remote(String),
}

/// Decide which host executes a guardrail signal, driven by the **explicit**
/// local/remote marker carried through the inventory ([`crate::fleet::HostNode::is_local`]),
/// NOT by comparing display labels.
///
/// PIDs are host-local: a remote daemon whose label collides with the local
/// hostname (SSH alias, or a remote `gethostname()` matching ours) must still
/// route over the daemon — routing it `Local` would send `SIGKILL`/`SIGINT` to
/// a same-numbered, unrelated *local* process. So locality comes from
/// `is_local` (set once at fold time from which contribution is this machine's),
/// and the label is only carried along in `Remote` for the daemon lookup.
pub fn guardrail_target(is_local: bool, host_label: &str) -> GuardrailTarget {
    if is_local {
        GuardrailTarget::Local
    } else {
        GuardrailTarget::Remote(host_label.to_string())
    }
}

/// A session whose pid can't be honestly signaled: unknown (`0`, discovery
/// never recorded one) or outside the positive signed process-id range. The
/// caller must surface a clear toast rather than a silent no-op (design
/// invariant: never hide a failure as a no-op).
///
/// POSIX reserves non-positive `pid_t` values for process groups and broad
/// targets. Validate the unsigned inventory value before any caller casts it
/// to `pid_t`, so `u32::MAX` can never become `-1` and signal every permitted
/// process.
pub fn pid_signalable(pid: u32) -> bool {
    i32::try_from(pid).is_ok_and(|pid| pid > 0)
}

/// The Conductor row's own label rule (`name — dir`, or just `dir` when
/// unnamed), reused verbatim so confirm-dialog / toast text names the agent
/// exactly as its row does.
pub fn session_label(session: &SessionSnapshot) -> String {
    let dir = std::path::Path::new(&session.cwd)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| session.cwd.clone());
    if session.name.is_empty() {
        dir
    } else {
        format!("{} — {dir}", session.name)
    }
}

#[cfg(test)]
#[path = "guardrails_tests.rs"]
mod tests;
