use iced::{
    Length,
    widget::{Container, container, space},
};

use crate::paruparo::custom::styles;

pub fn framed_gap<'a, Message: 'a>(
    width: impl Into<Length>,
    height: impl Into<Length>,
) -> Container<'a, Message> {
    container(space())
        .width(width)
        .height(height)
        .style(styles::framed_label)
}
