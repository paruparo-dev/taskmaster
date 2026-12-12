use iced::{
    Alignment, Element, Length, Pixels, padding,
    widget::{Id, button, column, container, operation, row, space, text, text_input},
};

use crate::paruparo::{
    custom::{defaults, styles},
    models,
};

const TEXT_INPUT_ID: Id = Id::new("new_task_title_input");

#[derive(Clone)]
pub struct Modal {
    input: String,
    id_to_rename: Option<models::Id>,
    title: Option<String>,
}

#[derive(Default)]
pub enum Action {
    #[default]
    None,
    Confirmed(models::Id, String),
    Cancelled,
}

#[derive(Clone)]
pub enum Message {
    InputChanged(String),
    Submitted(models::Id, String),
    Cancelled,
}

impl Modal {
    pub fn open(id: models::Id, title: String) -> (Self, iced::Task<Message>) {
        (
            Self {
                input: String::new(),
                id_to_rename: Some(id),
                title: Some(title),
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
            Message::Submitted(id, new_title) => Action::Confirmed(id, new_title),
            Message::Cancelled => Action::Cancelled,
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        let Some(id) = self.id_to_rename else {
            return space().into();
        };
        let Some(current_title) = &self.title else {
            return space().into();
        };
        let can_submit = !self.input.trim().is_empty();
        // UI PARTS
        let modal_title = container(text("Rename Task").align_y(Alignment::Center))
            .center_x(Length::Fill)
            .padding(padding::horizontal(defaults::PADDING));
        let title_input = container(
            text_input(&current_title, &self.input)
                .id(TEXT_INPUT_ID)
                .width(Length::Fill)
                .line_height(Pixels(defaults::TEXT_INPUT_LINE_HEIGHT))
                .padding([
                    defaults::TEXT_INPUT_PADDING_HEIGHT,
                    defaults::PADDING as u16,
                ])
                .on_input(Message::InputChanged)
                .on_submit_maybe(
                    can_submit.then_some(Message::Submitted(id, self.input.to_owned())),
                ),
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
            text("Rename")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(Length::FillPortion(2))
        .height(defaults::HEIGHT)
        .padding(padding::horizontal(defaults::PADDING))
        .style(styles::framed_button)
        .on_press_maybe(can_submit.then_some(Message::Submitted(id, self.input.to_owned())));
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
