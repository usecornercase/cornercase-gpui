use gpui::{Hsla, Rgba};

use super::colour::{from_bytes, luminance, mix, opaque, over};
use super::resolve::Theme;
use super::{card_edges, over_ground};

const ON_BRAND: f32 = 4.5;
const SURFACES: [[&str; 3]; 5] = [
    ["the ground", "the ground over a black desktop", "the ground over a white desktop"],
    ["cards", "cards over a black desktop", "cards over a white desktop"],
    ["panels", "panels over a black desktop", "panels over a white desktop"],
    ["the panes", "the panes over a black desktop", "the panes over a white desktop"],
    ["menus and dialogs", "menus and dialogs over a black desktop", "menus and dialogs over a white desktop"],
];

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Check {
    pub key: &'static str,
    pub ratio: f32,
    pub surface: &'static str,
    pub needed: f32,
}

impl Check {
    pub(crate) fn passes(&self) -> bool {
        self.ratio + 1e-3 >= self.needed
    }
}

pub(crate) fn ratio(a: Rgba, b: Rgba) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn added(drawn: Rgba, layer: Rgba) -> Rgba {
    Rgba { a: (drawn.a + layer.a).min(1.), ..mix(drawn, layer, layer.a) }
}

pub(crate) fn layered(ground: Rgba, layers: &[Rgba], desktop: Rgba) -> Rgba {
    let window = layers.iter().copied().fold(added(Rgba::default(), ground), added);
    let through = 1. - window.a;
    let seen = |drawn: f32, behind: f32| drawn + behind * through;
    Rgba { r: seen(window.r, desktop.r), g: seen(window.g, desktop.g), b: seen(window.b, desktop.b), a: 1. }
}

fn stacks(theme: &Theme, ground: Rgba, panes: f32) -> [Vec<Rgba>; 5] {
    let card = Rgba { a: theme.opacity.cards, ..theme.chrome.surface };
    let terminal = Rgba { a: panes, ..from_bytes(theme.terminal.background) };
    let wash = theme.chrome.panel;
    let washed = if ground.a < 1. { vec![card, wash] } else { vec![wash] };
    [vec![], vec![card], washed, vec![over_ground(terminal, ground)], vec![card_edges(theme).0]]
}

pub(crate) fn surfaces(theme: &Theme, panes: f32) -> Vec<(&'static str, Rgba)> {
    surfaces_under(theme, panes, &[])
}

pub(super) fn surfaces_under(theme: &Theme, panes: f32, top: &[Rgba]) -> Vec<(&'static str, Rgba)> {
    let solid = opaque(theme.chrome.glass);
    let glass = Rgba { a: theme.opacity.ground, ..solid };
    let (black, white) = (from_bytes([0, 0, 0]), from_bytes([255, 255, 255]));
    let behind = [(solid, black), (glass, black), (glass, white)];
    let measured = behind.into_iter().enumerate().flat_map(|(at, (ground, desktop))| {
        let names = SURFACES.iter().map(move |names| names[at]);
        names.zip(stacks(theme, ground, panes)).map(move |(name, stack)| {
            let drawn = [stack.as_slice(), top].concat();
            (name, layered(ground, &drawn, desktop))
        })
    });
    measured.collect()
}

pub(super) fn worst(colour: Rgba, surfaces: &[(&'static str, Rgba)]) -> (&'static str, f32) {
    surfaces
        .iter()
        .map(|(name, surface)| (*name, ratio(over(colour, *surface), *surface)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or(("the ground", 21.))
}

pub(crate) fn checks(theme: &Theme, panes: f32) -> Vec<Check> {
    let surfaces = surfaces(theme, panes);
    let texts = super::tokens::TOKENS.iter().filter_map(|token| Some((token.key, token.contrast?)));
    let mut checks: Vec<Check> = texts
        .filter_map(|(key, needed)| {
            let (surface, ratio) = worst(theme.chrome.get(key)?, &surfaces);
            Some(Check { key, ratio, surface, needed })
        })
        .collect();
    let brand = opaque(theme.chrome.brand);
    let ratio = ratio(over(theme.chrome.on_brand, brand), brand);
    checks.push(Check { key: "on_brand", ratio, surface: "the brand colour", needed: ON_BRAND });
    checks
}

pub(crate) fn check_of(theme: &Theme, key: &str, panes: f32) -> Option<Check> {
    checks(theme, panes).into_iter().find(|check| check.key == key)
}

pub(crate) fn fix(colour: Rgba, over_what: &[(&'static str, Rgba)], needed: f32) -> (Rgba, bool) {
    let mean =
        over_what.iter().map(|(_, s)| luminance(*s)).sum::<f32>() / over_what.iter().map(|_| 1.).sum::<f32>().max(1.);
    let towards = if luminance(colour) > mean { 1. } else { 0. };
    let start: Hsla = opaque(colour).into();
    let at = |l: f32| Rgba::from(Hsla { l, ..start });
    let passes = |l: f32| worst(at(l), over_what).1 >= needed;
    if !passes(towards) {
        return (at(towards), false);
    }
    let (mut near, mut far) = (start.l, towards);
    for _ in 0..24 {
        let middle = f32::midpoint(near, far);
        if passes(middle) {
            far = middle;
        } else {
            near = middle;
        }
    }
    (at(far), true)
}

pub(crate) fn fix_on_brand(theme: &Theme) -> (Rgba, bool) {
    let brand = opaque(theme.chrome.brand);
    fix(theme.chrome.on_brand, &[("the brand colour", brand)], ON_BRAND)
}

pub(crate) fn fix_token(theme: &Theme, key: &str, panes: f32) -> Option<(Rgba, bool)> {
    if key == "on_brand" {
        return Some(fix_on_brand(theme));
    }
    let needed = super::tokens::TOKENS.iter().find(|token| token.key == key)?.contrast?;
    Some(fix(theme.chrome.get(key)?, &surfaces(theme, panes), needed))
}

#[cfg(test)]
mod tests;
