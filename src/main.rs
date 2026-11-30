mod model;
mod theme;
mod view;

use iced::{Element, Size, Theme, window};

use model::{Filter, NewTaskDraft, TaskItem, load_tasks, save_tasks};
use view::Message;

pub fn main() -> iced::Result {
    iced::application(TeamTasksApp::new, TeamTasksApp::update, TeamTasksApp::view)
        .title("Team tasks")
        .theme(TeamTasksApp::theme)
        .window(window::Settings {
            size: Size::new(980.0, 720.0),
            min_size: Some(Size::new(500.0, 440.0)),
            ..Default::default()
        })
        .run()
}

struct TeamTasksApp {
    tasks: Vec<TaskItem>,
    next_id: u64,
    filter: Filter,
    draft: Option<NewTaskDraft>,
}

impl TeamTasksApp {
    fn new() -> Self {
        let tasks = load_tasks();
        let next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        Self {
            tasks,
            next_id,
            filter: Filter::All,
            draft: None,
        }
    }

    fn theme(&self) -> Theme {
        Theme::Light
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::ToggleTask(id) => {
                if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
                    task.done = !task.done;
                    save_tasks(&self.tasks);
                }
            }
            Message::DeleteTask(id) => {
                self.tasks.retain(|t| t.id != id);
                save_tasks(&self.tasks);
            }
            Message::SetFilter(filter) => {
                self.filter = filter;
            }
            Message::OpenAddTask(member) => {
                self.draft = Some(NewTaskDraft::for_member(member));
            }
            Message::CancelAddTask => {
                self.draft = None;
            }
            Message::DraftTitleChanged(title) => {
                if let Some(draft) = &mut self.draft {
                    draft.title = title;
                }
            }
            Message::DraftTagSelected(kind) => {
                if let Some(draft) = &mut self.draft {
                    draft.tag_kind = kind;
                }
            }
            Message::DraftTimeChanged(time_text) => {
                if let Some(draft) = &mut self.draft {
                    draft.time_text = time_text;
                }
            }
            Message::SubmitAddTask => {
                if let Some(draft) = self.draft.take() {
                    let title = draft.title.trim();
                    if !title.is_empty() {
                        let task = TaskItem {
                            id: self.next_id,
                            member: draft.member,
                            title: title.to_string(),
                            tag: draft.into_tag(),
                            done: false,
                        };
                        self.next_id += 1;
                        self.tasks.push(task);
                        save_tasks(&self.tasks);
                    }
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        view::view(&self.tasks, self.filter, self.draft.as_ref())
    }
}
