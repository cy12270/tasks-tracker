#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod theme;
mod view;

use std::time::SystemTime;

use iced::{Element, Event, Size, Subscription, Theme, event, window};

use team_tasks::model::{
    AppData, Filter, Member, NewTaskDraft, TaskItem, export_json, import_json, load_data,
    save_data, storage_modified,
};
use view::{Message, StatusNotice};

const APP_ICON: &[u8] = include_bytes!("../assets/icon.png");

pub fn main() -> iced::Result {
    let icon = window::icon::from_file_data(APP_ICON, None).ok();

    iced::application(TeamTasksApp::new, TeamTasksApp::update, TeamTasksApp::view)
        .title("Team tasks")
        .theme(TeamTasksApp::theme)
        .subscription(TeamTasksApp::subscription)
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
    last_disk_mtime: Option<SystemTime>,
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
        let last_disk_mtime = storage_modified();
        let next_member_id = data.next_member_id();
        let next_task_id = data.next_task_id();
        let member_color_index = data.members.len() % theme::AVATAR_PALETTES.len();
        Self {
            data,
            last_disk_mtime,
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

    fn subscription(&self) -> Subscription<Message> {
        event::listen_with(|ev, _status, _id| match ev {
            Event::Window(window::Event::Focused) => Some(Message::ReloadFromDisk),
            _ => None,
        })
    }

    fn sync_next_ids(&mut self) {
        self.next_member_id = self.data.next_member_id();
        self.next_task_id = self.data.next_task_id();
        self.member_color_index = self.data.members.len() % theme::AVATAR_PALETTES.len();
    }

    fn persist(&mut self) {
        save_data(&self.data);
        self.last_disk_mtime = storage_modified();
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::ReloadFromDisk => {
                let current_mtime = storage_modified();
                if current_mtime.is_some() && current_mtime != self.last_disk_mtime {
                    self.data = load_data();
                    self.last_disk_mtime = current_mtime;
                    self.sync_next_ids();
                }
            }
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
                    self.persist();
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
                self.persist();
            }
            Message::ToggleTask(id) => {
                if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) {
                    task.done = !task.done;
                    self.persist();
                }
            }
            Message::DeleteTask(id) => {
                self.data.tasks.retain(|t| t.id != id);
                self.persist();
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
                            self.persist();
                        }
                        Err(err) => {
                            draft.error = Some(err);
                        }
                    }
                }
            }
            Message::ExportJson => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("team-tasks.json")
                    .add_filter("JSON files", &["json"])
                    .save_file()
                {
                    match export_json(&self.data).and_then(|content| {
                        std::fs::write(&path, content).map_err(|e| e.to_string())
                    }) {
                        Ok(()) => {
                            let display_name = path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("team-tasks.json");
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
            Message::ImportJson => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON files", &["json"])
                    .pick_file()
                {
                    match std::fs::read_to_string(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|content| import_json(&content))
                    {
                        Ok(imported) => {
                            let member_count = imported.members.len();
                            let task_count = imported.tasks.len();
                            self.data = imported;
                            self.sync_next_ids();
                            self.task_draft = None;
                            self.adding_member = false;
                            self.persist();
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
