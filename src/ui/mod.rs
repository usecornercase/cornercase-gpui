pub(crate) mod account_picker;
pub(crate) mod botijo;
pub(crate) mod brand;
pub(crate) mod colour_picker;
pub(crate) mod counting;
pub(crate) mod cued;
pub(crate) mod file_icons;
pub(crate) mod glass;
pub(crate) mod highlight;
pub(crate) mod icons;
pub(crate) mod markdown;
pub(crate) mod menu;
pub(crate) mod motion;
pub(crate) mod one_line;
pub(crate) mod orbits;
pub(crate) mod picker;
pub(crate) mod press;
pub(crate) mod qr;
pub(crate) mod selection;
pub(crate) mod separated;
pub(crate) mod signs;
pub(crate) mod slider;
pub(crate) mod split;
pub(crate) mod stack;
pub(crate) mod text_field;
pub(crate) mod track;

use gpui::{
    AnimationElement, AnyElement, App, Div, ElementId, Entity, Focusable as _, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, Rgba, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, Svg, Window, div, prelude::FluentBuilder as _, px, relative,
};

pub(crate) use cued::{Cued, Seat, cued};
pub(crate) use icons::{Icon, icon};
pub(crate) use one_line::{OneLine, flattened, one_line};
pub(crate) use separated::{Separator, dotted, facts, separated, wrapped_fact};
pub(crate) use signs::{
    ROW_ACTION, accent_chip, callout, copy_button, done_line, dot, error_line, field_action, quiet_chip,
    resting_action, row_action, tinted_chip, warning_line,
};
pub(crate) use stack::{Fit, stack};
pub(crate) use text_field::{TextField, TextFieldEvent};

use crate::platform::Os;
use crate::theme::{colours, radius};

const BUTTON_SIDES: f32 = 12.;
pub(crate) const BUTTON_FRAME: f32 = 2. * (BUTTON_SIDES + 1.);
pub(crate) const ICON_GAP: f32 = 6.;
pub(crate) const TICK_GAP: f32 = 8.;

fn button_base(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .px(px(BUTTON_SIDES))
        .py(px(4.))
        .rounded(px(radius::control()))
        .text_size(px(12.))
        .border_1()
        .cursor_pointer()
        .whitespace_nowrap()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Plain,
    Primary,
    Danger,
}

fn ink(tone: Tone) -> Rgba {
    match tone {
        Tone::Plain => colours::soft(),
        Tone::Primary => colours::on_brand(),
        Tone::Danger => colours::failed(),
    }
}

fn filled(el: Stateful<Div>, tone: Tone) -> Stateful<Div> {
    match tone {
        Tone::Plain => el.bg(colours::hover()).border_color(colours::border()),
        Tone::Primary => el
            .font_weight(FontWeight::MEDIUM)
            .text_color(colours::on_brand())
            .bg(glass::cobalt())
            .border_color(glass::tint(colours::brand_light(), 0.7))
            .shadow(glass::glow(colours::brand(), 0.28, 10.)),
        Tone::Danger => el
            .text_color(colours::failed())
            .bg(glass::tint(colours::failed(), 0.1))
            .border_color(glass::tint(colours::failed(), 0.35)),
    }
}

fn pressable(el: Stateful<Div>, tone: Tone) -> Stateful<Div> {
    let el = filled(el, tone);
    match tone {
        Tone::Plain => el.hover(|s| s.bg(colours::selected()).border_color(colours::edge())),
        Tone::Primary => el.hover(|s| s.bg(colours::brand_hover())),
        Tone::Danger => {
            el.hover(|s| s.bg(glass::tint(colours::failed(), 0.18)).border_color(glass::tint(colours::failed(), 0.7)))
        }
    }
}

macro_rules! anonymous_element {
    () => {
        fn id(&self) -> Option<gpui::ElementId> {
            None
        }

        fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
            None
        }
    };
}

pub(crate) use anonymous_element;

pub(crate) fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    button_coloured(id, label, colours::soft())
}

