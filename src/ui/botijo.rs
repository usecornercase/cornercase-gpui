use botijo_gpui::{Animate, Botijo, Options, State, botijo};
use gpui::{Div, ElementId, ParentElement as _, Styled as _, div, px};

use crate::model::bots::Mood;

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

pub(crate) fn face(id: impl Into<ElementId>, name: &str, mood: Mood, size: f32) -> Botijo {
    let options = Options::new(name).state(state(mood)).size(f64::from(size)).animate(Animate::Hover);
    botijo(id, options)
}

pub(crate) fn crowd(id: &'static str, names: &[&str], size: f32) -> Div {
    let overlap = (size * 0.28).round();
    let faces = names.iter().enumerate().map(|(at, name)| {
        let face = face((id, at), name, Mood::Idle, size);
        if at == 0 { face } else { face.ml(px(-overlap)) }
    });
    div().flex().items_end().children(faces)
}
