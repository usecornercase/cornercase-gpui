use super::Bot;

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

impl Bot {
    pub(crate) fn mood(&self, (routine, down): (bool, bool)) -> Mood {
        if down {
            return Mood::Offline;
        }
        if self.thinking() {
            return Mood::Thinking;
        }
        if routine {
            return Mood::Working;
        }
        if !self.asks.is_empty() {
            return Mood::Waiting;
        }
        match self.last.as_ref().map(|last| last.kind.as_str()) {
            Some("error") => Mood::Error,
            Some("bot") if self.unread > 0 => Mood::Success,
            _ => Mood::Idle,
        }
    }
}

#[cfg(test)]
mod tests;
