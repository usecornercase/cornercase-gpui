use gpui::{
    App, ClickEvent, Context, Div, FocusHandle, InteractiveElement as _, ParentElement as _, ScrollHandle,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::{BotForm, Mode, revealed};
use crate::model::bots::{LOOKS, LookRow, Mood, Pick};
use crate::store::Store;
use crate::theme::{colours, radius};
use crate::ui::picker::reveals;
use crate::ui::{self, press};

const HERO: f32 = 68.;
const TILE_FACE: f32 = 34.;
const TILE: f32 = 58.;
const LABEL: &str = "Look";
const TILES: usize = LOOKS.len() + 1;

pub(super) struct LookPicker {
    pick: Pick,
    stops: [FocusHandle; TILES],
    strip: ScrollHandle,
    keyed: Option<usize>,
    due: bool,
}

fn pick_at(at: usize) -> Pick {
    if at == 0 { Pick::Default } else { Pick::Look(at - 1) }
}

fn tile_of(pick: Pick) -> usize {
    match pick {
        Pick::Default => 0,
        Pick::Look(at) => at + 1,
    }
}

fn stop_name(at: usize) -> SharedString {
    SharedString::from(format!("bot-form-look-{at}"))
}

impl LookPicker {
    pub(super) fn new(mode: &Mode, cx: &mut App) -> Self {
        let pick = match mode {
            Mode::New => Pick::Default,
            Mode::Edit(editing) => Pick::of(editing.before.look.as_deref()),
        };
        let strip = ScrollHandle::new();
        strip.scroll_to_item(tile_of(pick));
        Self { pick, stops: std::array::from_fn(|_| cx.focus_handle()), strip, keyed: None, due: false }
    }
}

impl BotForm {
    fn face_id(&self, cx: &App) -> String {
        match &self.mode {
            Mode::Edit(editing) => editing.id.clone(),
            Mode::New => self.name.read(cx).text().trim().to_string(),
        }
    }

    pub(super) fn hero(&self, cx: &App) -> Div {
        let id = self.face_id(cx);
        let face = ui::botijo::face("bot-form-face", &id, self.look.pick.drawn(&id), Mood::Idle, HERO);
        div().flex().justify_center().pb(px(4.)).child(face)
    }

    pub(super) fn look_sent(&self, cx: &App) -> Option<String> {
        let row = Store::get(cx).read(cx).bot_look_row();
        match self.mode {
            Mode::New => self.look.pick.sent(&row),
            Mode::Edit(_) => self.look.pick.resent(&row),
        }
    }

    pub(super) fn look_reveal(&mut self, window: &Window) {
        let now = self.look.stops.iter().position(|handle| handle.is_focused(window));
        if let Some(at) = now.filter(|at| Some(*at) != self.look.keyed) {
            self.look.strip.scroll_to_item(at);
        }
        self.look.due = reveals(now.is_some(), self.look.keyed.is_some(), false);
        self.look.keyed = now;
    }

    fn look_pressed(&mut self, event: &ClickEvent, at: usize, cx: &mut Context<Self>) {
        if press::pressed(event, &stop_name(at)) {
            self.look.pick = pick_at(at);
            self.look.strip.scroll_to_item(at);
            self.changed(cx);
        }
    }

    pub(super) fn look_field(&self, cx: &mut Context<Self>) -> Div {
        let body = match Store::get(cx).read(cx).bot_look_row() {
            LookRow::Lacks(words) => ui::dim(words).w_full(),
            LookRow::Picks => self.look_strip(cx),
        };
        let field = ui::field(LABEL, body);
        if self.look.due { revealed(field, &self.scroller) } else { field }
    }

    fn look_strip(&self, cx: &mut Context<Self>) -> Div {
        let id = self.face_id(cx);
        let tiles: Vec<Stateful<Div>> = (0..TILES).map(|at| self.look_tile(at, &id, cx)).collect();
        let strip = div().id("bot-form-looks").flex().gap(px(6.)).pb(px(4.)).overflow_x_scroll();
        div().w_full().child(strip.track_scroll(&self.look.strip).children(tiles))
    }

    fn look_tile(&self, at: usize, id: &str, cx: &mut Context<Self>) -> Stateful<Div> {
        let pick = pick_at(at);
        let is = pick == self.look.pick;
        let face = ui::botijo::face(("bot-form-look-face", at), id, pick.drawn(id), Mood::Idle, TILE_FACE);
        let label = div().text_size(px(11.)).text_color(if is { colours::accent() } else { colours::muted() });
        let tile = div()
            .id(stop_name(at))
            .flex_none()
            .w(px(TILE))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .py(px(6.))
            .rounded(px(radius::card()))
            .border_1()
            .border_color(if is { colours::accent() } else { colours::border() })
            .bg(if is { colours::selected() } else { colours::panel() })
            .cursor_pointer()
            .hover(|s| s.bg(colours::hover()))
            .child(face)
            .child(label.child(pick.name()));
        press::stop_at(tile, &self.look.stops[at], stop_name(at), true)
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| this.look_pressed(event, at, cx)))
    }
}
