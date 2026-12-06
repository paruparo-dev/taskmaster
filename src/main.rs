use crate::paruparo::tasks_app::TasksApp;

mod paruparo;

fn main() -> eframe::Result {
    eframe::run_native(
        "taskmaster",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(TasksApp::new(cc).load()))),
    )
}
