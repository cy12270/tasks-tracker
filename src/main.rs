#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod datetime;
mod model;
mod theme;
mod view;

use iced::{Element, Size, Theme, window};

use model::{
    AppData, Filter, Member, NewTaskDraft, TaskItem, export_toml, import_toml, load_data, save_data,
};
use view::{Message, StatusNotice};

const APP_ICON: &[u8] = include_bytes!("../assets/icon.png");

pub fn main() -> iced::Result {
    let icon = window::icon::from_file_data(APP_ICON, None).ok();

    iced::application(TeamTasksApp::new, TeamTasksApp::update, TeamTasksApp::view)
        .title("Team tasks")
        .theme(TeamTasksApp::theme)
        .window(window::Settings {
            size: Size::new(980.0, 720.0),
            min_size: Some(Size::new(500.0, 440.0)),
            icon,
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
    notice: Option<StatusNotice>,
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
            notice: None,
        }
    }

    fn theme(&self) -> Theme {
        Theme::Light
    }

    fn sync_next_ids(&mut self) {
        self.next_member_id = self.data.members.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        self.next_task_id = self.data.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.member_color_index = self.data.members.len() % theme::AVATAR_PALETTES.len();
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
                    self.notice = None;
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
                    draft.error = None;
                }
            }
            Message::DraftTagSelected(kind) => {
                if let Some(draft) = &mut self.task_draft {
                    draft.tag_kind = kind;
                    draft.error = None;
                }
            }
            Message::DraftDateTimeChanged(dt) => {
                if let Some(draft) = &mut self.task_draft {
                    draft.datetime_input = dt;
                    draft.error = None;
                }
            }
            Message::SubmitAddTask => {
                if let Some(draft) = &mut self.task_draft {
                    let title = draft.title.trim().to_string();
                    if title.is_empty() {
                        draft.error = Some("Please enter a task title.".into());
                        return;
                    }
                    match draft.try_into_tag() {
                        Ok(tag) => {
                            let member_id = draft.member_id;
                            let task = TaskItem {
                                id: self.next_task_id,
                                member_id,
                                title,
                                tag,
                                done: false,
                            };
                            self.next_task_id += 1;
                            self.data.tasks.push(task);
                            self.task_draft = None;
                            save_data(&self.data);
                        }
                        Err(err) => {
                            draft.error = Some(err);
                        }
                    }
                }
            }
            Message::ExportToml => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("team-tasks.toml")
                    .add_filter("TOML files", &["toml"])
                    .save_file()
                {
                    match export_toml(&self.data)
                        .and_then(|content| std::fs::write(&path, content).map_err(|e| e.to_string()))
                    {
                        Ok(()) => {
                            let display_name = path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("team-tasks.toml");
                            self.notice = Some(StatusNotice {
                                message: format!("Exported to {display_name}"),
                                is_error: false,
                            });
                        }
                        Err(err) => {
                            self.notice = Some(StatusNotice {
                                message: format!("Export failed: {err}"),
                                is_error: true,
                            });
                        }
                    }
                }
            }
            Message::ImportToml => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("TOML files", &["toml"])
                    .pick_file()
                {
                    match std::fs::read_to_string(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|content| import_toml(&content))
                    {
                        Ok(imported) => {
                            let member_count = imported.members.len();
                            let task_count = imported.tasks.len();
                            self.data = imported;
                            self.sync_next_ids();
                            self.task_draft = None;
                            self.adding_member = false;
                            save_data(&self.data);
                            self.notice = Some(StatusNotice {
                                message: format!(
                                    "Imported {member_count} members and {task_count} tasks"
                                ),
                                is_error: false,
                            });
                        }
                        Err(err) => {
                            self.notice = Some(StatusNotice {
                                message: format!("Import failed: {err}"),
                                is_error: true,
                            });
                        }
                    }
                }
            }
            Message::DismissNotice => {
                self.notice = None;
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
            self.notice.as_ref(),
        )
    }
}
