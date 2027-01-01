use gpui::{
    Context, Div, InteractiveElement, MouseButton, MouseDownEvent, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};

use super::look::Look;
use super::machine_rows::{DOWN_OPACITY, machine_tag, pick_on_click, row_end};
use super::rows::{End, chevron, hover_button, hover_listener, room};
use super::workspace::agent_details;
use crate::app::Root;
use crate::model::machines::HereTag;
use crate::model::{MachinePlace, ThereAgent, ThereRow};
use crate::theme::colours;
use crate::ui;

const INDENT: f32 = 12.;
const FOLD: f32 = 10.;
const GAP: f32 = 4.;
const EDGES: f32 = 22.;
const ROW_SIDES: f32 = 12.;
const LEAD: f32 = FOLD + 14. + 3. * GAP;
const MIN_PLACE: f32 = 16.;
const ATTENTION: f32 = 14.;
const CHAR: f32 = 6.;
const TAG_ICON: f32 = 14.;
const TAG_LEAST_CHARS: usize = 3;

pub(super) struct ThereListing {
    pub place: Option<MachinePlace>,
    pub now: i64,
    pub card: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fit {
    attention: bool,
    hidden: bool,
    machine: bool,
}

impl Fit {
    fn any(self) -> bool {
        let Self { attention, hidden, machine } = self;
        attention || hidden || machine
    }
}

fn chars_wide(chars: usize) -> f32 {
    f32::from(u16::try_from(chars).unwrap_or(u16::MAX)) * CHAR
}

fn indent(depth: usize) -> f32 {
    f32::from(u16::try_from(depth).unwrap_or(u16::MAX)) * INDENT
}

fn fit_tags(width: f32, attention: bool, hidden: usize, machine: &str) -> Fit {
    let mut left = (width - ROW_SIDES - LEAD - MIN_PLACE).min(width / 2.) + GAP;
    let mut take = |wanted: bool, size: f32| {
        let fits = wanted && size + GAP <= left;
        if fits {
            left -= size + GAP;
        }
        fits
    };
    let attention = take(attention, ATTENTION);
    let machine = take(true, TAG_ICON + chars_wide(machine.chars().count().min(TAG_LEAST_CHARS)));
    let hidden = take(machine && hidden > 0, chars_wide(1 + hidden.to_string().len()));
    Fit { attention, hidden, machine }
}

fn end_fit(card: f32, depth: usize, attention: bool, hidden: usize, name: &str) -> Fit {
    fit_tags(card - EDGES - indent(depth), attention, hidden, name)
}

pub(super) fn local_figures(tag: Option<&HereTag>, card: f32, depth: usize, folded_children: usize) -> (bool, bool) {
    let Some(tag) = tag else { return (folded_children > 0, false) };
    let fit = end_fit(card, depth, false, folded_children, &tag.name);
    (fit.hidden, fit.machine)
}

fn hover_cap(card: f32, depth: usize, buttons: u8) -> f32 {
    ((card - EDGES - indent(depth)) / 2. - room(buttons)).max(0.)
}

pub(super) fn tagged_end(end: End, hovered: bool, card: f32, depth: usize) -> Div {
    row_end(end, hovered).when(hovered, |d| d.max_w(px(hover_cap(card, depth, end.buttons))))
}

fn there_line(row: &ThereRow<'_>, place: Option<String>, look: &Look, now: i64) -> String {
    let ThereAgent { seen, pane, .. } = row.agent;
    let what = seen.pane_note(pane, now).unwrap_or_else(|| agent_details(pane, None, None, look));
    place.into_iter().chain([what]).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn hidden_alert<'a>(row: &'a ThereRow<'_>, flows: &crate::model::agent_flows::AgentFlows) -> Option<&'a str> {
    let key = crate::model::PaneKey::there(row.agent.seen, row.agent.pane.id);
    let summary = flows.summary(&key).and_then(|team| team.attention.as_deref());
    row.attention().filter(|alert| crate::model::status_rank(Some(alert)) > crate::model::status_rank(summary))
}

fn trailing_badge<'a>(
    row: &'a ThereRow<'_>,
    flows: &crate::model::agent_flows::AgentFlows,
    personal: &super::agents::Personal,
    lit: bool,
) -> Option<super::agents::Badge<'a>> {
    let key = crate::model::PaneKey::there(row.agent.seen, row.agent.pane.id);
    let alert = hidden_alert(row, flows)?;
    Some(personal.badge(&key, lit, Some(alert), row.agent.seen.linked()))
}

fn team_place(row: &ThereRow<'_>, waiting: Option<&crate::model::PaneKey>) -> MachinePlace {
    if let Some(crate::model::PaneKey::There(aim)) = waiting
        && let Some(tab) = row.agent.seen.tab_of_pane(aim.pane)
    {
        return MachinePlace::at(row.agent.seen, row.agent.workspace, Some(tab.id));
    }
    row.agent.place()
}

fn row_id(row: &ThereRow<'_>) -> SharedString {
    SharedString::from(format!("section-there-{}", row.fold_aim().key()))
}

fn still_lead(id: SharedString) -> Stateful<Div> {
    div().id(id).w(px(FOLD)).flex_none()
}

fn parent_menu(children: usize) -> bool {
    children > 0
}

