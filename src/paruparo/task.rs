use std::{borrow::Cow, fmt::Display};

use iced::widget::text::IntoFragment;

#[derive(Default, Clone, Copy, PartialEq)]
pub struct TaskId(pub(crate) u64);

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

#[derive(Default, Clone)]
pub struct Task {
	pub id: TaskId,
	pub title: String,
}

#[allow(dead_code)]
impl Task {
	pub fn new(id: TaskId, title: impl Into<String>) -> Self {
		Self {
			id,
			title: title.into(),
		}
	}
}
