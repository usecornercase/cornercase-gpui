mod actions;
mod agents;
mod arrange;
mod bot_menu;
mod bots;
mod folds;
mod forms;
pub(crate) mod key;
mod look;
mod machine_acts;
mod machine_agents;
mod machine_rows;
mod menus;
mod opening;
pub(crate) mod order;
pub(crate) mod rail;
mod rows;
mod sections;
mod tab_rows;
mod workspace;

use std::rc::{Rc, Weak};

use gpui::{
    App, AppContext as _, ClickEvent, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, Render, SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::app::frame::{self, Frame};
use crate::app::part::{self, Drawn};
use crate::app::{GAP, Root, TITLEBAR_HEIGHT};
use crate::context_menu::Menu;
use crate::dialogs;
use crate::keymap::{Command, with_keys};
use crate::model::{Aim, MachinePlace, Section, Session};
use crate::platform::Os;
use crate::store::Store;
use crate::theme::{colours, radius};
use crate::ui::{self, Icon, TextField};

pub(crate) use crate::store::args as cmd;
pub(crate) use folds::Fold;
pub(crate) use forms::{AgentCloseThere, CloseAgent, agent_checked, close_agent, close_agent_there};
pub(crate) use look::{Arrangement, Look};
pub(crate) use machine_rows::status_of;
pub(crate) use menus::{copy_path_item, mark_label, path_items};
pub(crate) use rows::rename_box;

const MARK: f32 = 1.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Group(u64),
    Project(u64),
    Workspace(u64),
    Tab(u64),
}

impl Target {
    pub(crate) fn id(self) -> u64 {
        match self {
            Target::Group(id) | Target::Project(id) | Target::Workspace(id) | Target::Tab(id) => id,
        }
    }

    pub(crate) fn flag(self) -> &'static str {
        match self {
            Target::Group(_) => "--group",
            Target::Project(_) => "--project",
            Target::Workspace(_) => "--workspace",
            Target::Tab(_) => "--tab",
        }
    }

    fn same_kind(self, other: Target) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

#[derive(Clone)]
pub(crate) struct Dragged {
    pub target: Target,
    pub label: SharedString,
}

const DRAG_NAME_MAX: f32 = 240.;

struct DragPreview {
    label: SharedString,
    _lifetime: Option<Rc<()>>,
}

impl DragPreview {
    fn for_agent(label: SharedString) -> (Self, Weak<()>) {
        let lifetime = Rc::new(());
        let weak = Rc::downgrade(&lifetime);
        (Self { label, _lifetime: Some(lifetime) }, weak)
    }
}

impl Render for DragPreview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        ui::glass::dragged()
            .flex()
            .px(px(10.))
            .py(px(4.))
            .text_size(px(12.))
            .child(ui::one_line(self.label.clone()).widest(px(DRAG_NAME_MAX)))
    }
}

pub(crate) fn draggable(el: Stateful<Div>, target: Target, label: impl Into<SharedString>) -> Stateful<Div> {
    let dragged = Dragged { target, label: label.into() };
    el.on_drag(dragged, |d: &Dragged, _, _, cx: &mut App| {
        cx.new(|_| DragPreview { label: d.label.clone(), _lifetime: None })
    })
}

pub(crate) struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        ui::glass::popover()
            .max_w(px(360.))
            .px(px(9.))
            .py(px(6.))
            .text_size(px(12.))
            .text_color(colours::text())
            .child(self.0.clone())
    }
}

pub(crate) fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Renaming {
    Here(Target),
    There(Aim),
    Bot(String),
    Agent(agents::AgentEdit),
}

pub(crate) struct Rename<Field = Entity<TextField>> {
    pub what: Renaming,
    pub field: Field,
    _blur: Option<gpui::Subscription>,
    initial: String,
}

#[derive(Default)]
pub(crate) struct SideState {
    pub menu: Option<Menu>,
    pub rename: Option<Rename>,
    pub folds: folds::Folds,
    pub there_folds: machine_rows::ThereFolds,
    pub(crate) agent_order: agents::AgentOrder,
    pub(crate) flow_focus: menus::FlowFocus,
    pub(crate) flows: crate::model::agent_flows::AgentFlows,
    pub(crate) personal: agents::Personal,
    agent_preview: Weak<()>,
    pub look: look::Looks,
    pub sizes: arrange::Sizes,
    pub hovered: Option<SharedString>,
    pub strip: crate::tabs::TabStrip,
    pub machine_place: Option<MachinePlace>,
    pub bot: Option<crate::model::bots::BotKey>,
    pub bots: bool,
    pub aside: bool,
}

impl SideState {
    pub(crate) fn dragging_agent(&self, gpui_drag: bool) -> bool {
        gpui_drag && self.agent_preview.strong_count() > 0
    }

    pub(crate) fn cancel_agent_drag(&mut self, window: &mut Window, cx: &mut App) {
        if self.dragging_agent(cx.has_active_drag()) {
            cx.stop_active_drag(window);
        }
        self.agent_preview = Weak::new();
    }
}

