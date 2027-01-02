use super::Bot;
use crate::cli::{Feature, Lacks, newer};
use crate::platform::Os;

pub(crate) const LOOKS: [&str; 11] =
    ["star", "honey", "ghost", "cat", "clover", "cherry", "mint", "cobalt", "flower", "peach", "heart"];
const DEFAULT_LOOK: &str = "default";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pick {
    Default,
    Look(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LookRow {
    Picks,
    Lacks(String),
}

pub(crate) fn look_at(id: &str) -> usize {
    let id = id.trim().to_lowercase();
    let hash = id.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    usize::try_from(hash).unwrap_or_default() % LOOKS.len()
}

pub(crate) fn look_named(name: &str) -> Option<usize> {
    LOOKS.iter().position(|look| *look == name.trim())
}

pub(crate) fn known_look(name: &str) -> Option<String> {
    look_named(name).map(|at| LOOKS[at].to_string())
}

pub(crate) fn look_row(lacks: Option<Lacks<'_>>, os: Os) -> LookRow {
    lacks.map_or(LookRow::Picks, |lacks| {
        LookRow::Lacks(format!("Choosing it needs {}.", newer(Feature::BotLook.since(), lacks, os)))
    })
}

impl Pick {
    pub(crate) fn of(look: Option<&str>) -> Self {
        look.and_then(look_named).map_or(Self::Default, Self::Look)
    }

    pub(crate) fn drawn(self, id: &str) -> usize {
        match self {
            Self::Default => look_at(id),
            Self::Look(at) => at,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Default => DEFAULT_LOOK,
            Self::Look(at) => LOOKS.get(at).copied().unwrap_or(DEFAULT_LOOK),
        }
    }

    pub(crate) fn sent(self, row: &LookRow) -> Option<String> {
        (*row == LookRow::Picks && self != Self::Default).then(|| self.name().to_string())
    }

    pub(crate) fn resent(self, row: &LookRow) -> Option<String> {
        (*row == LookRow::Picks).then(|| self.name().to_string())
    }
}

impl Bot {
    pub(crate) fn look_in_use(&self) -> usize {
        look_named(&self.look).unwrap_or_else(|| look_at(&self.id))
    }
}

#[cfg(test)]
mod tests;
