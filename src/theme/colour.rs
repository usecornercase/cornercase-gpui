use anyhow::{Result, bail};
use gpui::Rgba;

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to 0..=255 first")]
pub(crate) fn byte(value: f32) -> u8 {
    (value * 255.).round().clamp(0., 255.) as u8
}

pub(crate) fn parse_hex(text: &str) -> Result<Rgba> {
    let digits = text.strip_prefix('#').unwrap_or("");
    let shaped = matches!(digits.len(), 6 | 8) && digits.chars().all(|c| c.is_ascii_hexdigit());
    if !shaped {
        bail!("{text:?} is not a colour: write #rrggbb or #rrggbbaa");
    }
    let channel = |at: usize| digits.get(at..at + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok());
    let [Some(r), Some(g), Some(b)] = [channel(0), channel(2), channel(4)] else { bail!("{text:?} is not a colour") };
    let a = if digits.len() == 8 { channel(6).unwrap_or(255) } else { 255 };
    Ok(from_bytes_alpha([r, g, b], f32::from(a) / 255.))
}

pub(crate) fn hex(colour: Rgba, with_alpha: bool) -> String {
    let [r, g, b] = rgb_bytes(colour);
    if with_alpha && colour.a < 1. {
        format!("#{r:02x}{g:02x}{b:02x}{:02x}", byte(colour.a))
    } else {
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

pub(crate) fn rgb_bytes(colour: Rgba) -> [u8; 3] {
    [byte(colour.r), byte(colour.g), byte(colour.b)]
}

pub(crate) fn from_bytes([r, g, b]: [u8; 3]) -> Rgba {
    from_bytes_alpha([r, g, b], 1.)
}

pub(crate) fn from_bytes_alpha([r, g, b]: [u8; 3], a: f32) -> Rgba {
    Rgba { r: f32::from(r) / 255., g: f32::from(g) / 255., b: f32::from(b) / 255., a }
}

pub(crate) fn opaque(colour: Rgba) -> Rgba {
    Rgba { a: 1., ..colour }
}

pub(crate) fn with_alpha(colour: Rgba, a: f32) -> Rgba {
    Rgba { a, ..colour }
}

pub(crate) fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Rgba { r: lerp(a.r, b.r), g: lerp(a.g, b.g), b: lerp(a.b, b.b), a: lerp(a.a, b.a) }
}

pub(crate) fn over(top: Rgba, below: Rgba) -> Rgba {
    let a = top.a + below.a * (1. - top.a);
    if a <= 0. {
        return Rgba { r: 0., g: 0., b: 0., a: 0. };
    }
    let blend = |t: f32, b: f32| (t * top.a + b * below.a * (1. - top.a)) / a;
    Rgba { r: blend(top.r, below.r), g: blend(top.g, below.g), b: blend(top.b, below.b), a }
}

pub(crate) fn luminance(colour: Rgba) -> f32 {
    let linear = |c: f32| if c <= 0.039_28 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(colour.r) + 0.7152 * linear(colour.g) + 0.0722 * linear(colour.b)
}

pub(crate) fn agent_tints(colour: Rgba, selected: bool) -> (Rgba, Rgba) {
    super::current::read(|theme| row_tints(theme, colour, selected))
}

fn row_tints(theme: &super::resolve::Theme, colour: Rgba, selected: bool) -> (Rgba, Rgba) {
    let c = &theme.chrome;
    let wash = if selected { mix(colour, c.brand, 0.5) } else { colour };
    let alpha = if selected { 0.26 } else { 0.15 };
    let extreme = if luminance(c.text) > luminance(c.surface) { 0 } else { 255 };
    let towards = from_bytes([extreme; 3]);
    let rest = readable_tint(theme, with_alpha(wash, alpha), towards);
    let hover = readable_tint(theme, with_alpha(wash, alpha + 0.06), towards);
    for step in 0_u8..=10 {
        let candidate = mix(hover, towards, f32::from(step) / 10.);
        let surfaces = row_surfaces(theme, [rest, candidate]);
        if distinct(&surfaces) && readable_row(theme, &surfaces) {
            return (rest, candidate);
        }
    }
    (rest, hover)
}

fn distinct(surfaces: &[(&str, Rgba)]) -> bool {
    surfaces.as_chunks::<2>().0.iter().all(|pair| {
        let a = rgb_bytes(pair[0].1);
        let b = rgb_bytes(pair[1].1);
        a.into_iter().zip(b).any(|(x, y)| x.abs_diff(y) >= 8)
    })
}

fn readable_row(theme: &super::resolve::Theme, surfaces: &[(&'static str, Rgba)]) -> bool {
    let c = &theme.chrome;
    let reads = |ink| super::contrast::worst(ink, surfaces).1;
    reads(c.text) >= 4.5 && reads(c.soft) >= 4.5 && reads(c.muted) >= 3.
}

fn readable_tint(theme: &super::resolve::Theme, tint: Rgba, towards: Rgba) -> Rgba {
    let mut wash = tint;
    for _ in 0..24 {
        let surfaces = row_surfaces(theme, [wash, wash]);
        if readable_row(theme, &surfaces) {
            break;
        }
        wash = mix(wash, towards, 0.12);
    }
    wash
}

fn row_surfaces(theme: &super::resolve::Theme, tints: [Rgba; 2]) -> Vec<(&'static str, Rgba)> {
    let c = &theme.chrome;
    let card = with_alpha(c.surface, theme.opacity.cards);
    let solid = opaque(c.glass);
    let ground = with_alpha(solid, theme.opacity.ground);
    let (black, white) = (from_bytes([0; 3]), from_bytes([255; 3]));
    let mut surfaces = Vec::new();
    for (base, desktop) in [(solid, black), (ground, black), (ground, white)] {
        for alpha in [0., 0.06, 0.12] {
            let gradient = with_alpha(c.brand, alpha);
            surfaces
                .extend(tints.map(|wash| ("agent", super::contrast::layered(base, &[card, gradient, wash], desktop))));
        }
    }
    surfaces
}

pub(crate) fn agent_ink(theme: &super::resolve::Theme, ink: Rgba, slot: Option<u8>, selected: bool) -> Rgba {
    let Some(index) = slot else { return ink };
    let (rest, hover) = row_tints(theme, from_bytes(theme.terminal.palette(index)), selected);
    badge_ink(ink, &row_surfaces(theme, [rest, hover]))
}

fn badge_ink(ink: Rgba, surfaces: &[(&'static str, Rgba)]) -> Rgba {
    if super::contrast::worst(ink, surfaces).1 >= 3. {
        return ink;
    }
    super::contrast::fix(ink, surfaces, 3.01).0
}

#[cfg(test)]
mod tests;
