use iced::{
    Alignment, Element, Length, padding,
    widget::{Id, column, container, operation, row, text, text_input},
};

use crate::paruparo::custom;

const TEXT_INPUT_ID: Id = Id::new("new_task_title_input");

#[derive(Clone)]
pub struct Modal {
    input: String,
}

#[derive(Default)]
pub enum Action {
    #[default]
    None,
    Confirmed(String),
    Cancelled,
}

#[derive(Clone)]
pub enum Message {
    InputChanged(String),
    Submitted(String),
    Cancelled,
}

impl Modal {
    pub fn open() -> (Self, iced::Task<Message>) {
        (
            Self {
                input: String::new(),
            },
            operation::focus(TEXT_INPUT_ID),
        )
    }
    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::InputChanged(input) => {
                self.input = input;
                Action::None
            }
            Message::Submitted(new_title) => Action::Confirmed(new_title),
            Message::Cancelled => Action::Cancelled,
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        let can_submit = !self.input.trim().is_empty();
        custom::frame(
            column![
                container(text("Add New Task").align_y(Alignment::Center))
                    .center_x(Length::Fill)
                    .padding(padding::horizontal(10)),
                container(
                    text_input("New task", &self.input)
                        .id(TEXT_INPUT_ID)
                        .width(Length::Fill)
                        .on_input(Message::InputChanged)
                        .on_submit_maybe(
                            can_submit.then_some(Message::Submitted(self.input.to_owned()))
                        )
                )
                .center_x(200),
                row![
                    custom::framed_button(
                        text("Cancel")
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center)
                    )
                    .width(Length::FillPortion(2))
                    .height(30)
                    .padding(padding::horizontal(10))
                    .on_press(Message::Cancelled),
                    custom::framed_button(
                        text("Add")
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center)
                    )
                    .width(Length::FillPortion(2))
                    .height(30)
                    .padding(padding::horizontal(10))
                    .on_press_maybe(
                        can_submit.then_some(Message::Submitted(self.input.to_owned()))
                    )
                ]
                .spacing(5)
            ]
            .spacing(5),
        )
        .center_x(Length::Shrink)
        .center_y(Length::Shrink)
        .padding(10)
        .into()
    }
}