pub(crate) fn primary_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    pressable(button_base(id).child(label.into()), Tone::Primary)
}

pub(crate) fn danger_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    pressable(button_base(id).child(label.into()), Tone::Danger)
}

pub(crate) fn button_coloured(id: impl Into<ElementId>, label: impl Into<SharedString>, colour: Rgba) -> Stateful<Div> {
    pressable(button_base(id).text_color(colour).child(label.into()), Tone::Plain)
}

pub(crate) fn spinner(id: impl Into<ElementId>, size: f32, colour: Rgba) -> AnimationElement<Svg> {
    motion::spin(icon(Icon::Loader, size).text_color(colour), id)
}

fn busy_frame(el: Stateful<Div>, tone: Tone) -> Stateful<Div> {
    filled(el.flex().items_center().gap(px(ICON_GAP)).text_color(ink(tone)).cursor_default(), tone).child(spinner(
        "spinner",
        12.,
        ink(tone),
    ))
}

pub(crate) fn busy_button(id: impl Into<ElementId>, label: impl Into<SharedString>, tone: Tone) -> Stateful<Div> {
    busy_frame(button_base(id), tone).child(label.into())
}

fn cut_label(el: Stateful<Div>, label: SharedString) -> Stateful<Div> {
    let shrinking = el.flex_shrink().min_w_0().tooltip(crate::notify::tip(label.clone()));
    shrinking.child(div().min_w_0().flex().child(one_line(label)))
}

pub(crate) fn cut_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    let el = button_base(id).flex().items_center().gap(px(ICON_GAP)).text_color(ink(Tone::Plain));
    cut_label(pressable(el, Tone::Plain), label.into())
}

pub(crate) fn busy_cut_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    cut_label(busy_frame(button_base(id), Tone::Plain), label.into())
}

pub(crate) fn resting_button(id: impl Into<ElementId>, label: impl Into<SharedString>, tone: Tone) -> Stateful<Div> {
    filled(button_base(id).text_color(ink(tone)).cursor_default().child(label.into()), tone).opacity(0.4)
}

pub(crate) fn idle_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    let quiet = button_base(id).text_color(colours::muted()).bg(colours::hover()).border_color(colours::edge());
    quiet.font_weight(FontWeight::MEDIUM).cursor_default().child(label.into())
}

pub(crate) fn busy(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .text_color(colours::muted())
        .child(spinner(id, 12., colours::muted()))
        .child(one_line(text))
}

fn icon_frame(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(radius::chip()))
        .text_color(colours::faint())
        .child(icon.into())
}

