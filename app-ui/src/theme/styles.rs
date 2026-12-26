use super::*;
use realnative::prelude::*;

#[rn::style]
pub fn panel(view: View) -> View {
    view.padding(SPACE_L)
        .background(PAGE)
        .corner_radius(CARD_RADIUS)
        .border(1.0, BORDER)
}

#[rn::style]
pub fn eyebrow(view: View) -> View {
    view.font(EYEBROW).color(PRIMARY)
}
