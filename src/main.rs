mod model;
mod theme;
mod view;

use iced::{Element, Size, Theme, window};

use model::{AppData, Filter, Member, NewTaskDraft, TaskItem, load_data, save_data};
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
    data: AppData,
    next_member_id: u64,
    next_task_id: u64,
    filter: Filter,
    task_draft: Option<NewTaskDraft>,
    adding_member: bool,
    member_name_input: String,
    member_color_index: usize,
}

impl TeamTasksApp {
    fn new() -> Self {
        let data = load_data();
        let next_member_id = data.members.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        let next_task_id = data.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let member_color_index = data.members.len() % theme::AVATAR_PALETTES.len();
        Self {
            data,
            next_member_id,
            next_task_id,
            filter: Filter::All,
            task_draft: None,
            adding_member: false,
            member_name_input: String::new(),
            member_color_index,
        }
    }

    fn theme(&self) -> Theme {
        Theme::Light
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::ToggleAddMember => {
                self.adding_member = !self.adding_member;
                if self.adding_member {
                    self.member_name_input.clear();
                    self.member_color_index =
                        self.data.members.len() % theme::AVATAR_PALETTES.len();
                }
            }
            Message::MemberNameChanged(name) => {
                self.member_name_input = name;
            }
            Message::MemberColorSelected(idx) => {
                self.member_color_index = idx % theme::AVATAR_PALETTES.len();
            }
            Message::SubmitAddMember => {
                let name = self.member_name_input.trim();
                if !name.is_empty() {
                    let member = Member {
                        id: self.next_member_id,
                        name: name.to_string(),
                        color_index: self.member_color_index,
                    };
                    self.next_member_id += 1;
                    self.data.members.push(member);
                    self.member_name_input.clear();
                    self.member_color_index =
                        self.data.members.len() % theme::AVATAR_PALETTES.len();
                    self.adding_member = false;
                    save_data(&self.data);
                }
            }
            Message::DeleteMember(member_id) => {
                self.data.members.retain(|m| m.id != member_id);
                self.data.tasks.retain(|t| t.member_id != member_id);
                if self
                    .task_draft
                    .as_ref()
                    .is_some_and(|d| d.member_id == member_id)
                {
                    self.task_draft = None;
                }
                save_data(&self.data);
            }
            Message::ToggleTask(id) => {
                if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) {
                    task.done = !task.done;
                    save_data(&self.data);
                }
            }
            Message::DeleteTask(id) => {
                self.data.tasks.retain(|t| t.id != id);
                save_data(&self.data);
            }
            Message::SetFilter(filter) => {
                self.filter = filter;
            }
            Message::OpenAddTask(member_id) => {
                self.task_draft = Some(NewTaskDraft::for_member(member_id));
            }
            Message::CancelAddTask => {
                self.task_draft = None;
            }
            Message::DraftTitleChanged(title) => {
                if let Some(draft) = &mut self.task_draft {
                    draft.title = title;
                }
            }
            Message::DraftTagSelected(kind) => {
                if let Some(draft) = &mut self.task_draft {
                    draft.tag_kind = kind;
                }
            }
            Message::DraftTimeChanged(time_text) => {
                if let Some(draft) = &mut self.task_draft {
                    draft.time_text = time_text;
                }
            }
            Message::SubmitAddTask => {
                if let Some(draft) = self.task_draft.take() {
                    let title = draft.title.trim();
                    if !title.is_empty() {
                        let task = TaskItem {
                            id: self.next_task_id,
                            member_id: draft.member_id,
                            title: title.to_string(),
                            tag: draft.into_tag(),
                            done: false,
                        };
                        self.next_task_id += 1;
                        self.data.tasks.push(task);
                        save_data(&self.data);
                    }
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        view::view(
            &self.data.members,
            &self.data.tasks,
            self.filter,
            self.task_draft.as_ref(),
            self.adding_member,
            &self.member_name_input,
            self.member_color_index,
        )
    }
}
