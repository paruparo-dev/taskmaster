use std::fmt;

use iced::{
    Alignment, Element, Length, padding,
    widget::{Column, button, column, container, pick_list, row, text},
};
use strum::VariantArray;

use crate::paruparo::{custom::styles, models};

#[derive(Default)]
pub struct Panel {
    pub sort_option: SortOption,
    padding: u32,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, VariantArray)]
pub enum SortOption {
    #[default]
    Id,
    Title,
}

impl fmt::Display for SortOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Id => "Id",
            Self::Title => "Title",
        })
    }
}

#[derive(Default)]
pub enum Request {
    #[default]
    None,
    AddTask,
    ViewTask(models::Id),
    DeleteTask(models::Id),
    SortList,
}

#[derive(Clone)]
pub enum Message {
    AddTaskButtonPressed,
    ViewTaskButtonPressed(models::Id),
    DeleteTaskButtonPressed(models::Id),
    SortOptionChanged(SortOption),
}

impl Panel {
    pub fn update(&mut self, message: Message) -> Request {
        match message {
            Message::AddTaskButtonPressed => Request::AddTask,
            Message::ViewTaskButtonPressed(id) => Request::ViewTask(id),
            Message::DeleteTaskButtonPressed(id) => Request::DeleteTask(id),
            Message::SortOptionChanged(filter) => {
                self.sort_option = filter;
                Request::SortList
            }
        }
    }
    pub fn view<'a>(&self, tasks: &'a [models::Task]) -> Element<'a, Message> {
        // UI PARTS
        let add_task_button = button(
            text("+")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(30)
        .height(30)
        .padding(10)
        .style(styles::framed_button)
        .on_press(Message::AddTaskButtonPressed);
        let sort_pick_list = container(
            pick_list(
                SortOption::VARIANTS,
                Some(self.sort_option),
                Message::SortOptionChanged,
            )
            .placeholder("Sort")
            .style(styles::framed_pick_list)
            .menu_style(styles::framed_menu_style),
        )
        .height(30)
        .align_y(Alignment::Center);
        // UI LAYOUT
        container(
            column![
                row![add_task_button, sort_pick_list]
                    .width(Length::Fill)
                    .spacing(self.padding),
                Column::with_children(tasks.iter().map(|task| {
                    // UI PARTS
                    let task_id_frame = container(text(&task.id))
                        .center(30)
                        .padding(padding::horizontal(10))
                        .style(styles::framed);
                    let task_title_frame = button(text(&task.title).align_y(Alignment::Center))
                        .width(Length::Fill)
                        .height(30)
                        .padding(padding::horizontal(10))
                        .style(styles::framed_button)
                        .on_press(Message::ViewTaskButtonPressed(task.id));
                    let delete_task_button = button(
                        text("-")
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center),
                    )
                    .width(30)
                    .height(30)
                    .padding(padding::horizontal(10))
                    .style(styles::framed_button)
                    .on_press(Message::DeleteTaskButtonPressed(task.id));
                    // UI LAYOUT
                    row![task_id_frame, task_title_frame, delete_task_button]
                        .spacing(self.padding)
                        .into()
                }))
            ]
            .width(Length::Fill)
            .spacing(self.padding),
        )
        .center_x(Length::Fill)
        .align_top(Length::Fill)
        .into()
    }
}
