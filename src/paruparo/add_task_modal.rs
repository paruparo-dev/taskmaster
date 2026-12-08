use iced::{
	Alignment, Element, Length, padding,
	widget::{Button, Column, Container, Id, Row, Text, TextInput, operation},
};

use crate::{minimal_framed_button_style, minimal_framed_container_style};

pub struct AddTaskModal {
	input: String,
}

const NEW_TASK_TITLE_INPUT_ID: Id = Id::new("new_task_title_input");

#[derive(Clone)]
pub enum Message {
	Confirmed(String),
	Cancelled,
	InputChanged(String),
}

pub enum Action {
	None,
	AddTask(String),
	CloseModal,
}

impl AddTaskModal {
	pub fn new() -> (Self, iced::Task<Message>) {
		(
			Self {
				input: String::new(),
			},
			operation::focus(NEW_TASK_TITLE_INPUT_ID),
		)
	}
	pub fn update(&mut self, message: Message) -> Action {
		match message {
			Message::Confirmed(new_title) => Action::AddTask(new_title),
			Message::Cancelled => Action::CloseModal,
			Message::InputChanged(input) => {
				self.input = input;
				Action::None
			}
		}
	}

	pub fn view(&self) -> Element<'_, Message> {
		let can_submit = !self.input.trim().is_empty();
		Container::new(
			Column::with_children([
				Container::new(Text::new("Add New Task"))
					.center_x(200)
					.center_y(30)
					.padding(padding::horizontal(10))
					// .style(minimal_framed_container)
					.into(),
				TextInput::new("New task", &self.input)
					.id(NEW_TASK_TITLE_INPUT_ID)
					.on_input(Message::InputChanged)
					.on_submit_maybe(
						can_submit.then_some(Message::Confirmed(self.input.to_owned())),
					)
					.into(),
				Row::with_children([
					Button::new(
						Text::new("Cancel")
							.align_x(Alignment::Center)
							.align_y(Alignment::Center),
					)
					.width(Length::FillPortion(2))
					.height(30)
					.padding(padding::horizontal(10))
					.on_press(Message::Cancelled)
					.style(minimal_framed_button_style)
					.into(),
					Button::new(
						Text::new("Add")
							.align_x(Alignment::Center)
							.align_y(Alignment::Center),
					)
					.width(Length::FillPortion(2))
					.height(30)
					.padding(padding::horizontal(10))
					.on_press_maybe(can_submit.then_some(Message::Confirmed(self.input.to_owned())))
					.style(minimal_framed_button_style)
					.into(),
				])
				.spacing(5)
				.into(),
			])
			.spacing(5),
		)
		.center_x(Length::Shrink)
		.center_y(Length::Shrink)
		.padding(10)
		.style(minimal_framed_container_style)
		.into()
	}
}
