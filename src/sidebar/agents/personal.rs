use std::collections::HashMap;

use gpui::{Div, InteractiveElement, ParentElement, SharedString, Stateful, Styled, div};

use super::super::Renaming;
use super::super::forms::palette_colour;
use super::super::workspace::{agent_lines_in, name_line};
use crate::app::Root;
use crate::context_menu::{Entry, choice, item, submenu};
use crate::model::{PaneKey, Session};
use crate::{theme, ui};

const PALETTE: &[(u8, &str)] = &[(1, "Red"), (2, "Green"), (3, "Yellow"), (4, "Blue"), (5, "Purple"), (6, "Cyan")];

#[derive(Default, Debug, PartialEq, Eq)]
struct Style {
    alias: Option<String>,
    colour: Option<u8>,
}

#[derive(Default)]
struct Identity {
    generation: u64,
    conversation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AgentEdit {
    pub(in crate::sidebar) key: PaneKey,
    boot: String,
    generation: u64,
    pub(in crate::sidebar) scope: &'static str,
}

#[derive(Default)]
pub(crate) struct Personal {
    boot: String,
    generation: u64,
    live: HashMap<PaneKey, Identity>,
    styles: HashMap<PaneKey, Style>,
    revision: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub(in crate::sidebar) struct Badge<'a> {
    pub(in crate::sidebar) status: Option<&'a str>,
    pub(in crate::sidebar) slot: Option<u8>,
    pub(in crate::sidebar) selected: bool,
    pub(in crate::sidebar) animate: bool,
}

impl Badge<'_> {
    pub(in crate::sidebar) fn ink(&self, theme: &theme::Theme, raw: gpui::Rgba) -> gpui::Rgba {
        theme::colour::agent_ink(theme, raw, self.slot, self.selected)
    }

    pub(in crate::sidebar) fn draw(&self, spots: &ui::orbits::Spots) -> Div {
        let ink = |raw| theme::current::read(|theme| self.ink(theme, raw));
        ui::orbits::tinted_badge(self.status, spots, 1., self.animate, ink)
    }
}

impl Personal {
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn reconcile(&mut self, session: &Session) {
        if self.boot != session.boot {
            self.boot.clone_from(&session.boot);
            self.live.clear();
        }
        let count = self.styles.len();
        let mut previous = std::mem::take(&mut self.live);
        for (key, conversation) in session.live_agents() {
            let mut identity = previous.remove(&key).unwrap_or_default();
            if identity.generation == 0
                || conversation.zip(identity.conversation.as_deref()).is_some_and(|(a, b)| a != b)
            {
                self.generation += 1;
                identity.generation = self.generation;
                self.styles.remove(&key);
            }
            if let Some(id) = conversation {
                identity.conversation = Some(id.to_owned());
            }
            self.live.insert(key, identity);
        }
        self.styles.retain(|key, _| self.live.contains_key(key));
        self.revision += u64::from(count != self.styles.len());
    }

    pub(in crate::sidebar) fn edit(&self, key: PaneKey, scope: &'static str) -> AgentEdit {
        let generation = self.live.get(&key).map_or(0, |live| live.generation);
        AgentEdit { key, boot: self.boot.clone(), generation, scope }
    }

    pub(in crate::sidebar) fn current(&self, edit: &AgentEdit) -> bool {
        self.boot == edit.boot && self.live.get(&edit.key).is_some_and(|live| live.generation == edit.generation)
    }

    fn change(&mut self, edit: &AgentEdit, update: impl FnOnce(&mut Style)) {
        if !self.current(edit) {
            return;
        }
        let style = self.styles.entry(edit.key.clone()).or_default();
        update(style);
        if *style == Style::default() {
            self.styles.remove(&edit.key);
        }
        self.revision += 1;
    }

    pub(in crate::sidebar) fn rename(&mut self, edit: &AgentEdit, name: &str) {
        self.change(edit, |style| style.alias = (!name.trim().is_empty()).then(|| name.trim().to_owned()));
    }

    pub(in crate::sidebar) fn title(&self, key: &PaneKey, automatic: impl FnOnce() -> String) -> SharedString {
        self.styles.get(key).and_then(|style| style.alias.clone()).unwrap_or_else(automatic).into()
    }

    fn colour(&self, key: &PaneKey) -> Option<u8> {
        self.styles.get(key).and_then(|style| style.colour)
    }

