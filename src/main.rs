mod paruparo;

use iced::{
	Background, Border, Color, Element, Length, Shadow, Size, Theme,
	border::radius,
	widget::{
		Container, Stack, button, container, mouse_area, opaque,
		rule::{self, FillMode},
	},
	window::Position,
};

use crate::paruparo::{
	add_task_modal::{self, AddTaskModal},
	task::{Task, TaskId},
	task_list, task_view,
};

struct App {
	screen: Screen,
	active_modal: Option<Modal>,
	tasks: Vec<Task>,
	next_task_id: TaskId,
	opened_task_id: Option<TaskId>,
}

enum Screen {
	TaskList(task_list::TaskList),
	TaskView(task_view::TaskView),
}

enum Modal {
	AddTask(AddTaskModal),
}

#[derive(Clone)]
enum Message {
	TaskList(task_list::Message),
	TaskView(task_view::Message),
	AddTaskModal(add_task_modal::Message),
	CloseActiveModal,
}

impl App {
	fn boot() -> Self {
		let mut app = Self {
			screen: Screen::TaskList(task_list::TaskList::default()),
			active_modal: None,
			tasks: Vec::new(),
			next_task_id: TaskId(1),
			opened_task_id: None,
		};
		app.add_task("emsi");
		app.add_task("taskmaster");
		app.add_task("Blade Masters");
		app.add_task("Dreams and Nightmares");
		app.add_task("Zombie Game");
		app
	}

	fn update(&mut self, message: Message) -> iced::Task<Message> {
		match message {
			Message::TaskList(message) => {
				let action = if let Screen::TaskList(screen) = &mut self.screen {
					Some(screen.update(message))
				} else {
					None
				};
				if let Some(action) = action {
					match action {
						task_list::Action::None => iced::Task::none(),
						task_list::Action::ViewTask(id) => {
							self.screen = Screen::TaskView(task_view::TaskView::new(id));
							iced::Task::none()
						}
						task_list::Action::DeleteTask(id) => {
							self.delete_task(id);
							iced::Task::none()
						}
						task_list::Action::OpenAddTaskModal => {
							let (modal, focus_task) = add_task_modal::AddTaskModal::new();
							self.active_modal = Some(Modal::AddTask(modal));
							focus_task.map(Message::AddTaskModal)
						}
					}
				} else {
					iced::Task::none()
				}
			}
			Message::TaskView(message) => {
				if let Screen::TaskView(task_view) = &mut self.screen {
					let action = task_view.update(message);
					match action {
						task_view::Action::None => iced::Task::none(),
						task_view::Action::Return => {
							self.opened_task_id = None;
							self.screen = Screen::TaskList(task_list::TaskList::default());
							iced::Task::none()
						}
					}
				} else {
					iced::Task::none()
				}
			}
			Message::AddTaskModal(message) => {
				if let Some(Modal::AddTask(modal)) = &mut self.active_modal {
					match modal.update(message) {
						add_task_modal::Action::None => iced::Task::none(),
						add_task_modal::Action::AddTask(title) => {
							self.add_task(title);
							self.active_modal = None;
							iced::Task::none()
						}
						add_task_modal::Action::CloseModal => {
							self.active_modal = None;
							iced::Task::none()
						}
					}
				} else {
					iced::Task::none()
				}
			}
			Message::CloseActiveModal => {
				self.active_modal = None;
				iced::Task::none()
			}
		}
	}

	fn view(&self) -> Element<'_, Message> {
		let screen = match &self.screen {
			Screen::TaskList(task_list) => task_list.view(&self.tasks).map(Message::TaskList),
			Screen::TaskView(task_view) => task_view.view(&self.tasks).map(Message::TaskView),
		};
		if let Some(active) = &self.active_modal {
			let content = match active {
				Modal::AddTask(m) => m.view().map(Message::AddTaskModal),
			};
			modal(screen, content, Message::CloseActiveModal)
		} else {
			screen
		}
	}

	fn add_task(&mut self, title: impl Into<String>) {
		self.tasks.push(Task::new(self.next_task_id, title.into()));
		self.next_task_id.0 += 1;
	}

	fn delete_task(&mut self, id: TaskId) {
		self.tasks.retain(|t| t.id != id);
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

// MINIMAL FRAMED BUTTONS
#[allow(dead_code)]
fn minimal_framed_button_style(_theme: &Theme, status: button::Status) -> button::Style {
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
fn minimal_framed_container_style(_theme: &Theme) -> container::Style {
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

fn main() -> iced::Result {
	iced::application(App::boot, App::update, App::view)
		.title("taskmaster")
		.resizable(false)
		.window_size(Size::new(500.0, 500.0))
		.position(Position::Centered)
		.run()
}
