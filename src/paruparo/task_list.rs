use iced::{
	Alignment, Element, Length, padding,
	widget::{Button, Column, Container, Row, Text},
};

use crate::{Task, TaskId, minimal_framed_button_style, minimal_framed_container_style};

#[derive(Default)]
pub struct TaskList;

#[derive(Clone)]
pub enum Message {
	ViewTaskPressed(TaskId),
	OpenAddTaskModal,
	DeleteTaskPressed(TaskId),
}

#[allow(dead_code)]
pub enum Action {
	None,
	ViewTask(TaskId),
	DeleteTask(TaskId),
	OpenAddTaskModal,
}

impl TaskList {
	pub fn update(&mut self, message: Message) -> Action {
		match message {
			Message::ViewTaskPressed(id) => Action::ViewTask(id),
			Message::OpenAddTaskModal => Action::OpenAddTaskModal,
			Message::DeleteTaskPressed(id) => Action::DeleteTask(id),
		}
	}

	pub fn view<'a>(&self, tasks: &'a [Task]) -> Element<'a, Message> {
		Container::new(Column::with_children([
			Button::new(
				Text::new("+")
					.align_x(Alignment::Center)
					.align_y(Alignment::Center),
			)
			.width(30)
			.height(30)
			.padding(padding::horizontal(10))
			.on_press(Message::OpenAddTaskModal)
			.style(minimal_framed_button_style)
			.into(),
			Column::with_children(tasks.iter().map(|task| {
				Row::with_children([
					Container::new(Text::new(&task.id))
						.center(30)
						.padding(padding::horizontal(10))
						.style(minimal_framed_container_style)
						.into(),
					Button::new(Text::new(&task.title).align_y(Alignment::Center))
						.width(Length::Fill)
						.height(30)
						.padding(padding::horizontal(10))
						.on_press(Message::ViewTaskPressed(task.id))
						.style(minimal_framed_button_style)
						.into(),
					Button::new(
						Text::new("-")
							.align_x(Alignment::Center)
							.align_y(Alignment::Center),
					)
					.width(30)
					.height(30)
					.padding(padding::horizontal(10))
					.on_press(Message::DeleteTaskPressed(task.id))
					.style(minimal_framed_button_style)
					.into(),
				])
				.into()
			}))
			.into(),
		]))
		.align_left(Length::Fill)
		.align_top(Length::Fill)
		.into()
	}
}
