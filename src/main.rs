use iced::{Size, window};

use crate::paruparo::app;

mod paruparo;

fn main() -> iced::Result {
    iced::application(app::App::boot, app::App::update, app::App::view)
        .title("taskmaster")
        .window(window::Settings {
            size: Size::new(600.0, 600.0),
            min_size: Some(Size::new(600.0, 600.0)),
            ..Default::default()
        })
        .centered()
        // .resizable(false)
        .run()
}
