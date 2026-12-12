use iced::{
    Color, Element, Length,
    widget::{Stack, container, mouse_area, opaque, space},
};

use crate::paruparo::{
    add_task_modal, delete_task_modal, models, rename_task_modal, task_list, task_view,
};

pub struct App {
    tasks: Vec<models::Task>,
    // cached_tasks: Vec<models::Task>,
    next_task_id: u64,
    active_task_id: Option<models::Id>,
    central_panel: Panel,
    task_list: task_list::Panel,
    task_view: task_view::Panel,
    active_modal: Option<Modal>,
}

enum Panel {
    TaskList,
    TaskView,
}

enum Modal {
    AddTask(add_task_modal::Modal),
    DeleteTask(delete_task_modal::Modal),
    RenameTask(rename_task_modal::Modal),
}

#[derive(Clone)]
pub enum Message {
    TaskList(task_list::Message),
    TaskView(task_view::Message),
    CloseActiveModal,
    AddTaskModal(add_task_modal::Message),
    DeleteTaskModal(delete_task_modal::Message),
    RenameTaskModal(rename_task_modal::Message),
}

impl App {
    pub fn boot() -> Self {
        Self {
            tasks: Vec::new(),
            // cached_tasks: Vec::new(),
            next_task_id: 1,
            active_task_id: None,
            central_panel: Panel::TaskList,
            task_list: task_list::Panel::default(),
            task_view: task_view::Panel::default(),
            active_modal: None,
        }
    }
    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::TaskList(message) => match self.task_list.update(message) {
                task_list::Request::None => iced::Task::none(),
                task_list::Request::AddTask => {
                    let (modal, task) = add_task_modal::Modal::open();
                    self.open_modal(Modal::AddTask(modal));
                    task.map(Message::AddTaskModal)
                }
                task_list::Request::ViewTask(id) => {
                    self.active_task_id = Some(id);
                    self.central_panel = Panel::TaskView;
                    iced::Task::none()
                }
                task_list::Request::DeleteTask(id) => {
                    self.open_modal(Modal::DeleteTask(delete_task_modal::Modal::open(id)));
                    iced::Task::none()
                }
                task_list::Request::ChangeTaskPriority(id, priority) => {
                    let Some(task) = self.get_mut_task_by_id(id) else {
                        return iced::Task::none();
                    };
                    task.priority = priority;
                    iced::Task::none()
                }
                task_list::Request::RenameTask(id, title) => {
                    let (modal, task) = rename_task_modal::Modal::open(id, title);
                    self.open_modal(Modal::RenameTask(modal));
                    task.map(Message::RenameTaskModal)
                }
            },
            Message::TaskView(message) => match self.task_view.update(message) {
                task_view::Request::None => iced::Task::none(),
                task_view::Request::Return => {
                    self.active_task_id = None;
                    self.central_panel = Panel::TaskList;
                    iced::Task::none()
                }
                task_view::Request::DeleteTask(id) => {
                    self.open_modal(Modal::DeleteTask(delete_task_modal::Modal::open(id)));
                    iced::Task::none()
                }
            },
            Message::CloseActiveModal => {
                self.close_modal();
                iced::Task::none()
            }
            Message::AddTaskModal(message) => {
                let Some(Modal::AddTask(modal)) = &mut self.active_modal else {
                    return iced::Task::none();
                };
                match modal.update(message) {
                    add_task_modal::Action::None => iced::Task::none(),
                    add_task_modal::Action::Confirmed(title) => {
                        self.add_task(title);
                        self.close_modal();
                        iced::Task::none()
                    }
                    add_task_modal::Action::Cancelled => {
                        self.close_modal();
                        iced::Task::none()
                    }
                }
            }
            Message::DeleteTaskModal(message) => {
                let Some(Modal::DeleteTask(modal)) = &mut self.active_modal else {
                    return iced::Task::none();
                };
                match modal.update(message) {
                    delete_task_modal::Action::None => iced::Task::none(),
                    delete_task_modal::Action::Confirmed(id) => {
                        let deleting_viewed_task = matches!(self.central_panel, Panel::TaskView)
                            && self.active_task_id == Some(id);
                        self.delete_task(id);
                        self.close_modal();
                        if deleting_viewed_task {
                            self.active_task_id = None;
                            self.central_panel = Panel::TaskList;
                        }
                        iced::Task::none()
                    }
                    delete_task_modal::Action::Cancelled => {
                        self.close_modal();
                        iced::Task::none()
                    }
                }
            }
            Message::RenameTaskModal(message) => {
                let Some(Modal::RenameTask(modal)) = &mut self.active_modal else {
                    return iced::Task::none();
                };
                match modal.update(message) {
                    rename_task_modal::Action::None => iced::Task::none(),
                    rename_task_modal::Action::Confirmed(id, new_title) => {
                        self.rename_task(id, &new_title);
                        self.close_modal();
                        iced::Task::none()
                    }
                    rename_task_modal::Action::Cancelled => {
                        self.close_modal();
                        iced::Task::none()
                    }
                }
            }
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        let panel = match self.central_panel {
            Panel::TaskList => self.task_list.view(&self.tasks).map(Message::TaskList),
            Panel::TaskView => {
                let Some(task) = self
                    .tasks
                    .iter()
                    .find(|task| Some(task.id) == self.active_task_id)
                else {
                    return space().into();
                };
                self.task_view.view(&task).map(Message::TaskView)
            }
        };
        let Some(modal) = &self.active_modal else {
            return panel;
        };
        match modal {
            Modal::AddTask(modal) => show_modal(
                panel,
                modal.view().map(Message::AddTaskModal),
                Message::CloseActiveModal,
            ),
            Modal::DeleteTask(modal) => show_modal(
                panel,
                modal.view().map(Message::DeleteTaskModal),
                Message::CloseActiveModal,
            ),
            Modal::RenameTask(modal) => show_modal(
                panel,
                modal.view().map(Message::RenameTaskModal),
                Message::CloseActiveModal,
            ),
        }
    }
    fn add_task(&mut self, title: impl Into<String>) {
        self.tasks.push(models::Task::new(
            models::Id::new(self.next_task_id),
            title.into(),
        ));
        self.next_task_id += 1;
    }
    fn delete_task(&mut self, id: models::Id) {
        self.tasks.retain(|task| task.id != id);
    }
    fn rename_task<'a>(&mut self, id: models::Id, new_title: &'a str) {
        let task = self.get_mut_task_by_id(id).unwrap();
        task.title = new_title.to_owned();
    }
    #[allow(dead_code)]
    fn get_task_by_id(&self, id: models::Id) -> Option<&models::Task> {
        self.tasks.iter().find(|task| task.id == id)
    }
    fn get_mut_task_by_id(&mut self, id: models::Id) -> Option<&mut models::Task> {
        self.tasks.iter_mut().find(|task| task.id == id)
    }
    fn open_modal(&mut self, modal: Modal) {
        self.active_modal = Some(modal);
    }
    fn close_modal(&mut self) {
        self.active_modal = None;
    }
}

fn show_modal<'a, Message>(
    base: impl Into<Element<'a, Message>>,
    content: impl Into<Element<'a, Message>>,
    on_press_mouse_area: Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let mut stack = Stack::new();
    stack = stack.push(base.into());
    let backdrop = container(opaque(content))
        .center(Length::Fill)
        .style(|_| container::background(Color::from_rgba(0.0, 0.0, 0.0, 0.45)));
    let overlay = opaque(mouse_area(backdrop).on_press(on_press_mouse_area));
    stack = stack.push(overlay);
    stack.into()
}
