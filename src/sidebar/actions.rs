use gpui::{AppContext as _, Context, Focusable as _, Window};

use super::order::{self, Place};
use super::{Fold, Rename, Renaming, Target, cmd};
use crate::app::{Msg, Root};
use crate::model::bots::Bot;
use crate::model::{Aim, Session};
use crate::store::MachineAct;
use crate::ui::{TextField, TextFieldEvent};

pub(super) fn into_group(project: u64, group: u64) -> Vec<String> {
    cmd(&["move", "--project", &project.to_string(), "--into", &group.to_string()])
}

pub(super) fn ungroup(project: u64) -> Vec<String> {
    cmd(&["move", "--project", &project.to_string(), "--ungroup"])
}

pub(super) fn place_args(dragged: Target, place: Place) -> Vec<String> {
    let id = dragged.id().to_string();
    match place {
        Place::Before(before) => cmd(&["move", dragged.flag(), &id, "--before", &before.to_string()]),
        Place::End => cmd(&["move", dragged.flag(), &id, "--last"]),
    }
}

fn existing_group_of(session: &Session, project: u64) -> Option<u64> {
    let group = session.projects.iter().find(|p| p.id == project).and_then(|p| p.group)?;
    session.groups.iter().any(|g| g.id == group).then_some(group)
}

fn project_drop(session: &Session, project: u64, target: u64) -> Option<Vec<String>> {
    let sections = session.sections();
    let siblings = sections.into_iter().find(|(_, ids)| ids.contains(&target)).map(|(_, ids)| ids).unwrap_or_default();
    order::drop_place(&siblings, project, target).map(|place| match place {
        Place::Before(_) => place_args(Target::Project(project), place),
        Place::End => match existing_group_of(session, target) {
            Some(group) => into_group(project, group),
            None => ungroup(project),
        },
    })
}

fn group_drop(session: &Session, group: u64, target: Target) -> Option<Vec<String>> {
    let group_ids: Vec<u64> = session.groups.iter().map(|g| g.id).collect();
    let onto = match target {
        Target::Project(project) => existing_group_of(session, project),
        other => Some(other.id()),
    };
    let place = order::drop_place(&group_ids, group, onto?)?;
    Some(place_args(Target::Group(group), place))
}

fn within(siblings: &[u64], dragged: Target, target: u64) -> Option<Vec<String>> {
    if !siblings.contains(&dragged.id()) {
        return None;
    }
    order::drop_place(siblings, dragged.id(), target).map(|place| place_args(dragged, place))
}

fn workspace_siblings(session: &Session, workspace: u64) -> Vec<u64> {
    session
        .projects
        .iter()
        .find(|p| p.workspaces.iter().any(|w| w.id == workspace))
        .map(|p| p.workspaces.iter().map(|w| w.id).collect())
        .unwrap_or_default()
}

fn tab_siblings(session: &Session, tab: u64) -> Vec<u64> {
    session
        .projects
        .iter()
        .flat_map(|p| &p.workspaces)
        .find(|w| w.tabs.iter().any(|t| t.id == tab))
        .map(|w| w.tabs.iter().map(|t| t.id).collect())
        .unwrap_or_default()
}

fn drop_command(session: &Session, dragged: Target, target: Target) -> Option<Vec<String>> {
    match (dragged, target) {
        (Target::Project(p), Target::Group(g)) => Some(into_group(p, g)),
        (Target::Project(p), Target::Project(q)) => project_drop(session, p, q),
        (Target::Group(a), Target::Group(_) | Target::Project(_)) => group_drop(session, a, target),
        (Target::Workspace(_), Target::Workspace(b)) => within(&workspace_siblings(session, b), dragged, b),
        (Target::Tab(_), Target::Tab(b)) => within(&tab_siblings(session, b), dragged, b),
        _ => None,
    }
}

