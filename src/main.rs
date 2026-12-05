mod paruparo;

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "taskmaster",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(paruparo::tasks_app::TasksApp::new(cc).load()))),
    )
}
