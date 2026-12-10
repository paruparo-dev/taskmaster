use iced::{
    Alignment, Element, Length, padding,
    widget::{button, column, container, row, text},
};

use crate::paruparo::{custom::styles, models};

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
        // UI PARTS
        let return_button = button(
            text("<")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(30)
        .height(30)
        .padding(padding::horizontal(10))
        .style(styles::framed_button)
        .on_press(Message::ReturnButtonPressed);
        let task_id_frame = container(text(&task.id))
            .center(30)
            .padding(padding::horizontal(10))
            .style(styles::framed);
        let task_title_frame = container(text(&task.title))
            .align_left(Length::Fill)
            .center_y(30)
            .padding(padding::horizontal(10))
            .style(styles::framed);
        let delete_task_button = button(
            text("-")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(30)
        .height(30)
        .padding(padding::horizontal(10))
        .style(styles::framed_button)
        .on_press(Message::DeleteTaskButtonPressed(task.id));
        // UI LAYOUT
        container(
            column![
                row![
                    return_button,
                    task_id_frame,
                    task_title_frame,
                    delete_task_button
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
