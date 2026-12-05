use std::fmt::Display;

#[derive(Default, Clone, Copy, PartialEq)]
pub struct TaskId(u64);

impl Display for TaskId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Default)]
pub struct Task {
    pub id: TaskId,
    pub title: String,
}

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
}

impl Display for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.id, self.title)
    }
}