impl Root {
    pub(crate) fn render_sidebar(&self, window_frame: Frame) -> impl IntoElement + use<> {
        div()
            .w(px(self.sidebar_extent()))
            .h_full()
            .flex_none()
            .relative()
            .flex()
            .flex_col()
            .pb(px(GAP))
            .child(frame::title_row(title_strip(Os::CURRENT), window_frame))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .child(part::cached(&self.parts.sidebar))
                    .child(div().absolute().inset_0().child(self.parts.orbit_layer.clone())),
            )
    }

    pub(crate) fn sidebar_part(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Drawn {
        self.parts.spots.clear();
        let element = self.sidebar_cards(cx).size_full().into_any_element();
        Drawn { element, counted: self.parts.counted.take() }
    }

    fn loading_probe(&self, key: &crate::model::PaneKey, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let ticket = self.side.flows.loading_ticket(key)?;
        let root = cx.weak_entity();
        Some(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    if !bounds.intersects(&window.content_mask().bounds) {
                        return;
                    }
                    window.on_next_frame(move |_, cx| {
                        let _ = root.update(cx, |this, cx| this.team_painted(ticket, cx));
                    });
                },
            )
            .absolute()
            .inset_0(),
        )
    }

    fn team_painted(&mut self, ticket: u64, cx: &mut Context<Self>) {
        if self.side.flows.after_paint(ticket) {
            cx.notify();
        }
    }

    fn sidebar_header(&self, cx: &mut Context<Self>) -> Div {
        let tags = self.session.as_ref().map(Session::projects_tags).unwrap_or_default();
        let button = projects_button(cx);
        self.titled(Section::Projects, tags, Some(button), cx)
    }

    pub(crate) fn sidebar_extent(&self) -> f32 {
        if self.side.look.current.layout() == Arrangement::SideBySide {
            self.pair_width.size()
        } else {
            self.sidebar_width.size()
        }
    }
}

fn card() -> Div {
    div()
        .relative()
        .flex_1()
        .flex()
        .flex_col()
        .rounded(px(radius::card()))
        .bg(colours::surface())
        .border_1()
        .border_color(colours::border())
        .child(ui::glass::wash().rounded_t(px(radius::card() - 1.)))
}

fn mark_lead(os: Os) -> (f32, f32) {
    match os {
        Os::Mac => (0., 34.),
        Os::Linux | Os::Windows => {
            let rail = rail::COLUMN;
            (-rail, (rail - ui::brand::mark_size(MARK)) / 2.)
        }
    }
}

pub(crate) fn tabs_lead(os: Os) -> f32 {
    match os {
        Os::Mac => mark_lead(Os::Mac).1,
        Os::Linux | Os::Windows => 0.,
    }
}

pub(crate) fn corner(os: Os, window_frame: Frame) -> Option<Div> {
    if os == Os::Mac {
        return None;
    }
    let (pull, lead) = mark_lead(os);
    let strip = div()
        .absolute()
        .top_0()
        .left(px(pull))
        .w(px(rail::COLUMN))
        .h(px(TITLEBAR_HEIGHT))
        .flex()
        .items_center()
        .pl(px(lead))
        .child(ui::brand::mark(MARK, false));
    Some(frame::title_row(strip, window_frame))
}

fn title_strip(os: Os) -> Div {
    let (pull, lead) = mark_lead(os);
    div()
        .h(px(TITLEBAR_HEIGHT))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.))
        .when(pull != 0., |d| d.ml(px(pull)))
        .pl(px(lead))
        .child(ui::brand::mark(MARK, false))
        .child(ui::brand::wordmark(13.))
}

fn section_head(title: &'static str, button: impl IntoElement) -> Div {
    head_row(20., div(), title, button)
}

fn title_label(title: impl IntoElement) -> Div {
    div().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(colours::muted()).child(title)
}

fn head_row(left: f32, lead: impl IntoElement, title: &'static str, button: impl IntoElement) -> Div {
    let title = title_label(title);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .pl(px(left))
        .pr(px(12.))
        .pt(px(8.))
        .pb(px(6.))
        .child(div().flex().items_center().child(lead).child(title))
        .child(button)
}

fn projects_button(cx: &mut Context<Root>) -> Stateful<Div> {
    ui::tool_button("sidebar-new", Icon::Plus, 24., false)
        .tooltip(|window, cx| tip(menus::projects_tip(Store::get(cx).read(cx).making().as_ref()))(window, cx))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, e: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                let making = this.store.read(cx).making();
                this.open_menu(e.position, menus::projects_menu(making.as_ref()), window, cx);
            }),
        )
}

fn list_end(cx: &mut Context<Root>) -> impl IntoElement + use<> {
    div()
        .id("sidebar-end")
        .flex_1()
        .min_h(px(40.))
        .drag_over::<Dragged>(|s, d, _, _| match d.target {
            Target::Project(_) | Target::Group(_) => s.bg(colours::accent_soft()),
            _ => s,
        })
        .on_drop(cx.listener(|this, d: &Dragged, _, _| match d.target {
            Target::Project(id) => this.own.queue.cmd(actions::ungroup(id)),
            Target::Group(_) => this.own.queue.cmd(actions::place_args(d.target, order::Place::End)),
            _ => {}
        }))
}

fn sidebar_footer(cx: &mut Context<Root>) -> impl IntoElement + use<> {
    div()
        .flex()
        .gap(px(8.))
        .px(px(12.))
        .pt(px(8.))
        .pb(px(12.))
        .child(
            ui::labelled_button("new-workspace", Icon::Plus, "Workspace", false)
                .tooltip(tip(with_keys("New workspace", Command::NewWorkspace)))
                .on_click(cx.listener(|_, _: &ClickEvent, window, cx| dialogs::new_workspace(None, window, cx))),
        )
        .child(
            ui::labelled_button("start-agent", Icon::Agent, "Agent", true)
                .tooltip(tip(with_keys("Start an agent", Command::StartAgent)))
                .on_click(cx.listener(|_, _: &ClickEvent, window, cx| dialogs::start_agent(window, cx))),
        )
}

#[cfg(test)]
mod tests;
