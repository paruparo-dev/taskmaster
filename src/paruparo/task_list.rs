use std::iter;

use iced::{
    Alignment, Element, Length, Pixels, padding,
    widget::{Column, button, column, container, pick_list, row, space, text},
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
    Priority,
}

const PRIORITY_STRING: &'static str = "Priority";
#[derive(Default, Clone, Copy, PartialEq, Eq, strum::Display)]
pub enum FilterOption {
    #[default]
    All,
    #[strum(to_string = "{PRIORITY_STRING}: {0}")]
    Priority(models::Priority),
}

impl FilterOption {
    pub fn options() -> Vec<Self> {
        iter::once(Self::All)
            .chain(
                models::Priority::VARIANTS
                    .iter()
                    .cloned()
                    .map(Self::Priority),
            )
            .collect()
    }
}

#[derive(Default)]
pub enum Request {
    #[default]
    None,
    AddTask,
    ViewTask(models::Id),
    DeleteTask(models::Id),
    ChangeTaskPriority(models::Id, models::Priority),
    RenameTask(models::Id, String),
}

#[derive(Clone)]
pub enum Message {
    AddTaskButtonPressed,
    ViewTaskButtonPressed(models::Id),
    DeleteTaskButtonPressed(models::Id),
    SortOptionChanged(SortOption),
    FilterOptionChanged(FilterOption),
    TaskPriorityChanged(models::Id, models::Priority),
    RenameTaskButtonPressed(models::Id, String),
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
            Message::FilterOptionChanged(option) => {
                self.filter_option = option;
                Request::None
            }
            Message::TaskPriorityChanged(id, priority) => Request::ChangeTaskPriority(id, priority),
            Message::RenameTaskButtonPressed(id, title) => Request::RenameTask(id, title),
        }
    }
    pub fn view<'a>(&self, tasks: &'a [models::Task]) -> Element<'a, Message> {
        let mut displayed_tasks: Vec<&models::Task> = tasks.iter().collect();
        match self.sort_option {
            SortOption::Id => displayed_tasks.sort_by_key(|task| task.id),
            SortOption::Title => displayed_tasks.sort_by(|a, b| a.title.cmp(&b.title)),
            SortOption::Priority => displayed_tasks.sort_by(|a, b| b.priority.cmp(&a.priority)),
        }
        match self.filter_option {
            FilterOption::All => {}
            FilterOption::Priority(priority) => {
                displayed_tasks.retain(|task| task.priority == priority)
            }
        }
        // UI PARTS
        let add_task_button = button(
            text("+")
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .width(defaults::SIZE)
        .height(defaults::HEIGHT)
        .padding(defaults::PADDING)
        .style(styles::framed_button)
        .on_press(Message::AddTaskButtonPressed);
        let sort_label = container(text("Sort"))
            .center_y(defaults::HEIGHT)
            .padding(padding::horizontal(defaults::PADDING))
            .style(styles::framed);
        let sort_pick_list = container(
            pick_list(
                SortOption::VARIANTS,
                Some(self.sort_option),
                Message::SortOptionChanged,
            )
            .placeholder("Sort")
            .text_line_height(Pixels(defaults::PICK_LIST_LINE_HEIGHT))
            .padding([defaults::PICK_LIST_PADDING_HEIGHT, defaults::PADDING as u16])
            .style(styles::framed_pick_list)
            .menu_style(styles::framed_menu_style),
        )
        .height(defaults::HEIGHT)
        .align_y(Alignment::Center);
        let filter_label = container(text("Filter"))
            .center_y(defaults::HEIGHT)
            .padding(padding::horizontal(defaults::PADDING))
            .style(styles::framed);
        let filter_pick_list = container(
            pick_list(
                FilterOption::options(),
                Some(self.filter_option),
                Message::FilterOptionChanged,
            )
            .placeholder("Filter")
            .text_line_height(Pixels(defaults::PICK_LIST_LINE_HEIGHT))
            .padding([defaults::PICK_LIST_PADDING_HEIGHT, defaults::PADDING as u16])
            .style(styles::framed_pick_list)
            .menu_style(styles::framed_menu_style),
        )
        .height(defaults::HEIGHT)
        .align_y(Alignment::Center);
        let priority_label = container(text("Priority"))
            .align_left(defaults::PICK_LIST_WIDTH)
            .center_y(defaults::HEIGHT)
            .padding(padding::horizontal(defaults::PADDING))
            .style(styles::framed);
        // UI LAYOUT
        container(
            Column::with_children([
                row![
                    add_task_button,
                    elements::framed_gap(Length::Fill, defaults::HEIGHT),
                    sort_label,
                    sort_pick_list,
                    filter_label,
                    filter_pick_list,
                ]
                .width(Length::Fill)
                .into(),
                if !displayed_tasks.is_empty() {
                    row![
                        elements::framed_gap(Length::Fill, defaults::HEIGHT),
                        priority_label,
                        elements::framed_gap(defaults::WIDTH, defaults::HEIGHT)
                    ]
                    .width(Length::Fill)
                    .into()
                } else {
                    space().into()
                },
                Column::with_children(displayed_tasks.iter().map(|task| {
                    let id = task.id;
                    let title = &task.title;
                    // UI PARTS
                    let task_id_label = container(text(&task.id))
                        .center(defaults::SIZE)
                        .padding(padding::horizontal(defaults::PADDING))
                        .style(styles::framed);
                    let task_title_label = button(text(&task.title).align_y(Alignment::Center))
                        .width(Length::Fill)
                        .height(defaults::HEIGHT)
                        .padding(padding::horizontal(defaults::PADDING))
                        .style(styles::framed_button)
                        .on_press(Message::ViewTaskButtonPressed(id));
                    let task_priority_pick_list = container(
                        pick_list(
                            models::Priority::VARIANTS,
                            Some(&task.priority),
                            move |priority| Message::TaskPriorityChanged(id, priority),
                        )
                        .placeholder("Filter")
                        .width(defaults::PICK_LIST_WIDTH)
                        .text_line_height(Pixels(defaults::PICK_LIST_LINE_HEIGHT))
                        .padding([defaults::PICK_LIST_PADDING_HEIGHT, defaults::PADDING as u16])
                        .style(styles::framed_pick_list)
                        .menu_style(styles::framed_menu_style),
                    );
                    let delete_task_button = button(
                        text("-")
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center),
                    )
                    .width(defaults::SIZE)
                    .height(defaults::HEIGHT)
                    .padding(padding::horizontal(defaults::PADDING))
                    .style(styles::framed_button)
                    .on_press(Message::DeleteTaskButtonPressed(id));
                    // UI LAYOUT
                    let task_title_label_with_menu =
                        iced_aw::ContextMenu::new(task_title_label, move || {
                            // UI PARTS
                            let rename_context_menu_button = button("Rename")
                                .width(defaults::CONTEXT_MENU_WIDTH)
                                .style(styles::framed_button)
                                .on_press(Message::RenameTaskButtonPressed(id, title.clone()));
                            let delete_context_menu_button = button("Delete")
                                .width(defaults::CONTEXT_MENU_WIDTH)
                                .style(styles::framed_button)
                                .on_press(Message::DeleteTaskButtonPressed(id));
                            // UI LAYOUT
                            column![rename_context_menu_button, delete_context_menu_button,].into()
                        });
                    row![
                        task_id_label,
                        task_title_label_with_menu,
                        task_priority_pick_list,
                        delete_task_button
                    ]
                    .width(Length::Fill)
                    .into()
                }))
                .width(Length::Fill)
                .into(),
            ])
            .width(Length::Fill),
        )
        .center_x(Length::Fill)
        .align_top(Length::Fill)
        .into()
    }
}
