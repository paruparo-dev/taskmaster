use std::borrow::Cow;

use iced::widget::text::IntoFragment;
use strum::VariantArray;

#[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(u64);

impl Id {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

impl<'a> IntoFragment<'a> for &'a Id {
    fn into_fragment(self) -> iced::widget::text::Fragment<'a> {
        Cow::Owned(self.0.to_string())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, VariantArray, strum::Display)]
pub enum Priority {
    Low,
    Normal,
    High,
    Critical,
}

#[derive(Clone)]
pub struct Task {
    pub id: Id,
    pub title: String,
    pub priority: Priority,
}

impl Task {
    pub fn new(id: Id, title: impl Into<String>) -> Self {
        Self {
            id: id,
            title: title.into(),
            priority: Priority::Normal,
        }
    }
}
