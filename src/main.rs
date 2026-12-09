use iced::Size;

use crate::paruparo::app;

mod paruparo;

fn main() -> iced::Result {
    iced::application(app::App::boot, app::App::update, app::App::view)
        .title("taskmaster")
        .window_size(Size::new(400.0, 600.0))
        .centered()
        .resizable(false)
        .run()
}
