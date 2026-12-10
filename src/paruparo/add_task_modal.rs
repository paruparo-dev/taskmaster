use iced::{
    Alignment, Element, Length, padding,
    widget::{Id, button, column, container, operation, row, text, text_input},
};

use crate::paruparo::custom::styles;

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
        // UI PARTS
        let can_submit = !self.input.trim().is_empty();
        let modal_title = container(text("Add New Task").align_y(Alignment::Center))
            .center_x(Length::Fill)
            .padding(padding::horizontal(10));
        let input_field = container(
            text_input("New task", &self.input)
                .id(TEXT_INPUT_ID)
                .width(Length::Fill)
                .on_input(Message::InputChanged)
                .on_submit_maybe(can_submit.then_some(Message::Submitted(self.input.to_owned()))),
        )
        .center_x(200);
        let cancel_button = button(
            text("Cancel")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(Length::FillPortion(2))
        .height(30)
        .padding(padding::horizontal(10))
        .style(styles::framed_button)
        .on_press(Message::Cancelled);
        let add_button = button(
            text("Add")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(Length::FillPortion(2))
        .height(30)
        .padding(padding::horizontal(10))
        .style(styles::framed_button)
        .on_press_maybe(can_submit.then_some(Message::Submitted(self.input.to_owned())));
        // UI LAYOUT
        container(
            column![
                modal_title,
                input_field,
                row![cancel_button, add_button].spacing(5)
            ]
            .spacing(5),
        )
        .center_x(Length::Shrink)
        .center_y(Length::Shrink)
        .padding(10)
        .style(styles::framed)
        .into()
    }
}
