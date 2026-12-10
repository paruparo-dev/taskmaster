use iced::{
    Alignment, Element, Length, padding,
    widget::{Column, button, column, container, pick_list, row, text},
};
use strum::VariantArray;

use crate::paruparo::{
    custom::{defaults, elements, styles},
    models,
};

#[derive(Default)]
pub struct Panel {
    pub sort_option: SortOption,
    pub filter_option: FilterOption,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, VariantArray, strum::Display)]
pub enum SortOption {
    #[default]
    Id,
    Title,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, VariantArray, strum::Display)]
pub enum FilterOption {
    #[default]
    None,
}

#[derive(Default)]
pub enum Request {
    #[default]
    None,
    AddTask,
    ViewTask(models::Id),
    DeleteTask(models::Id),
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
            Message::SortOptionChanged(option) => {
                self.sort_option = option;
                Request::None
            }
        }
    }
    pub fn view<'a>(&self, tasks: &'a [models::Task]) -> Element<'a, Message> {
        let mut sorted_tasks: Vec<&models::Task> = tasks.iter().collect();
        match self.sort_option {
            SortOption::Id => sorted_tasks.sort_by_key(|task| task.id),
            SortOption::Title => sorted_tasks.sort_by(|a, b| a.title.cmp(&b.title)),
        }
        // UI PARTS
        let add_task_button = button(
            text("+")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(defaults::SYMMETRIC_SIZE)
        .height(defaults::ELEMENT_HEIGHT)
        .padding(10)
        .style(styles::framed_button)
        .on_press(Message::AddTaskButtonPressed);
        let sort_label = container(text("Sort"))
            .center_y(defaults::ELEMENT_HEIGHT)
            .padding(padding::horizontal(defaults::PADDING))
            .style(styles::framed_label);
        let sort_pick_list = container(
            pick_list(
                SortOption::VARIANTS,
                Some(self.sort_option),
                Message::SortOptionChanged,
            )
            .placeholder("Sort")
            .text_line_height(iced::Pixels(defaults::PICKLIST_LINE_HEIGHT))
            .padding([defaults::PICKLIST_PADDING_HEIGHT, defaults::PADDING as u16])
            .style(styles::framed_pick_list)
            .menu_style(styles::framed_menu_style),
        )
        .height(defaults::ELEMENT_HEIGHT)
        .align_y(Alignment::Center);
        let priority_label = container(text("Priority"))
            .center_x(defaults::LABEL_WIDTH)
            .center_y(defaults::ELEMENT_HEIGHT)
            .padding(padding::horizontal(defaults::PADDING))
            .style(styles::framed_label);
        // UI LAYOUT
        container(
            column![
                row![
                    add_task_button,
                    elements::framed_gap(Length::Fill, defaults::ELEMENT_HEIGHT),
                    sort_label,
                    sort_pick_list
                ]
                .width(Length::Fill),
                row![
                    elements::framed_gap(Length::Fill, defaults::ELEMENT_HEIGHT),
                    priority_label,
                    elements::framed_gap(defaults::WIDTH, defaults::ELEMENT_HEIGHT)
                ]
                .width(Length::Fill),
                Column::with_children(sorted_tasks.iter().map(|task| {
                    // UI PARTS
                    let task_id_label = container(text(&task.id))
                        .center(defaults::SYMMETRIC_SIZE)
                        .padding(padding::horizontal(defaults::PADDING))
                        .style(styles::framed_label);
                    let task_title_label = button(text(&task.title).align_y(Alignment::Center))
                        .width(Length::Fill)
                        .height(defaults::ELEMENT_HEIGHT)
                        .padding(padding::horizontal(defaults::PADDING))
                        .style(styles::framed_button)
                        .on_press(Message::ViewTaskButtonPressed(task.id));
                    let task_priority_display = container(text(task.priority.to_string()))
                        .center_x(defaults::LABEL_WIDTH)
                        .center_y(defaults::ELEMENT_HEIGHT)
                        .padding(padding::horizontal(defaults::PADDING))
                        .style(styles::framed_label);
                    let delete_task_button = button(
                        text("-")
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center),
                    )
                    .width(defaults::SYMMETRIC_SIZE)
                    .height(defaults::ELEMENT_HEIGHT)
                    .padding(padding::horizontal(defaults::PADDING))
                    .style(styles::framed_button)
                    .on_press(Message::DeleteTaskButtonPressed(task.id));
                    // UI LAYOUT
                    row![
                        task_id_label,
                        task_title_label,
                        task_priority_display,
                        delete_task_button
                    ]
                    .width(Length::Fill)
                    .into()
                }))
                .width(Length::Fill)
            ]
            .width(Length::Fill),
        )
        .center_x(Length::Fill)
        .align_top(Length::Fill)
        .into()
    }
}
