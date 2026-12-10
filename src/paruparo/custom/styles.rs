use iced::{
    Border, Color, Theme,
    overlay::menu,
    widget::{button, container, pick_list},
};

pub fn framed_label(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgb8(20, 20, 20).into()),
        border: Border {
            color: Color::from_rgb8(70, 70, 70),
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn framed_button(theme: &Theme, status: button::Status) -> button::Style {
    use button::Status::*;
    let frame = framed_label(theme);
    button::Style {
        background: match status {
            Active => frame.background,
            Hovered => Some(Color::from_rgb8(50, 50, 50).into()),
            Pressed => Some(Color::from_rgb8(70, 70, 70).into()),
            Disabled => Some(Color::from_rgba8(5, 5, 5, 0.5).into()),
        },
        text_color: match status {
            Disabled => Color::from_rgba8(100, 100, 100, 0.5),
            _ => frame.text_color.unwrap_or(Color::WHITE),
        },
        border: frame.border,
        shadow: frame.shadow,
        snap: frame.snap,
    }
}

pub fn framed_pick_list(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    use pick_list::Status::*;
    let frame = framed_label(theme);
    let text_color = frame.text_color.unwrap_or(Color::WHITE);
    let background = match status {
        Active => frame.background.unwrap_or(Color::TRANSPARENT.into()),
        Hovered | Opened { .. } => Color::from_rgb8(50, 50, 50).into(),
    };
    pick_list::Style {
        text_color,
        placeholder_color: text_color,
        handle_color: text_color,
        background,
        border: frame.border,
    }
}

pub fn framed_menu_style(theme: &Theme) -> menu::Style {
    let frame = framed_label(theme);
    let text_color = frame.text_color.unwrap_or(Color::WHITE);
    menu::Style {
        background: frame.background.unwrap_or(Color::TRANSPARENT.into()),
        border: frame.border,
        text_color,
        selected_text_color: text_color,
        selected_background: Color::from_rgb8(50, 50, 50).into(),
        shadow: frame.shadow,
    }
}
