use eframe::egui::{
	Align, CentralPanel, Color32, Context, CornerRadius, Frame, Layout, Margin, Separator, Ui,
	Vec2, style::StyleModifier, vec2,
};

use crate::paruparo::{
	add_task_modal::AddTaskModal,
	framed_button::FramedButton,
	framed_label::FramedLabel,
	my_combo_box::{MyComboBox, MyComboBoxOption},
	task::{Task, TaskId, TaskPriority, TaskStatus},
};

#[derive(Default)]
pub struct TasksApp {
	tasks: Vec<Task>,
	next_task_id: u64,
	opened_task_id: Option<TaskId>,
	task_id_to_delete: Option<TaskId>,
	add_task_modal: AddTaskModal,
}

#[allow(dead_code)]
impl TasksApp {
	// MAIN APP
	const MAIN_BG_COLOR: Color32 = Color32::BLACK;
	// TASK ITEM
	const TASK_ITEM_HEIGHT: f32 = 30.0;
	pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
		Self::default()
	}
	pub fn load(mut self) -> Self {
		self.next_task_id = 100;
		self.add_initial_tasks_test();
		self
	}
	pub fn add_initial_tasks_test(&mut self) {
		self.add_task("emsi");
		self.add_task("Zombie Game");
		self.add_task("taskmaster");
		self.add_task("Dreams and Nightmares");
	}
	pub fn add_task(&mut self, title: impl Into<String>) {
		self.next_task_id += 1;
		self.tasks.push(
			Task::new()
				.id(self.next_task_id)
				.title(title.into().to_owned()),
		);
	}
	pub fn delete_task<'a>(&mut self, id: &'a TaskId) {
		self.tasks.retain(|t| &t.id != id);
	}
	pub fn get_task_count(&self) -> usize {
		self.tasks.len()
	}
}

impl eframe::App for TasksApp {
	fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
		CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
			ui.spacing_mut().item_spacing = Vec2::ZERO;
			if let Some(task) = self
				.tasks
				.iter()
				.find(|t| Some(t.id) == self.opened_task_id)
			{
				// OPENED TASK PANEL
				ui.vertical(|ui| {
					// TASK PANEL TOP BAR
					ui.with_layout(Layout::left_to_right(Align::TOP), |ui| {
						// RETURN TO TASKS LIST BUTTON
						if FramedButton::new().center_text("Return").show(ui).clicked() {
							self.opened_task_id = None;
						}
						ui.add(Separator::default().spacing(1.0));
						// OPENED TASK FRAMED LABEL
						FramedLabel::new(&task.title)
							.width(ui.available_width())
							// .halign(Align::LEFT)
							// .inner_margin(Margin::symmetric(8, 0))
							.show(ui);
					});
				});
			} else {
				// TASKS LIST PANEL
				ui.vertical(|ui| {
					// TASKS LIST TOP BAR
					ui.horizontal(|ui| {
						FramedLabel::new(format!("Tasks: {}", self.tasks.len()))
							.inner_margin(Margin::symmetric(8, 0))
							.show(ui);
						ui.add(Separator::default().spacing(1.0));
						if FramedButton::new()
							.center_text("Add task")
							.show(ui)
							.clicked()
						{
							self.add_task_modal.open();
						}
						ui.add(Separator::default().spacing(1.0));
					});
					ui.add(Separator::default().spacing(1.0));
					// TASK ITEMS
					for task in &mut self.tasks {
						// TASK ITEM
						ui.allocate_ui_with_layout(
							vec2(ui.available_width(), Self::TASK_ITEM_HEIGHT),
							Layout::right_to_left(Align::Center),
							|ui| {
								// DELETE TASK BUTTON
								if FramedButton::new().center_text("Delete").show(ui).clicked() {
									self.task_id_to_delete = Some(task.id);
								}
								ui.add(Separator::default().spacing(1.0));
								// TASK PRIORITY COMBO BOX
								MyComboBox::new(format!("task_priority_{}", task.id))
									.popup_style(StyleModifier::new(|s| {
										s.visuals.menu_corner_radius = CornerRadius::ZERO;
										s.spacing.menu_margin = Margin::ZERO;
										s.spacing.item_spacing = Vec2::ZERO;
									}))
									.options(TaskPriority::all())
									.show(ui, &mut task.priority);
								ui.add(Separator::default().spacing(1.0));
								// TASK PRIORITY FRAMED LABEL
								FramedLabel::new("Priority:")
									.inner_margin(Margin::symmetric(8, 0))
									.show(ui);
								ui.add(Separator::default().spacing(1.0));
								// TASK STATUS COMBO BOX
								MyComboBox::new(format!("task_status_{}", task.id))
									.popup_style(StyleModifier::new(|s| {
										s.visuals.menu_corner_radius = CornerRadius::ZERO;
										s.spacing.menu_margin = Margin::ZERO;
										s.spacing.item_spacing = Vec2::ZERO;
									}))
									.options(TaskStatus::all())
									.show(ui, &mut task.status);
								ui.add(Separator::default().spacing(1.0));
								// TASK STATUS FRAMED LABEL
								FramedLabel::new("Status:")
									.inner_margin(Margin::symmetric(8, 0))
									.show(ui);
								ui.add(Separator::default().spacing(1.0));
								// OPEN TASK BUTTON
								if FramedButton::new()
									.left_text(&task.title)
									.width(ui.available_width())
									.show(ui)
									.clicked()
								{
									self.opened_task_id = Some(task.id);
								}
							},
						);
						ui.add(Separator::default().spacing(1.0));
					}
				});
			}
		});

		if let Some(new_title) = self.add_task_modal.show(ui) {
			self.add_task(new_title);
		}
	}
	fn logic(&mut self, _ctx: &Context, _frame: &mut eframe::Frame) {
		if let Some(id) = self.task_id_to_delete {
			self.delete_task(&id);
		}
	}
}