    pub(in crate::sidebar) fn set_colour(&mut self, edit: &AgentEdit, value: Option<u8>) {
        self.change(edit, |style| style.colour = value);
    }

    pub(in crate::sidebar) fn badge<'a>(
        &self,
        key: &PaneKey,
        selected: bool,
        status: Option<&'a str>,
        animate: bool,
    ) -> Badge<'a> {
        Badge { status, slot: self.colour(key), selected, animate }
    }

    pub(in crate::sidebar) fn row(&self, key: &PaneKey, gid: SharedString, lit: bool) -> Stateful<Div> {
        let Some(index) = self.colour(key) else { return ui::row(gid, lit) };
        let (normal, hover) = theme::colour::agent_tints(palette_colour(index), lit);
        ui::row_shape(gid).bg(normal).hover(move |s| s.bg(hover))
    }
}

fn colour_choice(edit: &AgentEdit, current: Option<u8>, value: Option<u8>, label: &str) -> Entry {
    let edit = edit.clone();
    choice(label.to_owned(), current == value, move |this, _, cx| {
        this.side.personal.set_colour(&edit, value);
        cx.notify();
    })
}

impl Root {
    pub(in crate::sidebar) fn agent_edit(&self, key: PaneKey, scope: &'static str) -> Renaming {
        Renaming::Agent(self.side.personal.edit(key, scope))
    }

    pub(in crate::sidebar) fn agent_entries(&self, key: PaneKey, scope: &'static str) -> Vec<Entry> {
        let current = self.side.personal.colour(&key);
        let edit = self.side.personal.edit(key, scope);
        let mut colours = vec![colour_choice(&edit, current, None, "Default")];
        colours.extend(PALETTE.iter().map(|&(index, name)| colour_choice(&edit, current, Some(index), name)));
        let reset = edit.clone();
        vec![
            item("Rename", move |this, window, cx| {
                if let Some(title) = this.agent_name(&edit) {
                    this.open_rename(Renaming::Agent(edit.clone()), title, window, cx);
                }
            }),
            item("Use automatic title", move |this, _, cx| {
                this.side.personal.rename(&reset, "");
                cx.notify();
            }),
            submenu("Background colour", colours),
        ]
    }

    pub(in crate::sidebar) fn agent_title_for(
        &self,
        key: &PaneKey,
        collapsed: bool,
        fallback: impl FnOnce() -> String,
    ) -> SharedString {
        let flow = self.side.flows.get(key);
        let caption = flow.and_then(|team| team.title(self.side.flows.folded(key, collapsed)));
        if flow.is_some_and(crate::model::agent_flows::Team::loading) {
            return caption.unwrap_or_default().into();
        }
        self.side.personal.title(key, || caption.unwrap_or_else(fallback))
    }

    fn agent_name(&self, edit: &AgentEdit) -> Option<String> {
        if !self.side.personal.current(edit) || self.side.flows.loading(&edit.key) {
            return None;
        }
        let session = self.session.as_ref()?;
        let (title, folded) = match &edit.key {
            PaneKey::Here(id) => {
                let pane = session.pane(*id)?;
                (pane.agent_title().unwrap_or_else(|| self.agent_tab_name_of(*id)), pane.collapsed)
            }
            PaneKey::There(aim) => {
                let seen = session.machine(&aim.machine)?;
                let tab = seen.tab_of_pane(aim.pane)?;
                let pane = seen.pane(aim.pane)?;
                (pane.agent_title().unwrap_or_else(|| tab.name.clone()), pane.collapsed)
            }
        };
        Some(self.agent_title_for(&edit.key, folded, || title).to_string())
    }

    fn agent_tab_name_of(&self, pane: u64) -> String {
        self.session.as_ref().and_then(|s| s.tab_of_pane(pane)).map(|t| t.name.clone()).unwrap_or_default()
    }

    pub(in crate::sidebar) fn agent_label(&self, what: &Renaming, name: SharedString, line: String, lit: bool) -> Div {
        let field = self.name_or_field(what, name_line(name, lit));
        let ink = match what {
            Renaming::Agent(edit) if self.side.personal.colour(&edit.key).is_some() => theme::colours::muted(),
            _ => theme::colours::faint(),
        };
        agent_lines_in(div().flex().min_w_0().child(field), line, ink)
    }
}

#[cfg(test)]
impl AgentEdit {
    pub(in crate::sidebar) fn sample() -> Self {
        Personal::default().edit(PaneKey::Here(8), "section-agent")
    }
}

#[cfg(test)]
mod tests;
