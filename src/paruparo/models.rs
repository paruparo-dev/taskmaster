use std::borrow::Cow;

use iced::widget::text::IntoFragment;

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

#[derive(Clone)]
pub struct Task {
    pub id: Id,
    pub title: String,
}

impl Task {
    pub fn new(id: Id, title: impl Into<String>) -> Self {
        Self {
            id: id,
            title: title.into(),
        }
    }
}
