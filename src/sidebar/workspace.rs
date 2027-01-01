use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Context, Div, FontWeight, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, Rgba, SharedString, Stateful, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};

use super::look::Look;
use super::machine_agents::{local_figures, tagged_end};
use super::machine_rows::tag_of;
use super::rows::{
    End, Listing, chevron, drop_target, hover_button, hover_listener, name_label, nested, row_actions, row_base,
    trailing,
};
use super::{Fold, Target, draggable, forms, tip};
use crate::app::Root;
use crate::dialogs;
use crate::model::machines::HereTag;
use crate::model::{AgentRow, PaneInfo, PaneKey, PullRequest, Session, Shown, Workspace};
use crate::theme::colours;
use crate::ui;
use crate::ui::orbits;

fn pull_tip(pr: &PullRequest) -> String {
    let mut text = format!("{} {}\n{}", pr.reference(), pr.title, pr.summary());
    if !pr.failed.is_empty() {
        text.push_str("\nfailed: ");
        text.push_str(&pr.failed.join(", "));
    }
    text
}

pub(super) fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

fn workspace_detail(ws: &Workspace, look: &WorkspaceLook) -> Vec<AnyElement> {
    let mut detail: Vec<AnyElement> = Vec::new();
    if let Some(branch) = ws.branch.as_deref().filter(|b| *b != ws.name) {
        detail.push(div().child(ui::one_line(branch.to_string())).into_any_element());
    }
    if let Some(ch) = ws.changes.as_ref().filter(|c| c.files > 0) {
        detail.push(
            div()
                .flex()
                .gap(px(3.))
                .child(div().text_color(colours::done()).child(format!("+{}", ch.added)))
                .child(div().text_color(colours::failed()).child(format!("−{}", ch.removed)))
                .into_any_element(),
        );
    }
    let agents = ws.tabs.iter().filter(|t| t.agent_pane().is_some()).count();
    if look.collapsed || !look.lists_tabs {
        detail.push(div().child(plural(ws.tabs.len(), "tab")).into_any_element());
    }
    if agents > 0 && look.collapsed {
        detail.push(div().child(plural(agents, "agent")).into_any_element());
    }
    if let Some(n) = ws.closed_agents.filter(|n| *n > 0) {
        detail.push(div().child(format!("{n} closed")).into_any_element());
    }
    let exited = ws.exited_roles().len();
    if exited > 0 {
        detail.push(div().text_color(colours::waiting()).child(format!("{exited} exited")).into_any_element());
    }
    detail
}

fn pull_request_tags(ws: &Workspace) -> Option<Div> {
    let pr = ws.pull_request.as_ref()?;
    let id = ws.id;
    let tag = |key: &str, text: String, colour: Rgba| {
        div()
            .id(SharedString::from(format!("ws-{key}-{id}")))
            .flex_none()
            .text_color(colour)
            .cursor_pointer()
            .child(text)
            .tooltip(tip(pull_tip(pr)))
            .on_click(move |_: &ClickEvent, window, cx| {
                cx.stop_propagation();
                dialogs::pull_request(id, window, cx);
            })
    };
    let (text, colour, crossed) = dialogs::pull_tag(pr);
    let stack = dialogs::stack_tag(pr).map(|(text, colour)| tag("stack", text, colour));
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .text_size(px(11.))
            .child(tag("pr", text, colour).when(crossed, Styled::line_through))
            .children(stack),
    )
}

fn shared_tag(ws: &Workspace, session: Option<&Session>) -> Option<Stateful<Div>> {
    let (id, count) = (ws.id, ws.shared_count());
    let session = session.filter(|_| count > 0)?;
    Some(
        div()
            .id(SharedString::from(format!("ws-shared-{id}")))
            .flex_none()
            .text_size(px(11.))
            .text_color(colours::working())
            .cursor_pointer()
            .child(format!("⇄{count}"))
            .tooltip(tip(session.shared_tip(ws)))
            .on_click(move |_: &ClickEvent, window, cx| {
                cx.stop_propagation();
                dialogs::merge_check(id, window, cx);
            }),
    )
}

pub(super) fn detail_row() -> Div {
    div().flex().gap(px(6.)).overflow_hidden().whitespace_nowrap().text_size(px(11.)).text_color(colours::faint())
}

