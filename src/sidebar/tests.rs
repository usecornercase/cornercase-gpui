use gpui::{DefiniteLength, Length, Styled as _, px};

use super::{DragPreview, MARK, SideState, corner, mark_lead, rail, tabs_lead, title_strip};
use crate::app::GAP;
use crate::app::frame::Frame;
use crate::platform::Os;
use crate::ui::brand::mark_size;

#[test]
fn the_title_strip_is_pulled_and_padded_as_its_platform_needs() {
    for os in [Os::Mac, Os::Linux] {
        let (pull, lead) = mark_lead(os);
        let mut strip = title_strip(os);
        let style = strip.style();
        let pulled: Option<Length> = (pull != 0.).then(|| px(pull).into());
        let padded: Option<DefiniteLength> = Some(px(lead).into());
        assert!(style.margin.left == pulled, "{os:?} margin");
        assert!(style.padding.left == padded, "{os:?} padding");
    }
}

#[test]
fn on_a_mac_the_mark_clears_the_traffic_lights() {
    assert_eq!(mark_lead(Os::Mac), (0., 34.));
}

#[test]
fn on_linux_the_title_strip_reaches_over_the_rail_from_the_windows_edge() {
    let (pull, _) = mark_lead(Os::Linux);
    assert!((pull + rail::COLUMN).abs() < f32::EPSILON);
}

#[test]
fn on_linux_the_mark_sits_centred_over_the_rails_icons() {
    let (pull, lead) = mark_lead(Os::Linux);
    let centre = rail::COLUMN + pull + lead + mark_size(MARK) / 2.;
    let rail_centre = GAP + (rail::COLUMN - 2. * GAP) / 2.;
    assert!((centre - rail_centre).abs() < f32::EPSILON);
}

#[test]
fn with_the_sidebar_aside_the_tab_row_starts_where_the_mark_did_on_a_mac() {
    assert!((tabs_lead(Os::Mac) - mark_lead(Os::Mac).1).abs() < f32::EPSILON);
    assert!(tabs_lead(Os::Linux).abs() < f32::EPSILON);
    assert!(tabs_lead(Os::Windows).abs() < f32::EPSILON);
}

#[test]
fn with_the_sidebar_aside_the_mark_keeps_the_corner_off_a_mac() {
    assert!(corner(Os::Mac, Frame::default()).is_none());
    assert!(corner(Os::Linux, Frame::default()).is_some());
    assert!(corner(Os::Windows, Frame::default()).is_some());
}

fn agent_preview() -> (DragPreview, SideState) {
    let (preview, agent_preview) = DragPreview::for_agent("Atlas".into());
    (preview, SideState { agent_preview, ..SideState::default() })
}

#[test]
fn an_active_agent_drag_can_be_cancelled() {
    let (_preview, side) = agent_preview();
    assert!(side.dragging_agent(true));
}

#[test]
fn a_live_preview_alone_does_not_consume_escape_after_release() {
    let (_preview, side) = agent_preview();
    assert!(!side.dragging_agent(false));
}

#[test]
fn an_unrelated_drag_cannot_use_an_expired_or_missing_agent_preview() {
    let (preview, side) = agent_preview();
    drop(preview);
    assert!(!side.dragging_agent(true));
    assert!(!SideState::default().dragging_agent(true));
}
