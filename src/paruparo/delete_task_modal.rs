use iced::{
    Alignment, Element, Length, padding,
    widget::{button, column, container, row, space, text},
};

use crate::paruparo::{
    custom::{defaults, styles},
    models,
};

#[derive(Clone)]
pub struct Modal {
    id_to_delete: Option<models::Id>,
}

#[derive(Default)]
pub enum Action {
    #[default]
    None,
    Confirmed(models::Id),
    Cancelled,
}

#[derive(Clone)]
pub enum Message {
    Confirmed(models::Id),
    Cancelled,
}

impl Modal {
    pub fn open(id: models::Id) -> Self {
        Self {
            id_to_delete: Some(id),
        }
    }
    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::Confirmed(id) => Action::Confirmed(id),
            Message::Cancelled => Action::Cancelled,
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        // UI PARTS
        let Some(id) = self.id_to_delete else {
            return space().into();
        };
        let modal_header = container(text("Confirm Deletion?").align_y(Alignment::Center))
            .center_x(200)
            .padding(padding::horizontal(defaults::PADDING));
        let cancel_button = button(
            text("Cancel")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(Length::FillPortion(2))
        .height(defaults::ELEMENT_HEIGHT)
        .padding(padding::horizontal(defaults::PADDING))
        .style(styles::framed_button)
        .on_press(Message::Cancelled);
        let add_button = button(
            text("Delete")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(Length::FillPortion(2))
        .height(defaults::ELEMENT_HEIGHT)
        .padding(padding::horizontal(defaults::PADDING))
        .style(styles::framed_button)
        .on_press(Message::Confirmed(id));
        // UI LAYOUT
        container(column![modal_header, row![cancel_button, add_button].spacing(5)].spacing(5))
            .center_x(Length::Shrink)
            .center_y(Length::Shrink)
            .padding(defaults::PADDING)
            .style(styles::framed_label)
            .into()
    }
}