fn detail_line(ws: &Workspace, look: &WorkspaceLook, removing: bool) -> Option<Div> {
    let setup = ws.setup.as_deref().map(|s| match s {
        "running" => ("setup…", colours::working()),
        _ => ("setup failed", colours::failed()),
    });
    let detail = workspace_detail(ws, look);
    if !removing && setup.is_none() && detail.is_empty() {
        return None;
    }
    let line = detail_row()
        .when(removing, |d| d.child(ui::busy(("ws-removing", ws.id), "removing…").text_size(px(11.))))
        .children(setup.map(|(text, colour)| div().text_color(colour).child(text)))
        .children(detail);
    Some(line)
}

#[derive(PartialEq, Eq)]
enum Chosen {
    No,
    Here,
    Below,
}

struct WorkspaceLook {
    chosen: Chosen,
    collapsed: bool,
    lists_tabs: bool,
    has_children: bool,
    label: String,
}

fn workspace_look(ws: &Workspace, listing: &Listing, rows: &[AgentRow<'_>]) -> WorkspaceLook {
    let collapsed = ws.collapsed;
    let child_lit = listing.tabs || rows.iter().any(|r| listing.shown.pane == Some(r.pane.id));
    let chosen = match listing.shown.workspace == Some(ws.id) {
        false => Chosen::No,
        true if collapsed || !child_lit => Chosen::Here,
        true => Chosen::Below,
    };
    WorkspaceLook {
        chosen,
        collapsed,
        lists_tabs: listing.tabs,
        has_children: listing.tabs || !rows.is_empty(),
        label: if ws.worktree { format!("⎇ {}", ws.name) } else { ws.name.clone() },
    }
}

fn workspace_fold(id: u64, look: &WorkspaceLook, cx: &mut Context<Root>) -> Stateful<Div> {
    let fold_id = SharedString::from(format!("ws-fold-{id}"));
    if !look.has_children {
        return div().id(fold_id).w(px(14.)).flex_none();
    }
    let collapsed = look.collapsed;
    chevron(fold_id, !collapsed).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
        cx.stop_propagation();
        this.set_folded(Fold::Workspace(id), !collapsed);
        cx.notify();
    }))
}

