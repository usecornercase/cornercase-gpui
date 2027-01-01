use gpui::{Context, Pixels, Point, Window};

use super::Renaming;
use crate::app::Root;
use crate::context_menu::{Entry, item, resting};
use crate::dialogs::{self, Question};
use crate::model::machines::seen::sighted;
use crate::model::{Aim, MachinePlace, PaneAim, ThereWorkspace};
use crate::panels::PanelKind;
use crate::panels::worktrees::{self, Whose, WorktreeRow};
use crate::store::{MachineAct, Store};

const RENAME_WORKSPACE: &str = "Rename workspace";
const PORTS: &str = "Ports…";

fn sentence(count: usize, one: &str, many: impl Fn(usize) -> String) -> String {
    match count {
        0 => String::new(),
        1 => one.to_string(),
        n => many(n),
    }
}

fn close_question(ws: &ThereWorkspace, machine: &str) -> (String, String) {
    let tabs = sentence(ws.tabs.len(), "Its tab and the programs running in it stop. ", |n| {
        format!("Its {n} tabs and the programs running in them stop. ")
    });
    let closed = sentence(ws.closed_agents.unwrap_or(0), " Its closed agent is forgotten.", |n| {
        format!(" Its {n} closed agents are forgotten.")
    });
    let title = format!("Close the workspace {} on {machine}?", ws.name);
    (title, format!("{tabs}Its folder stays on disk there.{closed}"))
}

fn ports_item(place: MachinePlace) -> Entry {
    item(PORTS, move |this, _, cx| {
        let place = place.clone();
        this.store.update(cx, |s, cx| {
            s.pick_machine_place(place, cx);
            s.open(PanelKind::Ports, cx);
        });
    })
}

fn there_entries(reach: Result<(), String>, aim: Aim, place: Option<MachinePlace>) -> Vec<Entry> {
    let mut entries = match reach {
        Ok(()) => vec![item(RENAME_WORKSPACE, move |this, window, cx| this.start_there_rename(&aim, window, cx))],
        Err(why) => vec![resting(why), resting(RENAME_WORKSPACE)],
    };
    entries.extend(place.map(ports_item));
    entries
}

fn there_agent_entries(reach: Result<(), String>, aim: PaneAim) -> Vec<Entry> {
    let label = aim.label();
    match reach {
        Ok(()) => vec![item(label, move |this, _, cx| {
            this.store.update(cx, |s, cx| s.fold_on_machine(aim.clone(), cx));
        })],
        Err(why) => vec![resting(why), resting(label)],
    }
}

struct Member {
    pane: crate::model::PaneThere,
    workspace: crate::model::ThereId,
    role: String,
}

impl Member {
    fn resolve(&self, session: &crate::model::Session) -> Result<MachinePlace, String> {
        let aim = &self.pane;
        let seen = aim.sighted(&session.machines)?;
        let place = session.place_holding_panes((&aim.machine, &aim.boot), &[aim.pane]);
        let current = seen.pane(aim.pane).and_then(|p| p.role.as_ref());
        place
            .filter(|place| place.workspace == self.workspace && current == Some(&self.role))
            .ok_or_else(|| format!("{} is no longer on {}", self.role, aim.machine))
    }

    fn entry(self) -> Entry {
        let label = format!("Show {}", self.role);
        item(label, move |this, _, cx| {
            this.store.update(cx, |s, cx| {
                let result = s
                    .session
                    .as_ref()
                    .ok_or_else(|| "The session is no longer available".to_owned())
                    .and_then(|view| self.resolve(view));
                match result {
                    Ok(place) => s.pick_machine_place(place, cx),
                    Err(why) => s.not_sent(&why, cx),
                }
            });
        })
    }
}

