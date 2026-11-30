use std::collections::BTreeMap;

use super::colour::from_bytes;
use super::contrast::layered;
use super::current::{Presets, fallback, opacity_from};
use super::presets::PRESETS;
use super::resolve::resolve;
use gpui::rgb;

use super::*;

const OPACITY: f32 = 0.65;
const LEAST_OPACITY: f32 = 0.3;
const RED: [u8; 3] = [247, 118, 142];
const BACKGROUND: [u8; 3] = [26, 27, 38];

fn painter(colours: &Colours) -> Painter<'_> {
    Painter { colours, theme: Arc::new(fallback()) }
}

fn mac_ground() -> Rgba {
    ground(&fallback(), Os::Mac, false)
}

fn linux_ground() -> Rgba {
    ground(&fallback(), Os::Linux, true)
}

fn painter_with(bg: Option<[u8; 3]>) -> Colours {
    Colours { fg: None, bg, cursor: None, palette: BTreeMap::new() }
}

#[test]
fn the_opacity_override_is_absent_when_unset_or_unreadable() {
    assert_eq!(opacity_from(None), None);
    assert_eq!(opacity_from(Some("glassy")), None);
    assert_eq!(opacity_from(Some("NaN")), None);
}

#[test]
fn the_opacity_is_read_and_kept_readable() {
    assert_eq!(opacity_from(Some(" 0.7 ")), Some(0.7));
    assert_eq!(opacity_from(Some("4")), Some(1.));
    assert_eq!(opacity_from(Some("0")), Some(LEAST_OPACITY));
}

#[test]
fn the_panes_are_drawn_at_the_override_when_set_else_at_the_theme_s_opacity() {
    let theme = fallback();
    assert!((panes_drawn(&theme, None) - theme.opacity.panes).abs() < f32::EPSILON);
    assert!((panes_drawn(&theme, Some(0.4)) - 0.4).abs() < f32::EPSILON);
}

#[test]
fn a_pane_on_the_window_background_is_left_translucent() {
    let colours = painter_with(None);
    assert_eq!(painter(&colours).pane_fill(), None);
}

#[test]
fn a_pane_whose_program_chose_a_background_is_filled_with_it() {
    let colours = painter_with(Some([255, 255, 255]));
    assert_eq!(painter(&colours).pane_fill(), Some(hsla([255, 255, 255])));
}

#[test]
fn a_cell_painted_in_the_default_background_stays_translucent() {
    let colours = painter_with(None);
    let painter = painter(&colours);
    assert_eq!(painter.cell_fill(hsla(BACKGROUND), true), None);
    assert_eq!(painter.cell_fill(hsla(RED), false), None);
    assert_eq!(painter.cell_fill(hsla(RED), true), Some(hsla(RED)));
}

fn channels(colour: Rgba) -> [f32; 3] {
    [colour.r, colour.g, colour.b]
}

fn solid([r, g, b]: [f32; 3]) -> Rgba {
    Rgba { r, g, b, a: 1. }
}

fn over(top: Rgba, below: [f32; 3]) -> [f32; 3] {
    let mix = |c: f32, b: f32| c * top.a + b * (1. - top.a);
    [mix(top.r, below[0]), mix(top.g, below[1]), mix(top.b, below[2])]
}

fn close(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4)
}

#[test]
fn a_pane_over_the_ground_keeps_its_colour_and_shows_no_more_of_the_desktop() {
    let wanted = Rgba { a: 0.82, ..rgb(0x1a_1b_26) };
    let ground = Rgba { a: 0.55, ..mac_ground() };
    let card = over_ground(wanted, ground);
    let seen = |desktop: [f32; 3]| channels(layered(ground, &[card], solid(desktop)));
    assert!(close(seen([0., 0., 0.]), over(wanted, [0., 0., 0.])));
    for desktop in [[1., 1., 1.], [0.2, 0.6, 0.9]] {
        let asked = over(wanted, desktop);
        assert!(seen(desktop).iter().zip(asked).all(|(seen, asked)| *seen <= asked + 1e-4), "{desktop:?}");
    }
}

