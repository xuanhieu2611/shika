//! Conservative live-screen detection and a clock-driven activity state machine.
//!
//! `detect` expects the terminal's current, ANSI-decoded screen in row order,
//! never scrollback or a PTY chunk. Private CLI chrome can change: unfamiliar
//! layouts deliberately return Unknown. Textual questions are not blockers.
//! This implementation is original; Herdr's manifests were consulted as research
//! only (the inspected checkout declares Apache-2.0, not MIT).

mod chrome;
mod detect;
mod evidence;
mod turn;

use shika_terminal::{ProgramState, ProgramStatus, Terminal};

#[cfg(test)]
pub use detect::detect;
pub use evidence::OutputEvidence;
pub use turn::{Activity, Transition};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Unknown,
    Idle,
    Working,
    Blocked,
}

/// Cached classification of one agent pane, not of a card position or turn.
pub(crate) struct ScreenWatch {
    revision: Option<u64>,
    signal: Signal,
    /// The CLI has reported something other than waiting for a sign-in.
    signed_in: bool,
}

impl Default for ScreenWatch {
    fn default() -> Self {
        Self {
            revision: None,
            signal: Signal::Unknown,
            signed_in: false,
        }
    }
}

impl ScreenWatch {
    pub(crate) fn sample(
        &mut self,
        terminal: &Terminal,
        preset: &str,
    ) -> (Signal, Option<Vec<String>>) {
        let lines = terminal
            .sample_live_screen(&mut self.revision)
            .map(|screen| {
                self.signal = if preset == "antigravity" {
                    self.reported(screen.status)
                } else {
                    detect::detect(preset, &screen.lines, screen.title.as_deref())
                };
                screen.lines
            });
        (self.signal, lines)
    }

    /// Antigravity CLI reports its own state (OSC 7501, turned on by core's
    /// `launch_env`), so its screen is not classified. Every launch reports a
    /// blocker for the moment its saved sign-in loads: that is not a question
    /// about a turn, so a sign-in blocks only after the CLI has been ready.
    fn reported(&mut self, status: Option<ProgramStatus>) -> Signal {
        let Some(status) = status else {
            return Signal::Unknown;
        };
        self.signed_in |= !status.sign_in;
        match status.state {
            ProgramState::Blocked if !self.signed_in => Signal::Unknown,
            ProgramState::Blocked => Signal::Blocked,
            ProgramState::Working => Signal::Working,
            ProgramState::Idle | ProgramState::Done | ProgramState::Error => Signal::Idle,
        }
    }
}

#[cfg(test)]
mod tests;