fn members(session: &crate::model::Session, aim: &PaneAim) -> Vec<Member> {
    let Some(seen) = session.machine(&aim.machine).filter(|m| m.boot == aim.boot) else { return Vec::new() };
    let Some(ws) = seen.workspaces().find(|w| w.tabs.iter().flat_map(|t| &t.panes).any(|p| p.id == aim.pane)) else {
        return Vec::new();
    };
    ws.tabs
        .iter()
        .flat_map(|tab| &tab.panes)
        .filter(|p| p.id != aim.pane)
        .filter_map(|p| {
            let pane = crate::model::PaneThere { machine: seen.name.clone(), boot: seen.boot.clone(), pane: p.id };
            Some(Member { pane, workspace: ws.id, role: p.role.clone()? })
        })
        .collect()
}

fn member_tabs(session: &crate::model::Session, aim: &PaneAim) -> Vec<Entry> {
    members(session, aim).into_iter().map(Member::entry).collect()
}

impl Root {
    pub(super) fn open_there_agent_menu(
        &mut self,
        (aim, parent): (&PaneAim, bool),
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = crate::model::PaneThere { machine: aim.machine.clone(), boot: aim.boot.clone(), pane: aim.pane };
        let key = crate::model::PaneKey::There(key);
        let Some(session) = self.session.as_ref() else { return };
        let mut entries =
            if self.side.flows.loading(&key) { Vec::new() } else { self.agent_entries(key.clone(), "section-agent") };
        if self.side.flows.show_members(&key) {
            let reach = self.store.read(cx).reach_pane(aim);
            match reach {
                Ok(_) => entries.extend(member_tabs(session, aim)),
                Err(why) if self.side.flows.loading(&key) => entries.push(resting(why)),
                Err(_) => {}
            }
        }
        let parent = parent && !self.side.flows.loading(&key);
        if parent && self.side.flows.held(&key) && aim.collapse {
            entries.push(item("Expand", move |this, _, cx| {
                this.side.flows.expand(&key);
                cx.notify();
            }));
        } else if parent {
            let reach = self.store.read(cx).reach_pane(aim).map(|_| ());
            entries.extend(there_agent_entries(reach, aim.clone()));
        }
        self.open_menu(at, entries, window, cx);
    }

    pub(super) fn open_there_menu(
        &mut self,
        aim: &Aim,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let reach = self.store.read(cx).reach_machine(aim).map(|_| ());
        let machines = self.session.as_ref().map_or(&[][..], |session| &session.machines);
        let place = sighted(machines, aim).ok().map(|(seen, ws)| MachinePlace::at(seen, ws, None));
        self.open_menu(at, there_entries(reach, aim.clone(), place), window, cx);
    }

    pub(super) fn start_there_rename(&mut self, aim: &Aim, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(why) = self.store.read(cx).reach_machine(aim) {
            self.store.update(cx, |s, cx| s.not_sent(&why, cx));
            return;
        }
        let machines = self.session.as_ref().map_or(&[][..], |session| &session.machines);
        let Ok((_, ws)) = sighted(machines, aim) else { return };
        let initial = ws.given_name().to_string();
        self.open_rename(Renaming::There(aim.clone()), initial, window, cx);
    }

    pub(super) fn close_there(&mut self, aim: &Aim, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(why) = self.store.read(cx).reach_machine(aim) {
            self.store.update(cx, |s, cx| s.not_sent(&why, cx));
            return;
        }
        let machines = self.session.as_ref().map_or(&[][..], |session| &session.machines);
        let Ok((seen, ws)) = sighted(machines, aim) else { return };
        if ws.worktree {
            let row = WorktreeRow { whose: Whose::There(aim.clone()), path: ws.path.clone(), name: ws.name.clone() };
            worktrees::remove_worktree(row, window, cx);
            return;
        }
        let (title, message) = close_question(ws, &seen.name);
        let aim = aim.clone();
        let question = Question::new(title, message, "Close workspace", Vec::new()).on_yes(move |cx| {
            Store::get(cx).update(cx, |s, cx| s.act_on_machine(aim.clone(), MachineAct::Close, cx));
        });
        dialogs::confirm(question, window, cx);
    }
}

#[cfg(test)]
mod tests;