fn rename_placeholder(what: &Renaming) -> &'static str {
    match what {
        Renaming::Here(Target::Group(_)) => "group name",
        Renaming::Here(Target::Project(_)) => "empty: the folder's name",
        Renaming::Here(Target::Workspace(_)) | Renaming::There(_) => "empty: the branch's name",
        Renaming::Here(Target::Tab(_)) => "empty: the program's name",
        Renaming::Agent(_) => "empty: automatic title",
        Renaming::Bot(_) => "bot name",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Renamed {
    Args(Vec<String>),
    There(Aim, String),
    Bot(String, String),
    Agent(super::agents::AgentEdit, String),
}

pub(super) fn renamed(what: Renaming, initial: &str, text: &str) -> Option<Renamed> {
    let text = text.trim();
    if text == initial && !matches!(what, Renaming::Agent(_)) {
        return None;
    }
    match what {
        Renaming::Here(Target::Group(_)) | Renaming::Bot(_) if text.is_empty() => None,
        Renaming::Here(target) => Some(Renamed::Args(cmd(&["rename", target.flag(), &target.id().to_string(), text]))),
        Renaming::There(aim) => Some(Renamed::There(aim, text.to_string())),
        Renaming::Agent(edit) => Some(Renamed::Agent(edit, text.to_string())),
        Renaming::Bot(id) => Some(Renamed::Bot(id, text.to_string())),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GoneEnd {
    Leave,
    GiveKeysBack,
    DropOnly,
}

pub(super) fn gone_end(gone: bool, field_has_keys: bool) -> GoneEnd {
    match (gone, field_has_keys) {
        (false, _) => GoneEnd::Leave,
        (true, true) => GoneEnd::GiveKeysBack,
        (true, false) => GoneEnd::DropOnly,
    }
}

pub(crate) fn rename_gone(what: &Renaming, list: &[Bot]) -> bool {
    matches!(what, Renaming::Bot(id) if !list.iter().any(|bot| bot.id == *id))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EndEdit {
    Blur,
    Cancel,
    Submit,
}

fn finish_draft<Field>(
    active: &mut Option<Rename<Field>>,
    source: impl FnOnce(&Field) -> bool,
    end: EndEdit,
    text: impl FnOnce(&Field) -> String,
) -> Option<(Option<Renamed>, bool)> {
    if !source(&active.as_ref()?.field) {
        return None;
    }
    let draft = active.take()?;
    let send = (end == EndEdit::Submit).then(|| renamed(draft.what, &draft.initial, &text(&draft.field))).flatten();
    Some((send, end != EndEdit::Blur))
}

impl Root {
    pub(crate) fn set_folded(&mut self, fold: Fold, collapsed: bool) {
        let Some(command) = self.side.fold_request(fold, collapsed, self.session.get_mut().as_mut()) else {
            return;
        };
        let tx = self.tx.clone();
        self.own.queue.cmd_then(command, move |result| {
            let _ = tx.unbounded_send(Msg::Folded(fold, collapsed, result.err().map(|e| e.to_string())));
        });
    }

    pub(crate) fn fold_answered(&mut self, fold: Fold, collapsed: bool, error: Option<&str>, cx: &mut Context<Self>) {
        self.side.answer_fold(fold, collapsed, error.is_none(), self.session.get_mut().as_mut());
        if let Some(error) = error {
            self.say(error, cx);
        }
    }

    fn current_name(&self, target: Target) -> Option<String> {
        let session = self.session.as_ref()?;
        let projects = &session.projects;
        let workspaces = || projects.iter().flat_map(|p| &p.workspaces);
        match target {
            Target::Group(id) => session.groups.iter().find(|g| g.id == id).map(|g| g.name.clone()),
            Target::Project(id) => {
                projects.iter().find(|p| p.id == id).map(|p| p.custom_name.clone().unwrap_or(p.name.clone()))
            }
            Target::Workspace(id) => {
                workspaces().find(|w| w.id == id).map(|w| w.custom_name.clone().unwrap_or(w.name.clone()))
            }
            Target::Tab(id) => workspaces()
                .flat_map(|w| &w.tabs)
                .find(|t| t.id == id)
                .map(|t| t.custom_name.clone().unwrap_or(t.name.clone())),
        }
    }

    pub(crate) fn start_rename(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let Some(initial) = self.current_name(target) else { return };
        self.open_rename(Renaming::Here(target), initial, window, cx);
    }

    pub(super) fn open_rename(&mut self, what: Renaming, initial: String, window: &mut Window, cx: &mut Context<Self>) {
        let field = cx.new(|cx| {
            let mut f = TextField::new(rename_placeholder(&what), cx);
            f.set_text(initial.clone(), cx);
            f
        });
        let id = field.entity_id();
        let on_blur = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.end_rename(Some(id), EndEdit::Blur, window, cx);
        };
        let blur =
            matches!(what, Renaming::Agent(_)).then(|| cx.on_blur(&field.read(cx).focus_handle(cx), window, on_blur));
        cx.subscribe_in(&field, window, |this, source, event, window, cx| {
            let end = match event {
                TextFieldEvent::Submit => EndEdit::Submit,
                TextFieldEvent::Cancel => EndEdit::Cancel,
                TextFieldEvent::Changed => return,
            };
            this.end_rename(Some(source.entity_id()), end, window, cx);
        })
        .detach();
        window.focus(&field.read(cx).focus_handle(cx));
        self.side.rename = Some(Rename { what, field, initial, _blur: blur });
        cx.notify();
    }

    pub(crate) fn finish_rename(&mut self, save: bool, window: &mut Window, cx: &mut Context<Self>) {
        let end = if save { EndEdit::Submit } else { EndEdit::Cancel };
        self.end_rename(None, end, window, cx);
    }

    fn end_rename(
        &mut self,
        source: Option<gpui::EntityId>,
        end: EndEdit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let owns = |field: &gpui::Entity<TextField>| source.is_none_or(|id| id == field.entity_id());
        let Some((sent, keys_back)) = finish_draft(&mut self.side.rename, owns, end, |f| f.read(cx).text()) else {
            return;
        };
        if let Some(sent) = sent {
            self.send_renamed(sent, cx);
        }
        if keys_back {
            window.focus(&self.keys_rest(cx));
        }
        cx.notify();
    }

    fn send_renamed(&mut self, sent: Renamed, cx: &mut Context<Self>) {
        match sent {
            Renamed::Args(args) => self.act(args),
            Renamed::There(aim, name) => {
                self.store.update(cx, |s, cx| s.act_on_machine(aim, MachineAct::Rename(name), cx));
            }
            Renamed::Agent(edit, name) => self.side.personal.rename(&edit, &name),
            Renamed::Bot(id, name) => self.store.update(cx, |s, cx| s.rename_bot(&id, &name, cx)),
        }
    }

    pub(super) fn start_bot_rename(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.store.read(cx).bots.find(id).map(|bot| bot.name.clone()) else { return };
        self.open_rename(Renaming::Bot(id.to_string()), name, window, cx);
    }

    pub(crate) fn end_gone_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rename) = self.side.rename.as_ref() else { return };
        let gone = match &rename.what {
            Renaming::Agent(edit) => !self.side.personal.current(edit) || !self.agent_edit_visible(edit, cx),
            what => rename_gone(what, &self.store.read(cx).bots.list),
        };
        let focused = rename.field.read(cx).focus_handle(cx).is_focused(window);
        match gone_end(gone, focused) {
            GoneEnd::Leave => {}
            GoneEnd::GiveKeysBack => self.end_rename(None, EndEdit::Cancel, window, cx),
            GoneEnd::DropOnly => self.end_rename(None, EndEdit::Blur, window, cx),
        }
    }

    pub(crate) fn drop_on(&mut self, dragged: Target, target: Target) {
        let Some(session) = self.session.as_ref() else { return };
        if let Some(args) = drop_command(session, dragged, target) {
            self.own.queue.cmd(args);
        }
    }
}

#[cfg(test)]
mod tests;
