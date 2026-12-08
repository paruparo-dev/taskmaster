use iced::{
	Alignment, Element, Length, padding,
	widget::{Button, Column, Container, Row, Text, space},
};

use crate::{
	Task, minimal_framed_button_style, minimal_framed_container_style, paruparo::task::TaskId,
};

#[derive(Default)]
pub struct TaskView {
	task_id: Option<TaskId>,
}

#[derive(Clone)]
pub enum Message {
	Return,
}

#[allow(dead_code)]
pub enum Action {
	None,
	Return,
}

impl TaskView {
	pub fn new(id: TaskId) -> Self {
		Self { task_id: Some(id) }
	}

	pub fn update(&mut self, message: Message) -> Action {
		match message {
			Message::Return => Action::Return,
		}
	}

	pub fn view<'a>(&self, tasks: &'a [Task]) -> Element<'a, Message> {
		if let Some(task) = tasks.iter().find(|t| Some(t.id) == self.task_id) {
			Container::new(Column::with_children([Row::with_children([
				Button::new(
					Text::new("<")
						.align_x(Alignment::Center)
						.align_y(Alignment::Center),
				)
				.width(30)
				.height(30)
				.padding(padding::horizontal(10))
				.on_press(Message::Return)
				.style(minimal_framed_button_style)
				.into(),
				Container::new(Text::new(&task.id))
					.center(30)
					.padding(padding::horizontal(10))
					.style(minimal_framed_container_style)
					.into(),
				Container::new(Text::new(&task.title))
					.align_left(Length::Fill)
					.center_y(30)
					.padding(padding::horizontal(10))
					.style(minimal_framed_container_style)
					.into(),
			])
			.into()]))
			.align_left(Length::Fill)
			.align_top(Length::Fill)
			.into()
		} else {
			space().into()
		}
	}
}
