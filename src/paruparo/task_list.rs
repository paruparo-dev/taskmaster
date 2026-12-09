use iced::{
    Alignment, Element, Length, padding,
    widget::{Column, column, container, row, text},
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
    AddTask,
    ViewTask(models::Id),
    DeleteTask(models::Id),
}

#[derive(Clone)]
pub enum Message {
    AddTaskButtonPressed,
    ViewTaskButtonPressed(models::Id),
    DeleteTaskButtonPressed(models::Id),
}

impl Panel {
    pub fn update(&mut self, message: Message) -> Request {
        match message {
            Message::AddTaskButtonPressed => Request::AddTask,
            Message::ViewTaskButtonPressed(id) => Request::ViewTask(id),
            Message::DeleteTaskButtonPressed(id) => Request::DeleteTask(id),
        }
    }
    pub fn view<'a>(&self, tasks: &'a [models::Task]) -> Element<'a, Message> {
        container(
            column![
                row![
                    custom::framed_button(
                        text("+")
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center)
                    )
                    .width(30)
                    .height(30)
                    .padding(10)
                    .on_press(Message::AddTaskButtonPressed)
                ]
                .width(Length::Fill)
                .spacing(5),
                Column::with_children(tasks.iter().map(|task| {
                    row![
                        custom::frame(text(&task.id))
                            .center(30)
                            .padding(padding::horizontal(10)),
                        custom::framed_button(text(&task.title).align_y(Alignment::Center))
                            .width(Length::Fill)
                            .height(30)
                            .padding(padding::horizontal(10))
                            .on_press(Message::ViewTaskButtonPressed(task.id)),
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
                    .spacing(self.padding)
                    .into()
                }))
            ]
            .width(Length::Fill)
            .spacing(self.padding),
        )
        .center_x(Length::Fill)
        .align_top(Length::Fill)
        .into()
    }
}
