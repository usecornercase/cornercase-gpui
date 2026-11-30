use super::*;
use crate::theme::colour::{from_bytes, rgb_bytes};
use crate::theme::current::{Presets, fallback};
use crate::theme::presets::PRESETS;
use crate::theme::resolve::resolve;

fn dim_on_dark() -> Vec<(&'static str, Rgba)> {
    vec![("the ground", from_bytes([11, 12, 14]))]
}

#[test]
fn on_brand_over_cobalt_passes() {
    let check = checked(&fallback(), "on_brand");
    assert!(check.ratio > 4.8 && check.ratio < 4.9, "{}", check.ratio);
    assert!(check.passes());
}

fn checked(theme: &Theme, key: &str) -> Check {
    check_of(theme, key, theme.opacity.panes).expect("checked")
}

fn glassy(id: &str, ground: f32, panes: f32) -> Theme {
    let mut theme = resolve(id, &Presets).expect(id).theme;
    theme.opacity.ground = ground;
    theme.opacity.panes = panes;
    theme
}

#[test]
fn every_preset_reads_over_any_desktop() {
    let mut failing = Vec::new();
    for (id, _) in PRESETS {
        let theme = resolve(id, &Presets).expect(id).theme;
        for desktop in ["over a black desktop", "over a white desktop"] {
            let measured = surfaces(&theme, theme.opacity.panes);
            assert!(measured.iter().any(|(name, _)| name.ends_with(desktop)), "{id}: {desktop}");
        }
        for check in checks(&theme, theme.opacity.panes).iter().filter(|check| !check.passes()) {
            failing.push(format!(
                "{id}: {} is {:.2} on {}, needs {}",
                check.key, check.ratio, check.surface, check.needed
            ));
        }
    }
    assert!(failing.is_empty(), "{failing:#?}");
}

#[test]
fn every_presets_muted_text_reads_better_than_its_faint() {
    for (id, _) in PRESETS {
        let theme = resolve(id, &Presets).expect(id).theme;
        for (name, surface) in surfaces(&theme, theme.opacity.panes) {
            let seen = |ink: Rgba| ratio(over(ink, surface), surface);
            let (muted, faint) = (seen(theme.chrome.muted), seen(theme.chrome.faint));
            assert!(muted >= faint, "{id}: muted {muted:.2} under faint {faint:.2} on {name}");
        }
    }
}

#[test]
fn much_glass_fails_a_dark_theme_over_a_bright_desktop() {
    let check = checked(&glassy("cornercase-dark", 0.55, 0.65), "faint");
    assert!(!check.passes());
    assert!(check.surface.ends_with("over a white desktop"), "{}", check.surface);
}

#[test]
fn much_glass_fails_a_light_theme_over_a_dark_desktop() {
    let check = checked(&glassy("cornercase-light", 0.82, 0.85), "faint");
    assert!(!check.passes());
    assert!(check.surface.ends_with("over a black desktop"), "{}", check.surface);
}

#[test]
fn text_is_checked_on_the_panes_too() {
    let mut theme = fallback();
    theme.terminal.background = [255, 255, 255];
    let check = checked(&theme, "text");
    assert!(!check.passes());
    assert!(check.surface.starts_with("the panes"), "{}", check.surface);
}

#[test]
fn the_panes_are_checked_at_the_opacity_they_are_drawn_at() {
    let mut theme = glassy("cornercase-dark", 0.92, 0.3);
    theme.terminal.background = [255, 255, 255];
    assert!(checked(&theme, "text").passes());
    let drawn = check_of(&theme, "text", 1.).expect("checked");
    assert!(!drawn.passes());
    assert!(drawn.surface.starts_with("the panes"), "{}", drawn.surface);
}

#[test]
fn fix_makes_a_text_read_on_the_panes_as_drawn() {
    let mut theme = glassy("cornercase-light", 0.95, 0.3);
    theme.terminal.background = [170, 170, 170];
    assert!(checked(&theme, "muted").passes());
    let (fixed, passes) = fix_token(&theme, "muted", 1.).expect("a text token");
    assert!(passes);
    assert!(ratio(fixed, from_bytes(theme.terminal.background)) >= 3.);
}

#[test]
fn layers_add_their_alpha_as_gpui_does() {
    let ground = Rgba { a: 0.55, ..from_bytes([11, 12, 14]) };
    let card = Rgba { a: 0.3, ..from_bytes([42, 46, 53]) };
    let seen = layered(ground, &[card], from_bytes([195, 195, 195]));
    assert_eq!(rgb_bytes(seen), [46, 48, 51]);
}

#[test]
fn layers_whose_alphas_pass_one_hide_the_desktop() {
    let ground = Rgba { a: 0.55, ..from_bytes([11, 12, 14]) };
    let pane = Rgba { a: 0.6, ..from_bytes([26, 27, 38]) };
    let over_black = layered(ground, &[pane], from_bytes([0, 0, 0]));
    assert_eq!(over_black, layered(ground, &[pane], from_bytes([255, 255, 255])));
}

#[test]
fn fix_lightens_a_dim_text_on_a_dark_ground_until_it_passes() {
    let dim = from_bytes([40, 44, 50]);
    let (fixed, passes) = fix(dim, &dim_on_dark(), 4.5);
    assert!(passes);
    assert!(ratio(fixed, dim_on_dark()[0].1) >= 4.5);
    assert!(luminance(fixed) > luminance(dim));
}

#[test]
fn fix_darkens_a_pale_text_on_a_light_ground() {
    let light = vec![("the ground", from_bytes([241, 242, 244]))];
    let (fixed, passes) = fix(from_bytes([200, 205, 210]), &light, 4.5);
    assert!(passes);
    assert!(luminance(fixed) < luminance(from_bytes([200, 205, 210])));
}

#[test]
fn fix_keeps_the_hue() {
    let tinted = from_bytes([60, 40, 90]);
    let (fixed, _) = fix(tinted, &dim_on_dark(), 4.5);
    let (before, after): (Hsla, Hsla) = (tinted.into(), fixed.into());
    assert!((before.h - after.h).abs() < 0.02);
}

#[test]
fn fix_says_when_even_white_fails() {
    let middling = vec![("the ground", from_bytes([128, 128, 128]))];
    let (_, passes) = fix(from_bytes([100, 100, 100]), &middling, 7.);
    assert!(!passes);
}
