use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MemberId {
    Alex,
    Elena,
    Marcus,
    Sarah,
}

impl MemberId {
    pub const ALL: [MemberId; 4] = [
        MemberId::Alex,
        MemberId::Elena,
        MemberId::Marcus,
        MemberId::Sarah,
    ];

    pub fn name(self) -> &'static str {
        match self {
            MemberId::Alex => "Alex",
            MemberId::Elena => "Elena",
            MemberId::Marcus => "Marcus",
            MemberId::Sarah => "Sarah",
        }
    }

    pub fn initial(self) -> &'static str {
        match self {
            MemberId::Alex => "A",
            MemberId::Elena => "E",
            MemberId::Marcus => "M",
            MemberId::Sarah => "S",
        }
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
    pub member: MemberId,
    pub title: String,
    pub tag: TaskTag,
    pub done: bool,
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
    pub member: MemberId,
    pub title: String,
    pub tag_kind: DraftTagKind,
    pub time_text: String,
}

impl NewTaskDraft {
    pub fn for_member(member: MemberId) -> Self {
        Self {
            member,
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

pub fn default_tasks() -> Vec<TaskItem> {
    vec![
        // Alex
        TaskItem {
            id: 1,
            member: MemberId::Alex,
            title: "Review onboarding copy".into(),
            tag: TaskTag::Time("11:30 AM".into()),
            done: false,
        },
        TaskItem {
            id: 2,
            member: MemberId::Alex,
            title: "Fix login redirect bug".into(),
            tag: TaskTag::Urgent,
            done: false,
        },
        TaskItem {
            id: 3,
            member: MemberId::Alex,
            title: "Update release notes".into(),
            tag: TaskTag::None,
            done: true,
        },
        // Elena
        TaskItem {
            id: 4,
            member: MemberId::Elena,
            title: "Finalize pricing page".into(),
            tag: TaskTag::InReview,
            done: false,
        },
        TaskItem {
            id: 5,
            member: MemberId::Elena,
            title: "Send brief to agency".into(),
            tag: TaskTag::Time("2:00 PM".into()),
            done: false,
        },
        TaskItem {
            id: 6,
            member: MemberId::Elena,
            title: "Archive Q3 assets".into(),
            tag: TaskTag::None,
            done: true,
        },
        // Marcus
        TaskItem {
            id: 7,
            member: MemberId::Marcus,
            title: "Prepare investor update".into(),
            tag: TaskTag::Urgent,
            done: false,
        },
        TaskItem {
            id: 8,
            member: MemberId::Marcus,
            title: "Sync with finance".into(),
            tag: TaskTag::Time("4:15 PM".into()),
            done: false,
        },
        TaskItem {
            id: 9,
            member: MemberId::Marcus,
            title: "Book offsite venue".into(),
            tag: TaskTag::None,
            done: false,
        },
        // Sarah
        TaskItem {
            id: 10,
            member: MemberId::Sarah,
            title: "Candidate interview notes".into(),
            tag: TaskTag::InReview,
            done: false,
        },
        TaskItem {
            id: 11,
            member: MemberId::Sarah,
            title: "Draft Q1 roadmap".into(),
            tag: TaskTag::Time("Thu".into()),
            done: false,
        },
        TaskItem {
            id: 12,
            member: MemberId::Sarah,
            title: "Plan sprint retro".into(),
            tag: TaskTag::Time("9:30 AM".into()),
            done: true,
        },
    ]
}

fn storage_path() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|home| PathBuf::from(home).join(".team-tasks.json"))
}

pub fn load_tasks() -> Vec<TaskItem> {
    let Some(path) = storage_path() else {
        return default_tasks();
    };
    match std::fs::read_to_string(&path) {
        Ok(contents) => serde_json::from_str(&contents).unwrap_or_else(|_| default_tasks()),
        Err(_) => default_tasks(),
    }
}

pub fn save_tasks(tasks: &[TaskItem]) {
    if let Some(path) = storage_path() {
        if let Ok(json) = serde_json::to_string_pretty(tasks) {
            let _ = std::fs::write(path, json);
        }
    }
}
