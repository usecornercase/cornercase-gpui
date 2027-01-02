use super::{Bot, Bots, Kind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mood {
    Idle,
    Thinking,
    Working,
    Waiting,
    Success,
    Error,
    Offline,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Doing {
    pub routine: bool,
    pub failed: bool,
    pub down: bool,
}

pub(crate) fn look_at(name: &str, looks: usize) -> usize {
    let name = name.trim().to_lowercase();
    let hash = name.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    usize::try_from(hash).unwrap_or_default() % looks.max(1)
}

impl Bot {
    pub(crate) fn mood(&self, doing: Doing) -> Mood {
        if doing.down {
            Mood::Offline
        } else if self.thinking() {
            Mood::Thinking
        } else if doing.routine {
            Mood::Working
        } else if !self.asks.is_empty() {
            Mood::Waiting
        } else if doing.failed {
            Mood::Error
        } else if self.unread > 0 && self.last.as_ref().is_some_and(|last| last.kind == "bot") {
            Mood::Success
        } else {
            Mood::Idle
        }
    }
}

impl Bots {
    pub(crate) fn turn_heard(&mut self, bot: &str, kind: &Kind) -> bool {
        let changed = match kind {
            Kind::Error => self.failed.insert(bot.to_string()),
            Kind::You | Kind::Bot => self.failed.remove(bot),
            _ => false,
        };
        if changed {
            self.revision += 1;
        }
        changed
    }

    pub(crate) fn failed(&self, bot: &str) -> bool {
        self.failed.contains(bot)
    }
}

#[cfg(test)]
mod tests;