pub(crate) fn icon_button(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Stateful<Div> {
    icon_frame(id, icon).cursor_pointer().hover(|s| s.bg(colours::selected()).text_color(colours::text()))
}

pub(crate) fn resting_icon_button(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Stateful<Div> {
    icon_frame(id, icon).opacity(0.4)
}

fn tool_frame(id: impl Into<ElementId>, size: f32) -> (Stateful<Div>, SharedString) {
    let id: ElementId = id.into();
    let group = SharedString::from(format!("{id}"));
    let el = div()
        .id(id)
        .group(group.clone())
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(radius::control()))
        .cursor_pointer();
    (el, group)
}

pub(crate) fn letter_button(id: impl Into<ElementId>, letter: impl Into<SharedString>, size: f32) -> Stateful<Div> {
    let (el, group) = tool_frame(id, size);
    let letter = div()
        .text_size(px((size * 0.5).round()))
        .text_color(colours::muted())
        .group_hover(group, |s| s.text_color(colours::text()))
        .child(letter.into());
    el.hover(|s| s.bg(colours::hover())).child(letter)
}

pub(crate) fn busy_tool(id: impl Into<ElementId>, size: f32) -> Stateful<Div> {
    let (el, _) = tool_frame(id, size);
    el.cursor_default().child(spinner("spinner", (size * 0.5).round(), colours::muted()))
}

pub(crate) fn tool_button(id: impl Into<ElementId>, glyph: Icon, size: f32, active: bool) -> Stateful<Div> {
    let (el, group) = tool_frame(id, size);
    let glyph = icon(glyph, (size * 0.5).round());
    if active {
        return el.bg(colours::accent_soft()).child(glyph.text_color(colours::accent()));
    }
    el.hover(|s| s.bg(colours::hover()))
        .child(glyph.text_color(colours::muted()).group_hover(group, |s| s.text_color(colours::text())))
}

pub(crate) fn icon_text_button(
    id: impl Into<ElementId>,
    glyph: Icon,
    label: impl Into<SharedString>,
    tone: Tone,
) -> Stateful<Div> {
    let colour = ink(tone);
    let el = button_base(id)
        .flex()
        .items_center()
        .gap(px(ICON_GAP))
        .text_color(colour)
        .child(icon(glyph, 14.).text_color(colour))
        .child(label.into());
    pressable(el, tone)
}

pub(crate) fn labelled_button(
    id: impl Into<ElementId>,
    glyph: Icon,
    label: impl Into<SharedString>,
    prominent: bool,
) -> Stateful<Div> {
    let tone = if prominent { Tone::Primary } else { Tone::Plain };
    icon_text_button(id, glyph, label, tone).flex_1().justify_center().h(px(30.))
}

pub(crate) fn status_badge(status: Option<&str>) -> Option<(Icon, Rgba)> {
    match status? {
        "working" => Some((Icon::Working, colours::working())),
        "waiting" => Some((Icon::Waiting, colours::waiting())),
        "done" => Some((Icon::Done, colours::done())),
        "failed" => Some((Icon::Failed, colours::failed())),
        "pending" => Some((Icon::Pending, colours::accent())),
        "idle" => Some((Icon::Idle, colours::faint())),
        _ => None,
    }
}

pub(crate) const BADGE_SLOT: f32 = 14.;

pub(crate) fn badge_slot() -> Div {
    div().w(px(BADGE_SLOT)).flex_none().flex().items_center().justify_center()
}

fn badge_glyph(status: Option<&str>) -> Option<Svg> {
    status_badge(status).map(|(glyph, colour)| icon(glyph, 12.).text_color(colour))
}

pub(crate) fn badge(status: Option<&str>) -> Div {
    let glyph = badge_glyph(status);
    badge_slot().children(glyph.map(|glyph| if status == Some("working") { motion::orbit(glyph) } else { glyph }))
}

pub(crate) fn still_badge(status: Option<&str>) -> Div {
    badge_slot().children(badge_glyph(status))
}

pub(crate) fn section(title: impl Into<SharedString>) -> Div {
    let title: SharedString = title.into();
    div()
        .pt(px(14.))
        .pb(px(6.))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(colours::muted())
        .child(title.to_uppercase())
}

pub(crate) fn row(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    row_shape(id).when(selected, glass::lit).when(!selected, |d| d.hover(|s| s.bg(colours::hover())))
}

pub(crate) fn row_shape(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(radius::control()))
        .cursor_pointer()
}

pub(crate) fn note(text: impl Into<SharedString>) -> Div {
    div().p(px(16.)).text_color(colours::muted()).child(text.into())
}

pub(crate) fn loading(text: impl Into<SharedString>) -> Div {
    busy("loading", text).p(px(16.)).text_size(px(13.))
}

pub(crate) fn undo_bar(text: impl Into<SharedString>, undo: Stateful<Div>) -> Div {
    div()
        .flex_none()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(radius::control()))
        .bg(colours::panel())
        .border_1()
        .border_color(colours::border())
        .child(div().flex_1().min_w(px(0.)).text_size(px(12.)).child(one_line(text)))
        .child(undo)
}

pub(crate) fn dim(text: impl IntoElement) -> Div {
    div().text_size(px(11.)).text_color(colours::faint()).child(text)
}

