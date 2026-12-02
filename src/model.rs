use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::datetime;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub id: u64,
    pub name: String,
    #[serde(default)]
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
    /// Stored strictly in ISO 8601 format (`YYYY-MM-DDTHH:MM:SS` or `YYYY-MM-DD`).
    #[serde(alias = "Time")]
    DateTime(String),
    Urgent,
    InReview,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskItem {
    pub id: u64,
    pub member_id: u64,
    pub title: String,
    pub tag: TaskTag,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppData {
    #[serde(default)]
    pub members: Vec<Member>,
    #[serde(default)]
    pub tasks: Vec<TaskItem>,
}

impl AppData {
    pub fn next_member_id(&self) -> u64 {
        self.members.iter().map(|m| m.id).max().unwrap_or(0) + 1
    }

    pub fn next_task_id(&self) -> u64 {
        self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1
    }

    pub fn resolve_member_id(&self, name_or_id: &str) -> Option<u64> {
        let trimmed = name_or_id.trim();
        if let Ok(id) = trimmed.parse::<u64>() {
            if self.members.iter().any(|m| m.id == id) {
                return Some(id);
            }
        }
        let lower = trimmed.to_ascii_lowercase();
        self.members
            .iter()
            .find(|m| m.name.trim().to_ascii_lowercase() == lower)
            .map(|m| m.id)
    }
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
    DateTime,
}

#[derive(Debug, Clone)]
pub struct NewTaskDraft {
    pub member_id: u64,
    pub title: String,
    pub tag_kind: DraftTagKind,
    pub datetime_input: String,
    pub error: Option<String>,
}

impl NewTaskDraft {
    pub fn for_member(member_id: u64) -> Self {
        Self {
            member_id,
            title: String::new(),
            tag_kind: DraftTagKind::None,
            datetime_input: String::new(),
            error: None,
        }
    }

    pub fn try_into_tag(&self) -> Result<TaskTag, String> {
        match self.tag_kind {
            DraftTagKind::None => Ok(TaskTag::None),
            DraftTagKind::Urgent => Ok(TaskTag::Urgent),
            DraftTagKind::InReview => Ok(TaskTag::InReview),
            DraftTagKind::DateTime => {
                let trimmed = self.datetime_input.trim();
                if trimmed.is_empty() {
                    Ok(TaskTag::None)
                } else {
                    datetime::parse_to_iso(trimmed).map(TaskTag::DateTime)
                }
            }
        }
    }
}

// --- Clean portable JSON import/export schema ---

#[derive(Debug, Serialize, Deserialize)]
struct JsonDocument {
    #[serde(default)]
    members: Vec<Member>,
    #[serde(default)]
    tasks: Vec<JsonTask>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonTask {
    id: u64,
    member_id: u64,
    title: String,
    #[serde(default)]
    done: bool,
    /// ISO 8601 date or datetime (`YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SS`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    due: Option<String>,
    /// Optional status tag: `"urgent"` or `"in_review"`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    status: Option<String>,
    /// Optional raw internal tag (allows importing ~/.team-tasks.json directly)
    #[serde(default, skip_serializing)]
    tag: Option<TaskTag>,
}

pub fn export_json(data: &AppData) -> Result<String, String> {
    let tasks = data
        .tasks
        .iter()
        .map(|t| {
            let (due, status) = match &t.tag {
                TaskTag::None => (None, None),
                TaskTag::DateTime(iso) => (Some(iso.clone()), None),
                TaskTag::Urgent => (None, Some("urgent".to_string())),
                TaskTag::InReview => (None, Some("in_review".to_string())),
            };
            JsonTask {
                id: t.id,
                member_id: t.member_id,
                title: t.title.clone(),
                done: t.done,
                due,
                status,
                tag: None,
            }
        })
        .collect();

    let doc = JsonDocument {
        members: data.members.clone(),
        tasks,
    };

    serde_json::to_string_pretty(&doc).map_err(|e| format!("Failed to serialize JSON: {e}"))
}

pub fn import_json(content: &str) -> Result<AppData, String> {
    let doc: JsonDocument =
        serde_json::from_str(content).map_err(|e| format!("Invalid JSON format: {e}"))?;

    let member_ids: HashSet<u64> = doc.members.iter().map(|m| m.id).collect();
    let mut tasks = Vec::with_capacity(doc.tasks.len());

    for t in doc.tasks {
        if !member_ids.contains(&t.member_id) {
            return Err(format!(
                "Task \"{}\" references unknown member_id {}",
                t.title, t.member_id
            ));
        }

        let tag = if let Some(status) = t.status.as_deref() {
            match status.trim().to_ascii_lowercase().as_str() {
                "urgent" => TaskTag::Urgent,
                "in_review" | "in review" | "review" => TaskTag::InReview,
                other => {
                    return Err(format!(
                        "Unknown status \"{other}\" on task \"{}\"",
                        t.title
                    ));
                }
            }
        } else if let Some(due_raw) = t.due.as_deref() {
            let iso = datetime::parse_to_iso(due_raw).map_err(|e| {
                format!(
                    "Invalid due date/time \"{due_raw}\" on task \"{}\": {e}",
                    t.title
                )
            })?;
            TaskTag::DateTime(iso)
        } else if let Some(raw_tag) = t.tag {
            match raw_tag {
                TaskTag::DateTime(due_raw) => {
                    let iso = datetime::parse_to_iso(&due_raw).map_err(|e| {
                        format!(
                            "Invalid due date/time \"{due_raw}\" on task \"{}\": {e}",
                            t.title
                        )
                    })?;
                    TaskTag::DateTime(iso)
                }
                other => other,
            }
        } else {
            TaskTag::None
        };

        tasks.push(TaskItem {
            id: t.id,
            member_id: t.member_id,
            title: t.title,
            tag,
            done: t.done,
        });
    }

    Ok(AppData {
        members: doc.members,
        tasks,
    })
}

// --- Local JSON persistence ---

pub fn storage_path() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|home| PathBuf::from(home).join(".team-tasks.json"))
}

