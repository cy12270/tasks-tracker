use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub id: u64,
    pub name: String,
    pub color_index: usize,
}

impl Member {
    pub fn initial(&self) -> String {
        self.name
            .trim()
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskTag {
    None,
    Time(String),
    Urgent,
    InReview,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskItem {
    pub id: u64,
    pub member_id: u64,
    pub title: String,
    pub tag: TaskTag,
    pub done: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppData {
    pub members: Vec<Member>,
    pub tasks: Vec<TaskItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Open,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftTagKind {
    None,
    Urgent,
    InReview,
    Time,
}

#[derive(Debug, Clone)]
pub struct NewTaskDraft {
    pub member_id: u64,
    pub title: String,
    pub tag_kind: DraftTagKind,
    pub time_text: String,
}

impl NewTaskDraft {
    pub fn for_member(member_id: u64) -> Self {
        Self {
            member_id,
            title: String::new(),
            tag_kind: DraftTagKind::None,
            time_text: String::new(),
        }
    }

    pub fn into_tag(&self) -> TaskTag {
        match self.tag_kind {
            DraftTagKind::None => TaskTag::None,
            DraftTagKind::Urgent => TaskTag::Urgent,
            DraftTagKind::InReview => TaskTag::InReview,
            DraftTagKind::Time => {
                let trimmed = self.time_text.trim();
                if trimmed.is_empty() {
                    TaskTag::None
                } else {
                    TaskTag::Time(trimmed.to_string())
                }
            }
        }
    }
}

fn storage_path() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|home| PathBuf::from(home).join(".team-tasks.json"))
}

pub fn load_data() -> AppData {
    let Some(path) = storage_path() else {
        return AppData::default();
    };
    match std::fs::read_to_string(&path) {
        Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
        Err(_) => AppData::default(),
    }
}

pub fn save_data(data: &AppData) {
    if let Some(path) = storage_path() {
        if let Ok(json) = serde_json::to_string_pretty(data) {
            let _ = std::fs::write(path, json);
        }
    }
}
