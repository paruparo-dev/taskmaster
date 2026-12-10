use iced::{
    Alignment, Element, Length, padding,
    widget::{button, column, container, row, text},
};

use crate::paruparo::{
    custom::{defaults, styles},
    models,
};

#[derive(Default)]
pub struct Panel;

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
        .width(defaults::SYMMETRIC_SIZE)
        .height(defaults::ELEMENT_HEIGHT)
        .padding(padding::horizontal(defaults::PADDING))
        .style(styles::framed_button)
        .on_press(Message::ReturnButtonPressed);
        let task_id_frame = container(text(&task.id))
            .center(defaults::SYMMETRIC_SIZE)
            .padding(padding::horizontal(defaults::PADDING))
            .style(styles::framed_label);
        let task_title_frame = container(text(&task.title))
            .align_left(Length::Fill)
            .center_y(defaults::ELEMENT_HEIGHT)
            .padding(padding::horizontal(defaults::PADDING))
            .style(styles::framed_label);
        let delete_task_button = button(
            text("-")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(defaults::SYMMETRIC_SIZE)
        .height(defaults::ELEMENT_HEIGHT)
        .padding(padding::horizontal(defaults::PADDING))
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
                .spacing(0)
            ]
            .width(Length::Fill)
            .spacing(0),
        )
        .center_x(Length::Fill)
        .align_top(Length::Fill)
        .into()
    }
}
