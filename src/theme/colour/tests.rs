use super::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn a_colour_reads_as_six_or_eight_hex_digits() {
    let plain = parse_hex("#005fff").expect("six digits");
    assert_eq!(rgb_bytes(plain), [0x00, 0x5f, 0xff]);
    assert!(close(plain.a, 1.));
    let clear = parse_hex("#ffffff80").expect("eight digits");
    assert!(close(clear.a, 128. / 255.));
}

#[test]
fn a_colour_in_another_form_is_refused() {
    for text in ["#abc", "rgb(1, 2, 3)", "005fff", "#00GG00", "", "#"] {
        assert!(parse_hex(text).is_err(), "{text}");
    }
}

#[test]
fn a_colour_writes_back_as_it_was_read() {
    for text in ["#005fff", "#0b0c0e", "#ffffff0a", "#00000040"] {
        let colour = parse_hex(text).expect("colour");
        assert_eq!(hex(colour, true), text);
    }
}

#[test]
fn mixing_halfway_lands_between_two_colours() {
    let halfway = mix(from_bytes([0, 0, 0]), from_bytes([255, 255, 255]), 0.5);
    assert!(close(halfway.r, 0.5) && close(halfway.g, 0.5) && close(halfway.b, 0.5));
}

#[test]
fn a_translucent_colour_over_another_blends_by_its_alpha() {
    let top = Rgba { r: 1., g: 1., b: 1., a: 0.5 };
    let below = from_bytes([0, 0, 0]);
    let seen = over(top, below);
    assert!(close(seen.r, 0.5) && close(seen.a, 1.));
    assert!(close(over(below, top).r, 0.));
}

#[test]
fn black_has_no_luminance_and_white_has_all_of_it() {
    assert!(close(luminance(from_bytes([0, 0, 0])), 0.));
    assert!(close(luminance(from_bytes([255, 255, 255])), 1.));
}

#[test]
fn agent_backgrounds_keep_both_lines_readable_in_each_state() {
    use crate::theme::current::Presets;
    use crate::theme::resolve::resolve;
    for &(id, _) in crate::theme::presets::PRESETS {
        let theme = resolve(id, &Presets).expect("preset").theme;
        for index in 1..=6 {
            for selected in [true, false] {
                check_row(&theme, index, selected);
            }
        }
    }
}

fn check_row(theme: &crate::theme::resolve::Theme, index: u8, selected: bool) {
    let (rest, hover) = row_tints(theme, from_bytes(theme.terminal.palette(index)), selected);
    let chrome = &theme.chrome;
    let surfaces = row_surfaces(theme, [rest, hover]);
    for pair in surfaces.as_chunks::<2>().0 {
        let before = rgb_bytes(pair[0].1);
        let after = rgb_bytes(pair[1].1);
        let difference = before.into_iter().zip(after).map(|(a, b)| a.abs_diff(b)).max().expect("three channels");
        assert!(difference >= 8, "slot {index}, selected {selected}: {before:?} to {after:?}");
    }
    let ratio = |ink| crate::theme::contrast::worst(ink, &surfaces).1;
    assert!(ratio(chrome.text) >= 4.5);
    assert!(ratio(chrome.soft) >= 4.5);
    assert!(ratio(chrome.muted) >= 3.);
    for ink in [chrome.working, chrome.waiting, chrome.done, chrome.failed, chrome.accent, chrome.faint] {
        assert!(ratio(badge_ink(ink, &surfaces)) >= 3.);
    }
}

#[test]
fn the_selected_purple_rows_done_icon_reads_on_glass_at_rest_and_on_hover() {
    let theme = crate::theme::resolve::resolve("rose-pine", &crate::theme::current::Presets).expect("preset").theme;
    let (rest, hover) = row_tints(&theme, from_bytes(theme.terminal.palette(5)), true);
    let surfaces = row_surfaces(&theme, [rest, hover]);
    let raw = theme.chrome.done;
    assert_eq!(agent_ink(&theme, raw, None, true), raw);
    let ink = agent_ink(&theme, raw, Some(5), true);
    assert!(crate::theme::contrast::worst(raw, &surfaces).1 < 3.);
    for pair in surfaces.as_chunks::<2>().0 {
        assert!(crate::theme::contrast::worst(ink, pair).1 >= 3.);
    }
}

#[test]
fn the_purple_row_in_latte_keeps_its_contrast_when_hover_needs_more_separation() {
    let mut theme =
        crate::theme::resolve::resolve("catppuccin-latte", &crate::theme::current::Presets).expect("preset").theme;
    theme.opacity.ground = 0.92;
    theme.opacity.cards = 0.3;
    check_row(&theme, 5, false);
}