#[test]
fn every_presets_pane_looks_the_same_over_any_desktop() {
    for (id, _) in PRESETS {
        let theme = resolve(id, &Presets).expect(id).theme;
        let ground = ground(&theme, Os::Mac, false);
        let terminal = Rgba { a: theme.opacity.panes, ..from_bytes(theme.terminal.background) };
        let pane = over_ground(terminal, ground);
        let over_black = layered(ground, &[pane], solid([0., 0., 0.]));
        assert_eq!(over_black, layered(ground, &[pane], solid([1., 1., 1.])), "{id}");
    }
}

#[test]
fn an_opaque_pane_keeps_its_colour_over_the_ground() {
    let wanted = rgb(0x1a_1b_26);
    assert_eq!(over_ground(wanted, mac_ground()), wanted);
    assert_eq!(over_ground(wanted, linux_ground()), wanted);
}

#[test]
fn a_pane_more_see_through_than_the_ground_shows_only_the_ground() {
    let wanted = Rgba { a: 0.4, ..rgb(0x1a_1b_26) };
    assert!(over_ground(wanted, mac_ground()).a.abs() < f32::EPSILON);
}

#[test]
fn the_ground_is_translucent_on_a_mac_and_opaque_on_linux() {
    assert!(mac_ground().a < 1.);
    assert!((linux_ground().a - 1.).abs() < f32::EPSILON);
    assert_eq!(Rgba { a: 1., ..mac_ground() }, linux_ground());
}

#[test]
fn windows_takes_the_mac_glass_over_its_backdrop_and_the_opaque_ground_without_it() {
    assert_eq!(ground(&fallback(), Os::Windows, true), mac_ground());
    assert_eq!(ground(&fallback(), Os::Windows, false), linux_ground());
}

#[test]
fn a_pane_on_an_opaque_ground_is_tokyo_night_at_the_terminal_opacity() {
    for opacity in [LEAST_OPACITY, OPACITY, 1.] {
        let wanted = Rgba { a: opacity, ..rgb(0x1a_1b_26) };
        let pane = over_ground(wanted, linux_ground());
        assert_eq!(pane, wanted);
        assert!(pane.r.is_finite() && pane.g.is_finite() && pane.b.is_finite());
    }
}

fn lightness(colour: [f32; 3]) -> f32 {
    colour.iter().sum()
}

#[test]
fn panes_and_cards_read_lighter_than_the_opaque_ground() {
    let ground = linux_ground();
    let floor = [ground.r, ground.g, ground.b];
    let pane = over_ground(Rgba { a: LEAST_OPACITY, ..rgb(0x1a_1b_26) }, ground);
    for layer in [pane, colours::surface(), colours::panel()] {
        assert!(lightness(over(layer, floor)) > lightness(floor), "{layer:?}");
    }
}

#[test]
fn only_an_inactive_pane_of_several_fades_while_the_setting_is_on() {
    assert!(fades(true, true, false));
    assert!(!fades(true, true, true));
    assert!(!fades(true, false, false));
    assert!(!fades(false, true, false));
}

#[test]
fn an_inactive_pane_fades_its_colours_without_darkening_them() {
    let colour = hsla(RED);
    let dim = faded(colour, INACTIVE);
    assert!((dim.a - INACTIVE).abs() < f32::EPSILON);
    assert_eq!(Hsla { a: 1., ..dim }, colour);
}

#[test]
fn a_pane_on_the_theme_s_background_stays_translucent_under_another_theme() {
    let mut theme = fallback();
    theme.terminal.background = [255, 250, 240];
    let colours = Colours { fg: None, bg: Some([255, 250, 240]), cursor: None, palette: BTreeMap::new() };
    let painter = Painter { colours: &colours, theme: Arc::new(theme) };
    assert_eq!(painter.pane_fill(), None);
}

#[test]
fn the_colour_cube_and_greys_do_not_depend_on_the_theme() {
    let mut other = fallback();
    other.terminal.ansi = [[9; 3]; 16];
    let fixed = fallback();
    for index in 16..=255u8 {
        assert_eq!(other.terminal.palette(index), fixed.terminal.palette(index));
    }
    assert_ne!(other.terminal.palette(1), fixed.terminal.palette(1));
}

#[test]
fn the_palette_given_to_cornercase_is_the_theme_s() {
    let theme = fallback();
    let json: serde_json::Value = serde_json::from_str(&theme.terminal.json()).expect("json");
    assert_eq!(json["background"], serde_json::json!(BACKGROUND));
    assert_eq!(json["palette"].as_array().map(Vec::len), Some(256));
    assert_eq!(json["palette"][1], serde_json::json!(RED));
}
