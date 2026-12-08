use std::{borrow::Cow, fmt::Display};

use iced::{
	Alignment, Background, Border, Color, Element, Length, Shadow, Size, Theme,
	border::radius,
	padding,
	widget::{
		Button, Column, Container, Row, Stack, Text, TextInput, button, container, mouse_area,
		opaque,
		rule::{self, FillMode},
		text::IntoFragment,
	},
	window::Position,
};

#[derive(Default, Clone, Copy, PartialEq)]
struct TaskId(u64);

impl Display for TaskId {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.0)
	}
}

impl<'a> IntoFragment<'a> for &'a TaskId {
	fn into_fragment(self) -> Cow<'a, str> {
		Cow::Owned(self.0.to_string())
	}
}

#[derive(Default)]
struct Task {
	id: TaskId,
	title: String,
}

#[derive(Clone)]
enum Message {
	OpenTaskPanel(TaskId),
	AddTask(String),
	DeleteTask(TaskId),
	ReturnToTaskListPanel,
	ShowAddTaskModal(bool),
	NewTaskTitleInputChanged(String),
}

struct App {
	tasks: Vec<Task>,
	next_task_id: TaskId,
	opened_task_id: Option<TaskId>,
	show_add_task_modal: bool,
	new_task_title: String,
}

impl App {
	fn boot() -> Self {
		let mut app = Self {
			tasks: Vec::new(),
			next_task_id: TaskId(1),
			opened_task_id: None,
			show_add_task_modal: false,
			new_task_title: String::new(),
		};
		app.add_task("emsi");
		app.add_task("taskmaster");
		app.add_task("Blade Masters");
		app.add_task("Dreams and Nightmares");
		app.add_task("Zombie Game");
		app
	}
	fn update(&mut self, message: Message) {
		match message {
			Message::OpenTaskPanel(id) => self.open_task_panel(id),
			Message::AddTask(title) => {
				self.add_task(title);
				self.show_add_task_modal(false);
			}
			Message::DeleteTask(id) => self.delete_task(id),
			Message::ReturnToTaskListPanel => {
				self.opened_task_id = None;
			}
			Message::ShowAddTaskModal(show) => {
				self.show_add_task_modal(show);
			}
			Message::NewTaskTitleInputChanged(title) => self.new_task_title = title,
		}
	}
	fn view(&self) -> Element<'_, Message> {
		let main_panel;
		if let Some(task) = self
			.tasks
			.iter()
			.find(|t| Some(t.id) == self.opened_task_id)
		{
			main_panel = Container::new(Column::with_children([Row::with_children([
				Button::new(
					Text::new("r")
						.align_x(Alignment::Center)
						.align_y(Alignment::Center),
				)
				.width(30)
				.height(30)
				.padding(padding::horizontal(5))
				.on_press(Message::ReturnToTaskListPanel)
				.style(minimal_framed_button)
				.into(),
				Container::new(Text::new(&task.id))
					.center(30)
					.padding(padding::horizontal(5))
					.style(minimal_framed_container)
					.into(),
				Container::new(Text::new(&task.title))
					.width(Length::Fill)
					.center_y(30)
					.padding(padding::horizontal(5))
					.style(minimal_framed_container)
					.into(),
			])
			.into()]))
			.align_top(Length::Fill);
		} else {
			main_panel = Container::new(Column::with_children([
				Button::new(
					Text::new("a")
						.align_x(Alignment::Center)
						.align_y(Alignment::Center),
				)
				.width(30)
				.height(30)
				.padding(padding::horizontal(5))
				.on_press(Message::ShowAddTaskModal(true))
				.style(minimal_framed_button)
				.into(),
				Column::with_children(self.tasks.iter().map(|task| {
					Row::with_children([
						Container::new(Text::new(&task.id))
							.center(30)
							.padding(padding::horizontal(5))
							.style(minimal_framed_container)
							.into(),
						Button::new(Text::new(&task.title).align_y(Alignment::Center))
							.width(Length::Fill)
							.height(30)
							.padding(padding::horizontal(10))
							.on_press(Message::OpenTaskPanel(task.id))
							.style(minimal_framed_button)
							.into(),
						Button::new(
							Text::new("d")
								.align_x(Alignment::Center)
								.align_y(Alignment::Center),
						)
						.width(30)
						.height(30)
						.padding(padding::horizontal(5))
						.on_press(Message::DeleteTask(task.id))
						.style(minimal_framed_button)
						.into(),
					])
					.into()
				}))
				.into(),
			]))
			.align_top(Length::Fill);
		}
		if self.show_add_task_modal {
			let add_task_modal = Container::new(
				Column::with_children([
					Container::new(Text::new("Add New Task"))
						.center_x(200)
						.center_y(30)
						.padding(padding::horizontal(10))
						// .style(minimal_framed_container)
						.into(),
					TextInput::new("New task", &self.new_task_title)
						.on_input(Message::NewTaskTitleInputChanged)
						.on_submit(Message::AddTask(self.new_task_title.to_owned()))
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
						.on_press(Message::ShowAddTaskModal(false))
						.style(minimal_framed_button)
						.into(),
						Button::new(
							Text::new("Add")
								.align_x(Alignment::Center)
								.align_y(Alignment::Center),
						)
						.width(Length::FillPortion(2))
						.height(30)
						.padding(padding::horizontal(10))
						.on_press(Message::AddTask(self.new_task_title.to_owned()))
						.style(minimal_framed_button)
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
			.style(minimal_framed_container);
			return modal(main_panel, add_task_modal, Message::ShowAddTaskModal(false));
		}

		main_panel.into()
	}
	fn open_task_panel(&mut self, id: TaskId) {
		self.opened_task_id = Some(id);
	}
	fn add_task(&mut self, title: impl Into<String>) {
		self.tasks.push(Task {
			id: self.next_task_id,
			title: title.into(),
		});
		self.next_task_id.0 += 1;
	}
	fn delete_task(&mut self, id: TaskId) {
		self.tasks.retain(|t| t.id != id);
	}
	fn show_add_task_modal(&mut self, show: bool) {
		self.show_add_task_modal = show;
		self.new_task_title.clear();
	}
}

fn modal<'a, Message>(
	base: impl Into<Element<'a, Message>>,
	content: impl Into<Element<'a, Message>>,
	on_blur: Message,
) -> Element<'a, Message>
where
	Message: Clone + 'a,
{
	let mut stack = Stack::new();
	stack = stack.push(base.into());
	stack = stack.push(opaque(
		mouse_area(Container::new(content).center(Length::Fill)).on_press(on_blur),
	));
	stack.into()
}

fn main() -> iced::Result {
	iced::application(App::boot, App::update, App::view)
		.title("taskmaster")
		.resizable(false)
		.window_size(Size::new(500.0, 500.0))
		.position(Position::Centered)
		.run()
}

// MINIMAL FRAMED BUTTONS
#[allow(dead_code)]
fn minimal_framed_button(_theme: &Theme, status: button::Status) -> button::Style {
	let style = button::Style {
		background: Some(Background::Color(Color::BLACK)),
		text_color: Color::WHITE,
		border: Border {
			color: Color::from_rgba(0.2, 0.2, 0.2, 0.2),
			width: 1.0,
			radius: radius(0),
		},
		shadow: Shadow::default(),
		snap: true,
	};
	match status {
		button::Status::Active => style,
		button::Status::Hovered => button::Style {
			background: Some(Background::Color(Color::from_rgb(0.1, 0.1, 0.1))),
			..style
		},
		button::Status::Pressed => button::Style {
			background: Some(Background::Color(Color::from_rgb(0.3, 0.3, 0.3))),
			..style
		},
		button::Status::Disabled => button::Style {
			background: style.background.map(|bg| bg.scale_alpha(0.5)),
			text_color: style.text_color.scale_alpha(0.5),
			..style
		},
	}
}
// MINIMAL FRAMED CONTAINERS
#[allow(dead_code)]
fn minimal_framed_container(_theme: &Theme) -> container::Style {
	container::Style {
		text_color: None,
		background: Some(Background::Color(Color::BLACK)),
		border: Border {
			color: Color::from_rgba(0.2, 0.2, 0.2, 0.2),
			width: 1.0,
			radius: radius(0),
		},
		shadow: Shadow::default(),
		snap: true,
	}
}
// MINIMAL RULE SEPARATOR
#[allow(dead_code)]
fn minimal_rule(_theme: &Theme) -> rule::Style {
	rule::Style {
		color: Color::from_rgb(0.2, 0.2, 0.2),
		radius: radius(0),
		fill_mode: FillMode::Full,
		snap: true,
	}
}