impl Root {
    pub(super) fn render_workspace(
        &self,
        ws: &Workspace,
        listing: &Listing,
        siblings: Rc<Vec<u64>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = ws.id;
        let target = Target::Workspace(id);
        let rows = ws.sidebar_rows(&self.side.flows);
        let look = workspace_look(ws, listing, &rows);
        let removing = self.store.read(cx).removing(id);
        let end = self.workspace_end(ws, &look, removing, cx);
        let row = row_base(target, look.chosen == Chosen::Here)
            .gap(px(4.))
            .pl(px(6.))
            .pr(px(8.))
            .py(px(3.))
            .child(workspace_fold(id, &look, cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .child(self.title_line(ws, &look, end))
                    .children(detail_line(ws, &look, removing)),
            );
        let row = if removing {
            row.opacity(0.55).cursor_default()
        } else {
            let row = row_actions(row, target, move |this| this.focus_item("workspace", id), cx);
            drop_target(draggable(row, target, look.label.clone()), target, siblings, cx)
        };
        let children = if look.collapsed { Vec::new() } else { self.workspace_children(ws, listing, &rows, cx) };
        div()
            .flex()
            .flex_col()
            .gap(px(1.))
            .child(row)
            .when(!children.is_empty(), |d| d.child(nested(children)))
            .into_any_element()
    }

    fn workspace_children(
        &self,
        ws: &Workspace,
        listing: &Listing,
        rows: &[AgentRow<'_>],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        if listing.tabs {
            return self.render_tab_rows(ws, listing.shown, cx);
        }
        let place = AgentPlace { scope: "agent", place: None, closable: false, tag: None };
        rows.iter().map(|agent| self.render_agent(agent, listing.shown, &place, cx).0.into_any_element()).collect()
    }

    fn title_line(&self, ws: &Workspace, look: &WorkspaceLook, end: Div) -> Div {
        let chosen = look.chosen != Chosen::No;
        let name = name_label(look.label.clone())
            .min_w(px(0.))
            .text_color(if chosen { colours::text() } else { colours::soft() })
            .when(chosen, |d| d.font_weight(FontWeight::MEDIUM));
        div().flex().items_center().gap(px(5.)).child(self.name_or_rename(Target::Workspace(ws.id), name)).child(end)
    }

    fn workspace_end(&self, ws: &Workspace, look: &WorkspaceLook, removing: bool, cx: &mut Context<Self>) -> Div {
        let status = !look.has_children || look.collapsed;
        let shared = shared_tag(ws, self.session.as_ref()).filter(|_| !removing);
        let figures = ws.pull_request.is_some() || shared.is_some() || ws.behind > 0 || status;
        let end = End { gap: 5., buttons: u8::from(!removing), figures };
        let end = if removing { trailing(end, false) } else { self.row_end(Target::Workspace(ws.id), end, cx) };
        end.children(pull_request_tags(ws))
            .children(shared)
            .when(ws.behind > 0, |d| {
                d.child(
                    div().flex_none().text_size(px(11.)).text_color(colours::muted()).child(format!("↓{}", ws.behind)),
                )
            })
            .when(status, |d| d.child(orbits::badge(ws.loudest(), &self.parts.spots, if removing { 0.55 } else { 1. })))
    }

    pub(crate) fn account_mark(&self, pane: &PaneInfo, cx: &App) -> Option<String> {
        self.side.look.current.account_mark.then(|| self.store.read(cx).accounts.mark(pane)).flatten()
    }

    pub(super) fn started_by(&self, bot: Option<&str>, cx: &App) -> Option<String> {
        self.store.read(cx).started_by(bot)
    }

    fn agent_tab_name(&self, tab: u64) -> String {
        self.session
            .as_ref()
            .and_then(|s| s.projects.iter().flat_map(|p| &p.workspaces).flat_map(|w| &w.tabs).find(|t| t.id == tab))
            .map(|t| t.name.clone())
            .unwrap_or_default()
    }

    pub(super) fn render_agent(
        &self,
        row: &AgentRow<'_>,
        shown: Shown,
        place: &AgentPlace,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, SharedString) {
        let pane = row.pane;
        let id = pane.id;
        let selected = shown.pane == Some(id);
        let key = PaneKey::Here(id);
        let scope = place.scope;
        let what = self.agent_edit(key.clone(), scope);
        let title = self.agent_title_for(&key, pane.collapsed, || {
            pane.agent_title().unwrap_or_else(|| self.agent_tab_name(row.tab))
        });
        let gid = SharedString::from(format!("{}-{id}", place.scope));
        let details = self.side.flows.details(&key, self.agent_line(pane, place, cx));
        let status = self.side.flows.status(&key, pane.status.as_deref());
        let frame = self
            .side
            .personal
            .row(&key, gid.clone(), selected)
            .children(self.loading_probe(&key, cx))
            .group(gid.clone())
            .gap(px(4.))
            .ml(px(12. * f32::from(u16::try_from(row.depth).unwrap_or(u16::MAX))))
            .px(px(6.))
            .py(px(3.))
            .child(agent_fold(row, place.scope, &self.side.flows, cx))
            .child(self.side.personal.badge(&key, selected, status, true).draw(&self.parts.spots))
            .child(self.agent_label(&what, title.clone(), details, selected))
            .child(self.agent_end(row, place, gid.clone(), cx))
            .on_hover(hover_listener(gid, cx));
        if self.rename_field(&what).is_some() {
            return (frame, title);
        }
        let target = self.side.flows.target(&key, row.workspace).unwrap_or(("pane", id));
        let show = cx.listener(move |this, _: &ClickEvent, _, _| this.focus_item(target.0, target.1));
        (frame.on_click(show).when(self.side.flows.menu_available(&key), |d| agent_menu(d, id, scope, cx)), title)
    }

    fn agent_line(&self, pane: &PaneInfo, place: &AgentPlace, cx: &App) -> String {
        let by = self.started_by(pane.bot.as_deref(), cx);
        let details =
            agent_details(pane, self.account_mark(pane, cx).as_deref(), by.as_deref(), &self.side.look.current);
        place.place.iter().cloned().chain([details]).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
    }

    fn agent_end(&self, row: &AgentRow<'_>, place: &AgentPlace, gid: SharedString, cx: &mut Context<Self>) -> Div {
        let id = row.pane.id;
        let key = PaneKey::Here(id);
        let folded =
            self.side.flows.folded(&key, row.pane.collapsed) && !self.side.flows.loading(&key) && row.children > 0;
        let card = if place.tag.is_some() { self.main_card_width() } else { 0. };
        let (count, tag_fits) =
            local_figures(place.tag.as_ref(), card, row.depth, if folded { row.children } else { 0 });
        let close = !self.side.flows.loading(&key) && place.closable && row.pane.agent.is_some();
        let end = End { gap: 4., buttons: if close { 2 } else { 1 }, figures: count || tag_fits };
        let hovered = self.side.flows.menu_available(&key) && self.row_hovered(&gid);
        let frame = match place.tag.as_ref() {
            Some(tag) => {
                tagged_end(end, hovered, card, row.depth).child(tagged_figures(tag, count, tag_fits, row.children))
            }
            None => trailing(end, hovered).when(count, |d| d.child(ui::dim(format!("+{}", row.children)))),
        };
        frame
            .when(hovered && close, |d| d.child(agent_close_button(id, place.scope, gid.clone(), cx)))
            .when(hovered, |d| d.child(agent_menu_button(id, place.scope, gid, cx)))
    }
}

fn tagged_figures(tag: &HereTag, count: bool, tag_fits: bool, hidden: usize) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .overflow_hidden()
        .when(count, |d| d.child(ui::dim(format!("+{hidden}")).flex_none()))
        .when(tag_fits, |d| d.child(tag_of(tag.icon, tag.name.clone())))
}

