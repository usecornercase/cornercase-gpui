mod order;
mod personal;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    AppContext as _, Bounds, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels, SharedString,
    Stateful, StatefulInteractiveElement, Styled, canvas, div, fill, point, px, size,
};

use super::DragPreview;
use super::arrange::divider;
use super::machine_agents::ThereListing;
use super::rows::list_text;
use super::workspace::AgentPlace;
use crate::app::Root;
use crate::model::{AgentRow, Aim, Section, SectionRow, SectionTags, Session, Shown};
use crate::theme::colours;
use crate::ui;

use crate::model::PaneKey;
pub(crate) use order::AgentOrder;
use order::{Edge, Projection, Source};
pub(super) use personal::Badge;
pub(crate) use personal::{AgentEdit, Personal};

struct AgentDrag {
    source: Source,
    title: SharedString,
}

struct ListDrag {
    list: Projection,
    bounds: RefCell<Vec<Bounds<Pixels>>>,
    edge: Cell<Option<Edge>>,
}

impl ListDrag {
    fn new(list: Projection) -> Rc<Self> {
        let bounds = RefCell::new(vec![Bounds::default(); list.rows.len()]);
        Rc::new(Self { list, bounds, edge: Cell::default() })
    }

    fn measure(self: &Rc<Self>, at: usize) -> impl IntoElement + use<> {
        let drag = self.clone();
        canvas(move |bounds, _, _| drag.bounds.borrow_mut()[at] = bounds, |_, (), _, _| {}).absolute().inset_0()
    }