fn linked_end(fit: Fit) -> End {
    End { gap: GAP, buttons: 1, figures: fit.any() }
}

fn with_menu(frame: Stateful<Div>, row: &ThereRow<'_>, cx: &mut Context<Root>) -> Stateful<Div> {
    let parent = parent_menu(row.children);
    let aim = row.fold_aim();
    frame.on_mouse_down(
        MouseButton::Right,
        cx.listener(move |this, e: &MouseDownEvent, window, cx| {
            this.open_there_agent_menu((&aim, parent), e.position, window, cx);
        }),
    )
}

fn menu_button(row: &ThereRow<'_>, gid: &SharedString, cx: &mut Context<Root>) -> Stateful<Div> {
    let aim = row.fold_aim();
    let parent = parent_menu(row.children);
    let id = SharedString::from(format!("{gid}-menu"));
    hover_button(id, gid.clone(), "⋯", 0).on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, e: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            this.open_there_agent_menu((&aim, parent), e.position, window, cx);
        }),
    )
}

impl Root {
    pub(super) fn there_agent(
        &self,
        row: &ThereRow<'_>,
        place: Option<String>,
        listing: &ThereListing,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, SharedString) {
        let ThereAgent { seen, tab, pane, .. } = row.agent;
        let gid = row_id(row);
        let lit = listing.place.as_ref().is_some_and(|shown| row.lit_by(shown));
        let key = crate::model::PaneKey::there(seen, pane.id);
        let what = self.agent_edit(key.clone(), "section-agent");
        let title =
            self.agent_title_for(&key, pane.collapsed, || pane.agent_title().unwrap_or_else(|| tab.name.clone()));
        let line = there_line(row, place, &self.side.look.current, listing.now);
        let line = self.side.flows.details(&key, line);
        let status = self.side.flows.status(&key, pane.status.as_deref());
        if seen.pane_note_counts() {
            self.parts.counted.set(true);
        }
        let frame = self
            .side
            .personal
            .row(&key, gid.clone(), lit)
            .children(self.loading_probe(&key, cx))
            .group(gid.clone())
            .gap(px(GAP))
            .ml(px(indent(row.depth)))
            .px(px(6.))
            .py(px(3.))
            .when(!seen.linked(), |d| d.opacity(DOWN_OPACITY))
            .child(self.there_fold(row, &gid, cx))
            .child(self.side.personal.badge(&key, lit, status, seen.linked()).draw(&self.parts.spots))
            .child(self.agent_label(&what, title.clone(), line, lit))
            .child(self.there_agent_end(row, (listing.card, lit), &gid, cx))
            .on_hover(hover_listener(gid, cx));
        if self.rename_field(&what).is_some() {
            return (frame, title);
        }
        let frame = with_menu(frame, row, cx);
        let waiting = self.side.flows.summary(&key).and_then(|t| t.waiting.as_ref());
        (pick_on_click(frame, team_place(row, waiting), cx), title)
    }

    fn there_fold(&self, row: &ThereRow<'_>, gid: &SharedString, cx: &mut Context<Self>) -> Stateful<Div> {
        let id = SharedString::from(format!("{gid}-fold"));
        if row.children == 0
            || self.side.flows.loading(&crate::model::PaneKey::there(row.agent.seen, row.agent.pane.id))
        {
            return still_lead(id);
        }
        let aim = row.fold_aim();
        if self.store.read(cx).folding_on_machine(&aim) {
            let spin = ui::spinner(SharedString::from(format!("{gid}-folding")), FOLD, colours::faint());
            return still_lead(id)
                .child(spin)
                .on_mouse_down(MouseButton::Left, |_: &MouseDownEvent, _, cx| cx.stop_propagation());
        }
        let key = crate::model::PaneKey::there(row.agent.seen, row.agent.pane.id);
        let folded = row.agent.pane.collapsed || self.side.flows.held(&key);
        chevron(id, !folded).w(px(FOLD)).on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                if this.side.flows.expand(&key) {
                    cx.notify();
                    return;
                }
                this.store.update(cx, |s, cx| s.fold_on_machine(aim.clone(), cx));
            }),
        )
    }

    fn there_agent_end(
        &self,
        row: &ThereRow<'_>,
        (card, lit): (f32, bool),
        gid: &SharedString,
        cx: &mut Context<Self>,
    ) -> Div {
        let seen = row.agent.seen;
        let key = crate::model::PaneKey::there(seen, row.agent.pane.id);
        let attention = trailing_badge(row, &self.side.flows, &self.side.personal, lit);
        let hidden = if self.side.flows.loading(&key) { 0 } else { row.hidden.len() };
        let fit = end_fit(card, row.depth, attention.is_some(), hidden, &seen.name);
        let end = linked_end(fit);
        let hovered = self.row_hovered(gid);
        tagged_end(end, hovered, card, row.depth)
            .when_some(attention.filter(|_| fit.attention), |d, badge| d.child(badge.draw(&self.parts.spots)))
            .when(fit.hidden, |d| d.child(ui::dim(format!("+{hidden}")).flex_none()))
            .when(fit.machine, |d| d.child(machine_tag(seen)))
            .when(hovered, |d| d.child(menu_button(row, gid, cx)))
    }
}

#[cfg(test)]
mod tests;