pub(super) struct AgentPlace {
    pub scope: &'static str,
    pub place: Option<String>,
    pub closable: bool,
    pub tag: Option<HereTag>,
}

fn agent_close_button(id: u64, scope: &str, group: SharedString, cx: &mut Context<Root>) -> Stateful<Div> {
    hover_button(SharedString::from(format!("{scope}-close-{id}")), group, "✕", 1)
        .tooltip(tip("Close agent…"))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |_, _: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                forms::close_agent(id, window, cx);
            }),
        )
}

fn agent_menu_button(id: u64, scope: &'static str, group: SharedString, cx: &mut Context<Root>) -> Stateful<Div> {
    hover_button(SharedString::from(format!("{scope}-menu-{id}")), group, "⋯", 0).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, e: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            this.open_agent_menu((id, scope), e.position, window, cx);
        }),
    )
}

pub(super) fn agent_details<Id>(pane: &PaneInfo<Id>, mark: Option<&str>, by: Option<&str>, look: &Look) -> String {
    let mut details = Vec::from_iter(pane.agent.clone());
    details.extend(pane.role.clone());
    details.extend(by.map(str::to_string));
    details.extend(look.model_of(pane));
    details.extend(mark.map(str::to_string));
    details.extend(look.share_of(pane));
    if pane.subagents > 0 {
        details.push(plural(pane.subagents as usize, "subagent"));
    }
    if pane.resuming {
        details.push("resuming".into());
    }
    if pane.account_restart.is_some() {
        details.push("restarts after this turn".into());
    }
    details.join(" · ")
}

fn agent_menu(frame: Stateful<Div>, id: u64, scope: &'static str, cx: &mut Context<Root>) -> Stateful<Div> {
    frame.on_mouse_down(
        MouseButton::Right,
        cx.listener(move |this, e: &MouseDownEvent, window, cx| {
            this.open_agent_menu((id, scope), e.position, window, cx);
        }),
    )
}

fn agent_fold(
    row: &AgentRow<'_>,
    scope: &str,
    flows: &crate::model::agent_flows::AgentFlows,
    cx: &mut Context<Root>,
) -> Stateful<Div> {
    let id = row.pane.id;
    let fold_id = SharedString::from(format!("{scope}-fold-{id}"));
    if row.children == 0 || flows.loading(&PaneKey::Here(id)) {
        return div().id(fold_id).w(px(10.)).flex_none();
    }
    let folded = flows.folded(&PaneKey::Here(id), row.pane.collapsed);
    chevron(fold_id, !folded).w(px(10.)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
        cx.stop_propagation();
        this.set_folded(Fold::Pane(id), !folded);
        cx.notify();
    }))
}

pub(super) fn name_line(title: impl Into<SharedString>, selected: bool) -> Div {
    div().child(ui::one_line(title)).text_size(px(12.)).text_color(if selected {
        colours::text()
    } else {
        colours::soft()
    })
}

pub(super) fn agent_lines_in(first: impl IntoElement, details: String, colour: Rgba) -> Div {
    let line = div().child(ui::one_line(details)).text_size(px(10.5)).text_color(colour);
    div().flex_1().min_w(px(0.)).flex().flex_col().child(first).child(line)
}

#[cfg(test)]
mod tests;
