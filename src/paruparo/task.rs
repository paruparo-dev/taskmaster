use std::fmt::Display;

use strum_macros::EnumIter;

use crate::paruparo::my_combo_box::MyComboBoxOption;

#[derive(Default, Clone, Copy, PartialEq)]
pub struct TaskId(u64);

impl Display for TaskId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Default, PartialEq, Clone, EnumIter)]
pub enum TaskStatus {
    #[default]
    Planned,
    InProgress,
    Completed,
}

impl MyComboBoxOption for TaskStatus {
    fn as_str<'a>(&self) -> &'a str {
        match self {
            TaskStatus::Planned => "Planned",
            TaskStatus::InProgress => "In Progress",
            TaskStatus::Completed => "Completed",
        }
    }
}

#[derive(Default, PartialEq, Clone, EnumIter)]
pub enum TaskPriority {
    Low,
    #[default]
    Normal,
    High,
}

impl MyComboBoxOption for TaskPriority {
    fn as_str<'a>(&self) -> &'a str {
        match self {
            TaskPriority::Low => "Low",
            TaskPriority::Normal => "Normal",
            TaskPriority::High => "High",
        }
    }
}

#[derive(Default)]
pub struct Task {
    pub id: TaskId,
    pub title: String,
    pub status: TaskStatus,
    pub priority: TaskPriority,
}

#[allow(dead_code)]
impl Task {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn id(mut self, id: u64) -> Self {
        self.id = TaskId(id);
        self
    }
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
    pub fn status(mut self, status: TaskStatus) -> Self {
        self.status = status;
        self
    }
    pub fn priority(mut self, priority: TaskPriority) -> Self {
        self.priority = priority;
        self
    }
}

impl Display for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.id, self.title)
    }
}