pub fn storage_modified() -> Option<SystemTime> {
    storage_path()
        .and_then(|p| std::fs::metadata(p).ok())
        .and_then(|m| m.modified().ok())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip_preserves_members_tasks_and_iso_dates() {
        let data = AppData {
            members: vec![
                Member {
                    id: 1,
                    name: "Alex".into(),
                    color_index: 0,
                },
                Member {
                    id: 2,
                    name: "Elena".into(),
                    color_index: 1,
                },
            ],
            tasks: vec![
                TaskItem {
                    id: 1,
                    member_id: 1,
                    title: "Review onboarding copy".into(),
                    tag: TaskTag::DateTime("2026-11-30T11:30:00".into()),
                    done: false,
                },
                TaskItem {
                    id: 2,
                    member_id: 1,
                    title: "Fix login redirect bug".into(),
                    tag: TaskTag::Urgent,
                    done: false,
                },
                TaskItem {
                    id: 3,
                    member_id: 2,
                    title: "Finalize pricing page".into(),
                    tag: TaskTag::InReview,
                    done: true,
                },
            ],
        };

        let serialized = export_json(&data).expect("export json");
        assert!(serialized.contains("\"due\": \"2026-11-30T11:30:00\""));
        assert!(serialized.contains("\"status\": \"urgent\""));
        assert!(serialized.contains("\"status\": \"in_review\""));

        let imported = import_json(&serialized).expect("import json");
        assert_eq!(imported, data);
    }

    #[test]
    fn json_import_normalizes_flexible_due_formats_to_iso() {
        let raw = r#"{
  "members": [
    { "id": 1, "name": "Marcus", "color_index": 2 }
  ],
  "tasks": [
    {
      "id": 10,
      "member_id": 1,
      "title": "Sync with finance",
      "done": false,
      "due": "2026-12-03 2:15 PM"
    }
  ]
}"#;
        let imported = import_json(raw).expect("import flexible json");
        assert_eq!(imported.tasks.len(), 1);
        assert_eq!(
            imported.tasks[0].tag,
            TaskTag::DateTime("2026-12-03T14:15:00".into())
        );
    }
}
