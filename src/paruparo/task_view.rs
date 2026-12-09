use iced::{
    Alignment, Element, Length, padding,
    widget::{column, container, row, text},
};

use crate::paruparo::{custom, models};

#[derive(Default)]
pub struct Panel {
    padding: u32,
}

#[derive(Default)]
pub enum Request {
    #[default]
    None,
    Return,
    DeleteTask(models::Id),
}

#[derive(Clone)]
pub enum Message {
    ReturnButtonPressed,
    DeleteTaskButtonPressed(models::Id),
}

impl Panel {
    pub fn update(&mut self, message: Message) -> Request {
        match message {
            Message::ReturnButtonPressed => Request::Return,
            Message::DeleteTaskButtonPressed(id) => Request::DeleteTask(id),
        }
    }
    pub fn view<'a>(&self, task: &'a models::Task) -> Element<'a, Message> {
        container(
            column![
                row![
                    custom::framed_button(
                        text("<")
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center),
                    )
                    .width(30)
                    .height(30)
                    .padding(padding::horizontal(10))
                    .on_press(Message::ReturnButtonPressed),
                    custom::frame(text(&task.id))
                        .center(30)
                        .padding(padding::horizontal(10)),
                    custom::frame(text(&task.title))
                        .align_left(Length::Fill)
                        .center_y(30)
                        .padding(padding::horizontal(10)),
                    custom::framed_button(
                        text("-")
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center)
                    )
                    .width(30)
                    .height(30)
                    .padding(padding::horizontal(10))
                    .on_press(Message::DeleteTaskButtonPressed(task.id))
                ]
                .width(Length::Fill)
                .spacing(self.padding)
            ]
            .width(Length::Fill)
            .spacing(self.padding),
        )
        .center_x(Length::Fill)
        .align_top(Length::Fill)
        .into()
    }
}
