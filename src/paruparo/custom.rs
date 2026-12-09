use iced::{
    Border, Color, Element,
    widget::{Button, Container, button, container},
};

pub fn frame<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
) -> Container<'a, Message> {
    container(content).style(|_| container::Style {
        background: Some(Color::from_rgb8(20, 20, 20).into()),
        border: Border {
            color: Color::from_rgb8(70, 70, 70),
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    })
}

pub fn framed_button<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
) -> Button<'a, Message> {
    button(content).style(|_, status| {
        use button::Status::*;
        let background = match status {
            Active => Color::from_rgb8(20, 20, 20),
            Hovered => Color::from_rgb8(50, 50, 50),
            Pressed => Color::from_rgb8(70, 70, 70),
            Disabled => Color::from_rgba8(5, 5, 5, 0.5),
        };

        button::Style {
            background: Some(background.into()),
            text_color: match status {
                Disabled => Color::from_rgba8(100, 100, 100, 0.5),
                _ => Color::WHITE,
            },
            border: Border {
                color: Color::from_rgb8(70, 70, 70),
                width: 1.0,
                radius: 0.0.into(),
            },
            ..button::Style::default()
        }
    })
}