pub(crate) fn clamped(lines: u8, line_height: f32) -> Div {
    div().line_height(px(line_height)).max_h(px(f32::from(lines) * line_height)).overflow_hidden()
}

pub(crate) fn field(label: impl Into<SharedString>, control: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().text_size(px(11.)).text_color(colours::muted()).child(label.into()))
        .child(control)
}

pub(crate) fn input_box(field: impl IntoElement, focused: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(radius::control()))
        .bg(colours::field())
        .border_1()
        .border_color(if focused { colours::accent() } else { colours::edge() })
        .when(focused, |d| d.shadow(glass::ring(colours::brand())))
        .child(field)
}

pub(crate) fn boxed(field: &Entity<TextField>, window: &Window, cx: &App) -> Div {
    input_box(field.clone(), field.read(cx).focus_handle(cx).is_focused(window))
}

pub(crate) fn prompt_box(field: &Entity<TextField>, verb: &str, window: &Window, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(boxed(field, window, cx))
        .child(div().text_size(px(11.)).text_color(colours::muted()).child(text_field::prompt_keys(Os::CURRENT, verb)))
}

pub(crate) fn field_slot(field: impl IntoElement) -> Div {
    div().flex_1().min_w_0().flex().child(field)
}

pub(crate) fn search_field(field: Entity<TextField>, focused: bool, clear: Option<Stateful<Div>>) -> Div {
    input_box(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(icon(Icon::Search, 13.).text_color(if focused { colours::accent() } else { colours::muted() }))
            .child(field_slot(field))
            .children(clear),
        focused,
    )
}

pub(crate) fn bar(fraction: f32, colour: impl Into<Hsla>, height: f32) -> Div {
    let fraction = fraction.clamp(0., 1.);
    div().w_full().h(px(height)).rounded_full().bg(colours::border()).overflow_hidden().when(fraction > 0., |d| {
        d.child(div().h_full().min_w(px(height)).w(relative(fraction)).rounded_full().bg(colour.into()))
    })
}

pub(crate) const TICK_BOX: f32 = 15.;

pub(crate) fn tick_box(checked: bool) -> Div {
    div()
        .size(px(TICK_BOX))
        .flex_none()
        .rounded(px(radius::chip()))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(if checked { colours::brand_light() } else { colours::faint() })
        .when(checked, |d| {
            d.bg(glass::cobalt())
                .shadow(glass::glow(colours::brand(), 0.3, 6.))
                .text_size(px(10.))
                .text_color(colours::on_brand())
                .child("✓")
        })
}

fn box_slot(tick: Div) -> Div {
    div().flex_none().flex().items_center().child(tick).child("")
}

fn labelled(tick: Div, label: SharedString) -> Div {
    div().flex().items_start().gap(px(TICK_GAP)).child(box_slot(tick)).child(div().flex_1().min_w_0().child(label))
}

pub(crate) fn checkbox(id: impl Into<ElementId>, checked: bool, label: impl Into<SharedString>) -> Stateful<Div> {
    labelled(tick_box(checked), label.into()).id(id).cursor_pointer()
}

pub(crate) fn resting_checkbox(checked: bool, label: impl Into<SharedString>) -> Div {
    labelled(tick_box(checked).opacity(0.4), label.into()).cursor_default().text_color(colours::faint())
}

pub(crate) fn segments(items: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .gap(px(2.))
        .p(px(3.))
        .rounded(px(radius::control()))
        .bg(colours::inset())
        .border_1()
        .border_color(colours::border())
        .children(items)
}

fn segment_shape(id: impl Into<ElementId>) -> Stateful<Div> {
    div().id(id).relative().px(px(12.)).py(px(3.)).rounded(px(radius::chip())).text_size(px(12.))
}

fn segment_base(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    segment_shape(id)
        .cursor_pointer()
        .when(selected, |d| d.bg(colours::selected()).text_color(colours::text()))
        .when(!selected, |d| {
            d.text_color(colours::muted()).hover(|s| s.bg(colours::hover()).text_color(colours::text()))
        })
}