    fn line(self: &Rc<Self>) -> impl IntoElement + use<> {
        let drag = self.clone();
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                if let Some(edge) = drag.edge.take() {
                    let line = line_bounds(edge, &drag.bounds.borrow(), window.content_mask().bounds);
                    window.paint_quad(fill(line, colours::accent()));
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

fn line_bounds(edge: Edge, rows: &[Bounds<Pixels>], viewport: Bounds<Pixels>) -> Bounds<Pixels> {
    let (row, y) = match edge {
        Edge::Before(at) => (rows[at], rows[at].top()),
        Edge::After { target, last } => (rows[target], rows[last].bottom()),
    };
    let height = px(2.).min(viewport.size.height);
    let top = (y - height / 2.).clamp(viewport.top(), viewport.bottom() - height);
    Bounds::new(point(row.left(), top), size(row.size.width, height))
}

pub(crate) fn places_shown<'a>(rows: impl IntoIterator<Item = &'a SectionRow<'a>>) -> impl Iterator<Item = bool> {
    let mut path = Vec::new();
    rows.into_iter().map(move |row| {
        path.truncate(row.depth());
        let shown = row.depth() == 0 || path.last() != Some(&row.workspace());
        path.push(row.workspace());
        shown
    })
}

fn place(session: &Session, workspace: u64) -> Option<String> {
    let (project, ws) = session.workspace(workspace)?;
    Some(if project.workspaces.len() > 1 { format!("{} › {}", project.name, ws.name) } else { project.name.clone() })
}

impl Root {
    pub(super) fn agents_section(&self, folded: bool, cx: &mut Context<Self>) -> Option<Div> {
        let session = self.session.as_ref()?;
        let order = session.project_order();
        let store = self.store.read(cx);
        let leaving = |aim: &Aim| store.machine_leaving(aim);
        let rows = session.section_agents(&order, leaving, &self.side.flows);
        let attention = folded.then(|| session.section_attention(&order, leaving, &self.side.flows)).flatten();
        let list = (!folded).then(|| self.agent_list(session, &rows, cx));
        let title = self.titled(Section::Agents, SectionTags { count: rows.len(), attention }, None, cx);
        let list = list.map(|list| {
            div()
                .id(SharedString::from(format!("sidebar-agents-{}", session.boot)))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(list)
        });
        let line = (self.side.look.current.layout() != super::Arrangement::AgentsOnly).then(divider);
        Some(div().flex().flex_col().children(line).child(title).children(list))
    }

    fn agent_list(&self, session: &Session, rows: &[SectionRow<'_>], cx: &mut Context<Self>) -> Div {
        if rows.is_empty() {
            return ui::note("No agents running.");
        }
        let there = ThereListing {
            place: self.side.machine_place.clone(),
            now: crate::panels::queue::now(),
            card: self.main_card_width(),
        };
        let drag = ListDrag::new(self.side.agent_order.project(&session.boot, rows));
        let visible = drag.list.rows.iter().map(|&at| &rows[at]);
        let items = drag.list.rows.iter().copied().zip(visible.clone().zip(places_shown(visible)));
        list_text(div().relative().flex().flex_col().gap(px(1.)).px(px(10.)).pb(px(4.)))
            .children(items.map(|(at, (row, with_place))| {
                let frame = match row {
                    SectionRow::Here(row) => self.here_agent(session, row, with_place, cx),
                    SectionRow::There(row) => {
                        self.there_agent(row, with_place.then(|| session.there_place(&row.agent)), &there, cx)
                    }
                };
                let key = drag.list.key(at).clone();
                if self.side.flows.loading(&key) || self.rename_field(&self.agent_edit(key, "section-agent")).is_some()
                {
                    return frame.0.child(drag.measure(at));
                }
                drag_agent(frame, at, &drag, cx)
            }))
            .child(drag.line())
    }

    fn here_agent(
        &self,
        session: &Session,
        row: &AgentRow<'_>,
        with_place: bool,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, SharedString) {
        let shown =
            if self.side.machine_place.is_some() || self.side.bots { Shown::default() } else { session.shown() };
        let place = AgentPlace {
            scope: "section-agent",
            place: with_place.then(|| place(session, row.workspace)).flatten(),
            closable: true,
            tag: self.store.read(cx).here_tag(),
        };
        self.render_agent(row, shown, &place, cx)
    }

    pub(super) fn agent_edit_visible(&self, edit: &AgentEdit, cx: &gpui::App) -> bool {
        if self.side.bots || self.side.flows.loading(&edit.key) {
            return false;
        }
        let Some(session) = self.session.as_ref() else {
            return false;
        };
        let shown = self.section_folds(cx).unwrap_or_default();
        let look = &self.side.look.current;
        if edit.scope == "section-agent" {
            if !look.agents() || shown.agents {
                return false;
            }
            let leaving = |aim: &Aim| self.store.read(cx).machine_leaving(aim);
            let visible = session.section_agents(&session.project_order(), leaving, &self.side.flows);
            return visible.iter().any(|r| PaneKey::from(r) == edit.key);
        }
        let PaneKey::Here(id) = edit.key else {
            return false;
        };
        if look.sidebar_tabs() || !look.visibility.1 {
            return false;
        }
        let allowed = |project: &crate::model::Project| match look.layout() {
            super::Arrangement::Tree => {
                !shown.projects
                    && !project.collapsed
                    && !session.groups.iter().any(|g| Some(g.id) == project.group && g.collapsed)
            }
            _ => !shown.workspaces && self.listing(session).shown.project == Some(project.id),
        };
        let open =
            session.projects.iter().filter(|p| allowed(p)).flat_map(|p| &p.workspaces).filter(|ws| !ws.collapsed);
        open.flat_map(|ws| ws.sidebar_rows(&self.side.flows)).any(|row| row.pane.id == id)
    }

    fn drop_agent(&mut self, drag: &AgentDrag, target: &PaneKey, cx: &mut Context<Self>) {
        if self.side.bots
            || !self.side.look.current.agents()
            || self.section_folds(cx).is_some_and(|folds| folds.agents)
        {
            return;
        }
        let Some(session) = self.session.as_ref() else { return };
        let store = self.store.read(cx);
        let rows = session.section_agents(&session.project_order(), |aim| store.machine_leaving(aim), &self.side.flows);
        let list = self.side.agent_order.project(&session.boot, &rows);
        if self.side.agent_order.move_agent(&list, &drag.source, target) {
            cx.notify();
        }
    }
}

fn drag_agent(
    (row, title): (Stateful<Div>, SharedString),
    at: usize,
    drag: &Rc<ListDrag>,
    cx: &Context<Root>,
) -> Stateful<Div> {
    let root = cx.weak_entity();
    let source = drag.list.source(at);
    let key = drag.list.key(at).clone();
    let over = drag.clone();
    row.child(drag.measure(at))
        .on_drag(AgentDrag { source, title }, move |drag, _, _, cx| {
            let (preview, lifetime) = DragPreview::for_agent(drag.title.clone());
            let _ = root.update(cx, |this, _| this.side.agent_preview = lifetime);
            cx.new(|_| preview)
        })
        .drag_over::<AgentDrag>(move |style, drag, _, _| {
            let landing = over.list.landing(&drag.source, over.list.key(at));
            over.edge.set(landing.map(|land| land.edge));
            style
        })
        .on_drop(cx.listener(move |this, drag: &AgentDrag, _, cx| this.drop_agent(drag, &key, cx)))
}

#[cfg(test)]
mod tests;
