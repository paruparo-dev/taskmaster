use iced::{
    Alignment, Element, Length, Pixels, padding,
    widget::{Id, button, column, container, operation, row, text, text_input},
};

use crate::paruparo::custom::{defaults, styles};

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
        // UI PARTS
        let modal_title = container(text("Add New Task").align_y(Alignment::Center))
            .center_x(Length::Fill)
            .padding(padding::horizontal(defaults::PADDING));
        let title_input = container(
            text_input("New task", &self.input)
                .id(TEXT_INPUT_ID)
                .width(Length::Fill)
                .line_height(Pixels(defaults::TEXT_INPUT_LINE_HEIGHT))
                .padding([
                    defaults::TEXT_INPUT_PADDING_HEIGHT,
                    defaults::PADDING as u16,
                ])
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
        .height(defaults::HEIGHT)
        .padding(padding::horizontal(defaults::PADDING))
        .style(styles::framed_button)
        .on_press(Message::Cancelled);
        let confirm_button = button(
            text("Add")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(Length::FillPortion(2))
        .height(defaults::HEIGHT)
        .padding(padding::horizontal(defaults::PADDING))
        .style(styles::framed_button)
        .on_press_maybe(can_submit.then_some(Message::Submitted(self.input.to_owned())));
        // UI LAYOUT
        container(
            column![
                modal_title,
                title_input,
                row![cancel_button, confirm_button].spacing(5)
            ]
            .spacing(5),
        )
        .center_x(Length::Shrink)
        .center_y(Length::Shrink)
        .padding(defaults::PADDING)
        .style(styles::framed)
        .into()
    }
}
