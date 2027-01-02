use botijo_gpui::{Animate, Botijo, Color, Eyes, Finish, Options, Shape, State, botijo};
use gpui::{Div, ElementId, ParentElement as _, Styled as _, div, px};

use crate::model::bots::{self, Mood, look_at};

const LOOKS: [(Shape, Color, Eyes, Finish); bots::LOOKS.len()] = [
    (Shape::Star, Color::Lilac, Eyes::Oval, Finish::Line),
    (Shape::Circle, Color::Honey, Eyes::Pill, Finish::Gloss),
    (Shape::Ghost, Color::Sky, Eyes::Pill, Finish::Glass),
    (Shape::Cat, Color::Tangerine, Eyes::Dot, Finish::Flat),
    (Shape::Clover, Color::Lime, Eyes::Pill, Finish::Matte),
    (Shape::Circle, Color::Cherry, Eyes::Oval, Finish::Crochet),
    (Shape::Squircle, Color::Mint, Eyes::Pill, Finish::Fuzz),
    (Shape::Circle, Color::Cobalt, Eyes::Pill, Finish::Plush),
    (Shape::Flower, Color::Bubblegum, Eyes::Dot, Finish::Pearl),
    (Shape::Circle, Color::Peach, Eyes::Big, Finish::Gloss),
    (Shape::Heart, Color::Rose, Eyes::Pill, Finish::Flat),
];

fn state(mood: Mood) -> State {
    match mood {
        Mood::Idle => State::Idle,
        Mood::Thinking => State::Thinking,
        Mood::Working => State::Working,
        Mood::Waiting => State::Waiting,
        Mood::Success => State::Success,
        Mood::Error => State::Error,
        Mood::Offline => State::Offline,
    }
}

pub(crate) fn face(id: impl Into<ElementId>, name: &str, look: usize, mood: Mood, size: f32) -> Botijo {
    let (shape, color, eyes, finish) = LOOKS[look % LOOKS.len()];
    let options = Options::new(name).shape(shape).color(color).eyes(eyes).finish(finish);
    let options = options.state(state(mood)).size(f64::from(size)).animate(Animate::Hover);
    botijo(id, options)
}

pub(crate) fn crowd(id: &'static str, names: &[&str], size: f32) -> Div {
    let overlap = (size * 0.28).round();
    let faces = names.iter().enumerate().map(|(at, name)| {
        let face = face((id, at), name, look_at(name), Mood::Idle, size);
        if at == 0 { face } else { face.ml(px(-overlap)) }
    });
    div().flex().items_end().children(faces)
}
