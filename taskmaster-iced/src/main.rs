use std::{fmt::Display, ops::AddAssign};

use iced::{
	Alignment, Element, Length,
	widget::{Button, Column, Row, Text},
};

fn main() -> iced::Result {
	iced::application(App::boot, App::update, App::view)
		.title(App::title)
		.run()
}

struct ElementSize {
	width: Length,
	height: Length,
}

#[derive(Default, Clone, Copy, PartialEq)]
struct Id(u64);

impl Display for Id {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.0)
	}
}

// impl AddAssign for Id {
// 	fn add_assign(&mut self, rhs: Self) {
// 		self.0 += rhs.0
// 	}
// }

#[derive(Default)]
struct Task {
	id: Id,
	title: String,
}

impl Task {
	fn to_string(&self) -> String {
		format!("{} | {}", self.id, &self.title)
	}
}

#[derive(Default)]
struct App {
	tasks: Vec<Task>,
	next_task_id: Id,
	selected_task_id: Option<Id>,
}

#[derive(Clone)]
enum AppMessage {
	SelectTask(Id),
	AddTask(String),
	DeleteTask(Id),
	ReturnToTaskListPanel,
}

const TASK_ITEM_SIZE: ElementSize = ElementSize {
	width: Length::Fill,
	height: Length::Fixed(30.0),
};

impl App {
	fn boot() -> Self {
		let mut app = Self {
			tasks: Vec::default(),
			next_task_id: Id(1),
			selected_task_id: None,
		};

		app.add_task("emsi");
		app.add_task("taskmaster");
		app.add_task("Blade Masters");
		app.add_task("Dreams and Nightmares");
		app.add_task("Zombie Game");

		app
	}
	fn update(&mut self, message: AppMessage) {
		match message {
			AppMessage::SelectTask(id) => self.select_task(id),
			AppMessage::AddTask(title) => self.add_task(title),
			AppMessage::DeleteTask(id) => self.delete_task(id),
			AppMessage::ReturnToTaskListPanel => self.deselect_task(),
		}
	}
	fn view(&self) -> Element<'_, AppMessage> {
		let mut panel = Column::new();
		if let Some(task) = self
			.tasks
			.iter()
			.find(|t| Some(t.id) == self.selected_task_id)
		{
			panel = panel.push(Row::with_children([
				Element::from(Button::new("Return").on_press(AppMessage::ReturnToTaskListPanel)),
				Element::from(
					Text::new(task.to_string())
						.width(TASK_ITEM_SIZE.width)
						.height(TASK_ITEM_SIZE.height)
						.center(),
				),
			]));
		} else {
			panel = panel
				.push(Button::new("Add Task").on_press(AppMessage::AddTask(String::from("test"))));
			for task in &self.tasks {
				panel = panel.push(Row::with_children([
					Element::from(
						Button::new(Text::new(format!("{} | {}", task.id, &task.title)))
							.width(Length::Fill)
							.on_press(AppMessage::SelectTask(task.id)),
					),
					Element::from(
						Button::new(Text::new("Delete").align_x(Alignment::Start))
							.width(Length::Shrink)
							.on_press(AppMessage::DeleteTask(task.id)),
					),
				]))
			}
		}
		panel.into()
	}
	fn title(&self) -> String {
		String::from("taskmaster")
	}
	fn select_task(&mut self, id: Id) {
		self.selected_task_id = Some(id);
	}
	fn deselect_task(&mut self) {
		self.selected_task_id = None;
	}
	fn add_task(&mut self, title: impl Into<String>) {
		self.tasks.push(Task {
			id: self.next_task_id,
			title: title.into(),
		});
		self.next_task_id.0 += 1;
	}
	fn delete_task(&mut self, id: Id) {
		self.tasks.retain(|t| t.id != id);
	}
}
