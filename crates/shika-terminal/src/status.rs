//! OSC 7501 program status: a program telling its terminal whether it is
//! working, waiting for the user, or done. The engine drops sequences it does
//! not know, so this reads them from the same bytes beside it.
//!
//! `ESC ] 7501 ; state=<state>[:key=value]... BEL`, as Antigravity CLI 1.6.3
//! sends it. Only `state` and `kind` are kept. `title` and `msg` can hold the
//! user's text and are never stored.

const ESC: u8 = 0x1b;
const BEL: u8 = 0x07;
const PREFIX: &[u8] = b"7501;";
/// Enough for the fields before `title` and `msg`. The rest is dropped.
const KEEP: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramState {
    Idle,
    Working,
    Blocked,
    Done,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramStatus {
    pub state: ProgramState,
    /// `kind=auth`: it waits for a sign-in, not for an answer about its work.
    pub sign_in: bool,
}

#[derive(Default)]
enum Step {
    #[default]
    Ground,
    Escape,
    Osc,
    /// An escape inside an OSC: `\` ends it, anything else abandons it.
    OscEscape,
}

/// Finds status reports in a byte stream, across any chunk boundary.
#[derive(Default)]
pub(crate) struct StatusReader {
    step: Step,
    text: Vec<u8>,
}

impl StatusReader {
    /// The last complete report in `bytes`, if there is one.
    pub fn advance(&mut self, mut bytes: &[u8]) -> Option<ProgramStatus> {
        let mut latest = None;
        while let Some((&byte, rest)) = bytes.split_first() {
            match self.step {
                Step::Ground => {
                    let Some(at) = bytes.iter().position(|byte| *byte == ESC) else {
                        break;
                    };
                    self.step = Step::Escape;
                    bytes = &bytes[at + 1..];
                    continue;
                }
                Step::Escape => self.escape(byte),
                Step::Osc => match byte {
                    BEL => {
                        latest = parse(&self.text).or(latest);
                        self.step = Step::Ground;
                    }
                    ESC => self.step = Step::OscEscape,
                    // CAN and SUB cancel a sequence.
                    0x18 | 0x1a => self.step = Step::Ground,
                    _ if self.text.len() < KEEP => self.text.push(byte),
                    _ => {}
                },
                Step::OscEscape => {
                    if byte == b'\\' {
                        latest = parse(&self.text).or(latest);
                        self.step = Step::Ground;
                    } else {
                        self.escape(byte);
                    }
                }
            }
            bytes = rest;
        }
        latest
    }

    /// The byte after an escape.
    fn escape(&mut self, byte: u8) {
        self.step = match byte {
            b']' => {
                self.text.clear();
                Step::Osc
            }
            ESC => Step::Escape,
            _ => Step::Ground,
        };
    }
}

fn parse(text: &[u8]) -> Option<ProgramStatus> {
    let fields = std::str::from_utf8(text.strip_prefix(PREFIX)?).ok()?;
    let mut state = None;
    let mut sign_in = false;
    for (key, value) in fields.split(':').filter_map(|field| field.split_once('=')) {
        match key {
            "state" => {
                state = Some(match value {
                    "idle" => ProgramState::Idle,
                    "working" => ProgramState::Working,
                    "blocked" => ProgramState::Blocked,
                    "done" => ProgramState::Done,
                    "error" => ProgramState::Error,
                    _ => return None,
                });
            }
            "kind" => sign_in = value == "auth",
            _ => {}
        }
    }
    Some(ProgramStatus {
        state: state?,
        sign_in,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(state: ProgramState) -> Option<ProgramStatus> {
        Some(ProgramStatus {
            state,
            sign_in: false,
        })
    }

    // Recorded from Antigravity CLI 1.6.3 on 2026-12-23.
    const SIGN_IN: &[u8] =
        b"\x1b]7501;state=blocked:kind=auth:app=antigravity:msg=U2lnbiBpbiByZXF1aXJlZA==\x07";
    const DONE: &[u8] = b"\x1b]7501;state=done:app=antigravity:msg=VGFzayBjb21wbGV0ZQ==\x07";

    #[test]
    fn reads_recorded_reports_with_either_terminator() {
        let mut reader = StatusReader::default();
        assert_eq!(
            reader.advance(SIGN_IN),
            Some(ProgramStatus {
                state: ProgramState::Blocked,
                sign_in: true
            })
        );
        assert_eq!(reader.advance(DONE), status(ProgramState::Done));
        assert_eq!(
            reader.advance(b"\x1b]7501;state=working:app=antigravity\x1b\\"),
            status(ProgramState::Working)
        );
    }

    #[test]
    fn a_report_survives_every_chunk_boundary() {
        for split in 0..=DONE.len() {
            let mut reader = StatusReader::default();
            let first = reader.advance(&DONE[..split]);
            let second = reader.advance(&DONE[split..]);
            assert_eq!(first.or(second), status(ProgramState::Done), "{split}");
        }
    }

    #[test]
    fn the_last_report_in_a_chunk_wins_and_other_output_is_ignored() {
        let mut reader = StatusReader::default();
        assert_eq!(
            reader.advance(
                b"a\x1b[1m\x1b]2;title\x07\x1b]7501;state=idle\x07b\x1b]7501;state=working\x07c"
            ),
            status(ProgramState::Working)
        );
        for other in [
            &b"plain 7501;state=done\x07"[..],
            b"\x1b]7501;?\x07",
            b"\x1b]7501;state=later\x07",
            b"\x1b]7501;app=antigravity\x07",
            b"\x1b]75010;state=done\x07",
            b"\x1b]7501;state=done\x18",
        ] {
            assert_eq!(reader.advance(other), None, "{other:?}");
        }
        // An abandoned sequence does not swallow the next one.
        assert_eq!(
            reader.advance(b"\x1b]7501;state=idle\x1b]7501;state=done\x07"),
            status(ProgramState::Done)
        );
    }

    #[test]
    fn a_long_message_is_dropped_without_growing_the_buffer() {
        let mut reader = StatusReader::default();
        reader.advance(b"\x1b]7501;state=done:msg=");
        for _ in 0..100 {
            assert_eq!(reader.advance(&[b'A'; 1000]), None);
        }
        assert!(reader.text.len() <= KEEP);
        assert_eq!(reader.advance(b"\x07"), status(ProgramState::Done));
    }
}