pub(crate) fn segment(id: impl Into<ElementId>, label: impl Into<SharedString>, selected: bool) -> Stateful<Div> {
    segment_base(id, selected).child(label.into())
}

pub(crate) fn chip(id: impl Into<ElementId>, label: impl Into<SharedString>, selected: bool) -> Stateful<Div> {
    let edge = if selected { colours::accent() } else { colours::border() };
    segment(id, label, selected).border_1().border_color(edge)
}

pub(crate) fn resting_chip(id: impl Into<ElementId>, label: impl Into<SharedString>, selected: bool) -> Stateful<Div> {
    let edge = if selected { colours::accent() } else { colours::border() };
    resting_segment(id, label, selected).border_1().border_color(edge)
}

pub(crate) fn chips(items: Vec<impl IntoElement>) -> Div {
    div().flex().flex_wrap().gap(px(4.)).children(items)
}

pub(crate) fn icon_segment(
    id: impl Into<ElementId>,
    glyph: Icon,
    label: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    let tint = if selected { colours::accent() } else { colours::muted() };
    segment_base(id, selected)
        .flex()
        .items_center()
        .gap(px(6.))
        .child(icon(glyph, 14.).text_color(tint))
        .child(label.into())
}

fn resting_shape(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    segment_shape(id).text_color(colours::faint()).when(selected, |d| d.bg(colours::selected()))
}

pub(crate) fn resting_segment(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    resting_shape(id, selected).child(label.into())
}

pub(crate) fn resting_icon_segment(
    id: impl Into<ElementId>,
    glyph: Icon,
    label: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    resting_shape(id, selected)
        .flex()
        .items_center()
        .gap(px(6.))
        .child(icon(glyph, 14.).text_color(colours::faint()))
        .child(label.into())
}

pub(crate) fn home_relative(path: &str) -> String {
    crate::platform::paths::home_relative(path, &crate::desktop::home_text())
}

pub(crate) fn title(text: impl Into<SharedString>) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).child(text.into())
}

pub(crate) fn emblem_page(glyph: Icon, heading: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .px(px(28.))
        .pt(px(40.))
        .pb(px(28.))
        .child(emblem(glyph))
        .child(div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).text_center().child(heading.into()))
}

pub(crate) fn emblem_line(text: impl Into<SharedString>) -> Div {
    div().max_w(px(470.)).text_center().text_color(colours::muted()).child(text.into())
}

pub(crate) fn emblem(glyph: Icon) -> Div {
    div()
        .size(px(52.))
        .mb(px(4.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(glass::tint(colours::brand(), 0.16))
        .border_1()
        .border_color(glass::tint(colours::brand_light(), 0.35))
        .child(icon(glyph, 24.).text_color(colours::accent()))
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a handful of cells"
)]
pub(crate) fn checker(width: f32, height: f32, cell: f32) -> Div {
    let light = Rgba { r: 0.85, g: 0.85, b: 0.85, a: 1. };
    let dark = Rgba { r: 0.6, g: 0.6, b: 0.6, a: 1. };
    let columns = (width / cell).ceil() as u32;
    let rows = (height / cell).ceil() as u32;
    let cells = (0..rows).flat_map(move |row| {
        (0..columns).map(move |column| {
            let ink = if (row + column) % 2 == 0 { light } else { dark };
            div().absolute().left(px(column as f32 * cell)).top(px(row as f32 * cell)).size(px(cell)).bg(ink)
        })
    });
    div().absolute().inset_0().overflow_hidden().children(cells)
}

pub(crate) fn swatch(colour: Rgba, size: f32) -> Div {
    div()
        .relative()
        .size(px(size))
        .flex_none()
        .rounded(px(radius::chip()))
        .overflow_hidden()
        .border_1()
        .border_color(colours::edge())
        .child(checker(size, size, (size / 2.).max(3.)))
        .child(div().absolute().inset_0().bg(colour))
}

#[cfg(test)]
mod tests;
