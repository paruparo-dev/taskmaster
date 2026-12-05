use eframe::egui;

use crate::paruparo::task;

#[derive(Default)]
pub struct TasksApp {
    tasks: Vec<task::Task>,
    next_task_id: u64,
    opened_task_id: Option<task::TaskId>,
    task_id_to_delete: Option<task::TaskId>,
}

impl TasksApp {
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
        self.add_task("Tasks App");
        self.add_task("Dreams and Nightmares");
    }
    pub fn add_task(&mut self, title: impl Into<String>) {
        self.next_task_id += 1;
        self.tasks
            .push(task::Task::new().id(self.next_task_id).title(title));
    }
    pub fn delete_task<'a>(&mut self, id: &'a task::TaskId) {
        self.tasks.retain(|t| &t.id != id);
    }
    pub fn get_task_by_id<'a>(&self, id: &'a task::TaskId) -> Option<&task::Task> {
        self.tasks.iter().find(|t| &t.id == id)
    }
}

impl eframe::App for TasksApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(task) = self
                .tasks
                .iter()
                .find(|t| Some(t.id) == self.opened_task_id)
            {
                // OPENED TASK PANEL
                ui.vertical(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(ui.available_width(), 30.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let return_button = ui.add_sized(
                                egui::Vec2::new(30.0, 30.0),
                                egui::Button::new("Return").corner_radius(0),
                            );
                            if return_button.clicked() {
                                self.opened_task_id = None;
                            }
                            egui::Frame::new()
                                .fill(egui::Color32::from_gray(50))
                                .corner_radius(0)
                                .show(ui, |ui| {
                                    ui.allocate_ui_with_layout(
                                        egui::Vec2::new(ui.available_width(), 30.0),
                                        egui::Layout::left_to_right(egui::Align::LEFT),
                                        |ui| {
                                            ui.add_sized(
                                                [ui.available_width(), 30.0],
                                                egui::Label::new(&task.title),
                                            );
                                        },
                                    )
                                });
                        },
                    );
                });
            } else {
                // TASKS LIST PANEL
                ui.vertical(|ui| {
                    for task in &self.tasks {
                        let task_button_height = 30.0;
                        ui.allocate_ui_with_layout(
                            egui::Vec2::new(ui.available_width(), task_button_height),
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                let delete_task_button = ui.add(
                                    egui::Button::new("Delete")
                                        .min_size(egui::Vec2::new(30.0, 30.0))
                                        .corner_radius(0),
                                );
                                if delete_task_button.clicked() {
                                    self.task_id_to_delete = Some(task.id);
                                }
                                let open_task_button = ui.add_sized(
                                    [ui.available_width(), task_button_height],
                                    egui::Button::new("")
                                        .left_text(&task.title)
                                        .min_size(egui::Vec2::new(30.0, 30.0))
                                        .corner_radius(0)
                                        .sense(egui::Sense::click_and_drag()),
                                );
                                if open_task_button.clicked() {
                                    self.opened_task_id = Some(task.id);
                                }
                            },
                        );
                    }
                });
            }
        });
    }
    fn logic(&mut self, _ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(id) = self.task_id_to_delete {
            self.delete_task(&id);
        }
    }
}
