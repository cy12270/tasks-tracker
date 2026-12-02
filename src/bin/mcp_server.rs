use std::io::{self, BufRead, Write};

use serde_json::{Value, json};
use team_tasks::datetime;
use team_tasks::model::{
    AppData, Member, TaskItem, TaskTag, export_json, import_json, load_data, save_data,
};

const SERVER_NAME: &str = "team-tasks-mcp";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_PROTOCOL_VERSION: &str = "2024-11-05";
const BOARD_RESOURCE_URI: &str = "team-tasks://board";

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let request: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(err) => {
                let resp = jsonrpc_error(Value::Null, -32700, &format!("Parse error: {err}"));
                let _ = write_response(&mut out, &resp);
                continue;
            }
        };

        if let Some(response) = handle_jsonrpc(&request) {
            if write_response(&mut out, &response).is_err() {
                break;
            }
        }
    }
}

fn write_response(out: &mut impl Write, response: &Value) -> io::Result<()> {
    serde_json::to_writer(&mut *out, response)?;
    out.write_all(b"\n")?;
    out.flush()
}

fn handle_jsonrpc(req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str);

    // JSON-RPC notifications have no "id" and must not receive a response.
    let Some(id) = id else {
        return None;
    };

    let Some(method) = method else {
        return Some(jsonrpc_error(id, -32600, "Invalid Request: missing method"));
    };

    let params = req.get("params").cloned().unwrap_or(Value::Null);

    let result = match method {
        "initialize" => Ok(handle_initialize(&params)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(handle_tools_list()),
        "tools/call" => Ok(handle_tools_call(&params)),
        "resources/list" => Ok(handle_resources_list()),
        "resources/read" => handle_resources_read(&params),
        _ => Err((-32601, format!("Method not found: {method}"))),
    };

    Some(match result {
        Ok(res) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": res
        }),
        Err((code, msg)) => jsonrpc_error(id, code, &msg),
    })
}

fn jsonrpc_error(id: Value, code: i32, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    })
}

fn handle_initialize(params: &Value) -> Value {
    let protocol_version = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_PROTOCOL_VERSION);

    json!({
        "protocolVersion": protocol_version,
        "capabilities": {
            "tools": {},
            "resources": {}
        },
        "serverInfo": {
            "name": SERVER_NAME,
            "version": SERVER_VERSION
        },
        "instructions": "Manage team members and their tasks in the Team Tasks desktop app. Dates/times accept flexible natural inputs (e.g. '11:30 AM', 'Thu 2pm', '2026-04-15') and are stored in ISO 8601 format."
    })
}

fn handle_resources_list() -> Value {
    json!({
        "resources": [
            {
                "uri": BOARD_RESOURCE_URI,
                "name": "Team Tasks Board",
                "description": "Current team members and tasks stored in JSON with ISO 8601 dates",
                "mimeType": "application/json"
            }
        ]
    })
}

fn handle_resources_read(params: &Value) -> Result<Value, (i32, String)> {
    let uri = params
        .get("uri")
        .and_then(Value::as_str)
        .ok_or((-32602, "Missing resource uri".to_string()))?;

    if uri != BOARD_RESOURCE_URI {
        return Err((-32002, format!("Resource not found: {uri}")));
    }

    let data = load_data();
    let json_text = export_json(&data).map_err(|e| (-32603, e))?;

    Ok(json!({
        "contents": [
            {
                "uri": BOARD_RESOURCE_URI,
                "mimeType": "application/json",
                "text": json_text
            }
        ]
    }))
}

fn handle_tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "list_board",
                "description": "List all team members and their tasks. Optionally filter by status ('all', 'open', 'done') or a specific member name/ID.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "status": {
                            "type": "string",
                            "enum": ["all", "open", "done"],
                            "description": "Filter tasks by completion status (default: 'all')"
                        },
                        "member": {
                            "type": "string",
                            "description": "Optional team member name or numeric ID to filter by"
                        }
                    }
                }
            },
            {
                "name": "add_member",
                "description": "Add a new team member to the board.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "name": {
                            "type": "string",
                            "description": "Display name of the team member (e.g. 'Alex')"
                        },
                        "color_index": {
                            "type": "integer",
                            "minimum": 0,
                            "maximum": 5,
                            "description": "Optional pastel avatar color index (0-5). Auto-assigned if omitted."
                        }
                    },
                    "required": ["name"]
                }
            },
            {
                "name": "delete_member",
                "description": "Delete a team member and all of their tasks.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "member": {
                            "type": "string",
                            "description": "Team member name or numeric ID"
                        }
                    },
                    "required": ["member"]
                }
            },
            {
                "name": "add_task",
                "description": "Add a new task to a team member. Dates/times accept flexible formats (e.g. '11:30 AM', '14:30', 'Thu', 'Apr 15', '2026-04-15 14:30') and are normalized to ISO 8601.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "member": {
                            "type": "string",
                            "description": "Team member name or numeric ID"
                        },
                        "title": {
                            "type": "string",
                            "description": "Task title"
                        },
                        "due": {
                            "type": "string",
                            "description": "Optional due date/time in ISO 8601 or natural format (e.g. '11:30 AM', 'Thu 2pm', '2026-04-15')"
                        },
                        "status": {
                            "type": "string",
                            "enum": ["urgent", "in_review"],
                            "description": "Optional status tag ('urgent' or 'in_review'). Takes precedence over 'due' if both are provided."
                        }
                    },
                    "required": ["member", "title"]
                }
            },
            {
                "name": "update_task",
                "description": "Update an existing task's title, completion state, due date/time, or status tag.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "task_id": {
                            "type": "integer",
                            "description": "Numeric ID of the task"
                        },
                        "title": {
                            "type": "string",
                            "description": "New task title"
                        },
                        "done": {
                            "type": "boolean",
                            "description": "Set completion status"
                        },
                        "due": {
                            "type": "string",
                            "description": "Set due date/time (flexible format, stored as ISO 8601)"
                        },
                        "status": {
                            "type": "string",
                            "enum": ["urgent", "in_review"],
                            "description": "Set status tag ('urgent' or 'in_review')"
                        },
                        "clear_tag": {
                            "type": "boolean",
                            "description": "If true, removes any due date or status tag from the task"
                        }
                    },
                    "required": ["task_id"]
                }
            },
            {
                "name": "toggle_task",
                "description": "Toggle or explicitly set a task's completion status.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "task_id": {
                            "type": "integer",
                            "description": "Numeric ID of the task"
                        },
                        "done": {
                            "type": "boolean",
                            "description": "Optional explicit done state; toggles current state if omitted"
                        }
                    },
                    "required": ["task_id"]
                }
            },
            {
                "name": "delete_task",
                "description": "Delete a task by its numeric ID.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "task_id": {
                            "type": "integer",
                            "description": "Numeric ID of the task"
                        }
                    },
                    "required": ["task_id"]
                }
            },
            {
                "name": "export_json",
                "description": "Export all team members and tasks as a portable JSON string with ISO 8601 dates.",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "import_json",
                "description": "Replace the current board by importing a JSON document of members and tasks.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "json": {
                            "type": "string",
                            "description": "JSON string containing 'members' and 'tasks'"
                        }
                    },
                    "required": ["json"]
                }
            }
        ]
    })
}

fn handle_tools_call(params: &Value) -> Value {
    let name = match params.get("name").and_then(Value::as_str) {
        Some(n) => n,
        None => return tool_error("Missing tool name"),
    };
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let mut data = load_data();
    match execute_tool(name, &args, &mut data) {
        Ok((text, mutated)) => {
            if mutated {
                save_data(&data);
            }
            tool_ok(&text)
        }
        Err(err) => tool_error(&err),
    }
}

fn execute_tool(name: &str, args: &Value, data: &mut AppData) -> Result<(String, bool), String> {
    match name {
        "list_board" => {
            let status_filter = args
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("all")
                .to_ascii_lowercase();

            let member_filter_id = match args.get("member").and_then(Value::as_str) {
                Some(m) if !m.trim().is_empty() => Some(
                    data.resolve_member_id(m)
                        .ok_or_else(|| format!("Member not found: \"{m}\""))?,
                ),
                _ => None,
            };

            let board: Vec<Value> = data
                .members
                .iter()
                .filter(|m| member_filter_id.is_none_or(|id| id == m.id))
                .map(|m| {
                    let tasks: Vec<Value> = data
                        .tasks
                        .iter()
                        .filter(|t| t.member_id == m.id)
                        .filter(|t| match status_filter.as_str() {
                            "open" => !t.done,
                            "done" => t.done,
                            _ => true,
                        })
                        .map(task_to_json)
                        .collect();

                    let open_count = data
                        .tasks
                        .iter()
                        .filter(|t| t.member_id == m.id && !t.done)
                        .count();

                    json!({
                        "id": m.id,
                        "name": m.name,
                        "color_index": m.color_index,
                        "open_count": open_count,
                        "tasks": tasks
                    })
                })
                .collect();

            let summary = json!({
                "total_members": data.members.len(),
                "total_open": data.tasks.iter().filter(|t| !t.done).count(),
                "total_done": data.tasks.iter().filter(|t| t.done).count(),
                "members": board
            });

            let text = serde_json::to_string_pretty(&summary)
                .map_err(|e| format!("Failed to format board: {e}"))?;
            Ok((text, false))
        }

        "add_member" => {
            let raw_name = args
                .get("name")
                .and_then(Value::as_str)
                .ok_or("Missing required field 'name'")?;
            let name = raw_name.trim();
            if name.is_empty() {
                return Err("Member name cannot be empty".into());
            }

            let color_index = args
                .get("color_index")
                .and_then(Value::as_u64)
                .map(|c| (c as usize) % 6)
                .unwrap_or(data.members.len() % 6);

            let member = Member {
                id: data.next_member_id(),
                name: name.to_string(),
                color_index,
            };
            let created = json!({
                "id": member.id,
                "name": member.name,
                "color_index": member.color_index
            });
            data.members.push(member);

            Ok((
                serde_json::to_string_pretty(&created).unwrap_or_default(),
                true,
            ))
        }

        "delete_member" => {
            let target = args
                .get("member")
                .and_then(Value::as_str)
                .ok_or("Missing required field 'member'")?;
            let member_id = data
                .resolve_member_id(target)
                .ok_or_else(|| format!("Member not found: \"{target}\""))?;

            let member_name = data
                .members
                .iter()
                .find(|m| m.id == member_id)
                .map(|m| m.name.clone())
                .unwrap_or_default();

            let before_tasks = data.tasks.len();
            data.members.retain(|m| m.id != member_id);
            data.tasks.retain(|t| t.member_id != member_id);
            let removed_tasks = before_tasks - data.tasks.len();

            Ok((
                format!(
                    "Deleted member \"{member_name}\" (id={member_id}) and {removed_tasks} task(s)."
                ),
                true,
            ))
        }

        "add_task" => {
            let member_ref = args
                .get("member")
                .and_then(Value::as_str)
                .ok_or("Missing required field 'member'")?;
            let member_id = data
                .resolve_member_id(member_ref)
                .ok_or_else(|| format!("Member not found: \"{member_ref}\""))?;

            let raw_title = args
                .get("title")
                .and_then(Value::as_str)
                .ok_or("Missing required field 'title'")?;
            let title = raw_title.trim();
            if title.is_empty() {
                return Err("Task title cannot be empty".into());
            }

            let tag = parse_tag_from_args(args)?;

            let task = TaskItem {
                id: data.next_task_id(),
                member_id,
                title: title.to_string(),
                tag,
                done: false,
            };
            let created = task_to_json(&task);
            data.tasks.push(task);

            Ok((
                serde_json::to_string_pretty(&created).unwrap_or_default(),
                true,
            ))
        }

        "update_task" => {
            let task_id = args
                .get("task_id")
                .and_then(Value::as_u64)
                .ok_or("Missing required integer field 'task_id'")?;

            let task = data
                .tasks
                .iter_mut()
                .find(|t| t.id == task_id)
                .ok_or_else(|| format!("Task not found: id={task_id}"))?;

            if let Some(title) = args.get("title").and_then(Value::as_str) {
                let trimmed = title.trim();
                if trimmed.is_empty() {
                    return Err("Task title cannot be empty".into());
                }
                task.title = trimmed.to_string();
            }

            if let Some(done) = args.get("done").and_then(Value::as_bool) {
                task.done = done;
            }

            if args
                .get("clear_tag")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                task.tag = TaskTag::None;
            } else if args.get("status").is_some() || args.get("due").is_some() {
                task.tag = parse_tag_from_args(args)?;
            }

            let updated = task_to_json(task);
            Ok((
                serde_json::to_string_pretty(&updated).unwrap_or_default(),
                true,
            ))
        }

        "toggle_task" => {
            let task_id = args
                .get("task_id")
                .and_then(Value::as_u64)
                .ok_or("Missing required integer field 'task_id'")?;

            let task = data
                .tasks
                .iter_mut()
                .find(|t| t.id == task_id)
                .ok_or_else(|| format!("Task not found: id={task_id}"))?;

            task.done = args
                .get("done")
                .and_then(Value::as_bool)
                .unwrap_or(!task.done);

            let updated = task_to_json(task);
            Ok((
                serde_json::to_string_pretty(&updated).unwrap_or_default(),
                true,
            ))
        }

        "delete_task" => {
            let task_id = args
                .get("task_id")
                .and_then(Value::as_u64)
                .ok_or("Missing required integer field 'task_id'")?;

            let before = data.tasks.len();
            data.tasks.retain(|t| t.id != task_id);
            if data.tasks.len() == before {
                return Err(format!("Task not found: id={task_id}"));
            }

            Ok((format!("Deleted task id={task_id}."), true))
        }

        "export_json" => {
            let exported = export_json(data)?;
            Ok((exported, false))
        }

        "import_json" => {
            let raw = args
                .get("json")
                .and_then(Value::as_str)
                .ok_or("Missing required string field 'json'")?;
            let imported = import_json(raw)?;
            let members_count = imported.members.len();
            let tasks_count = imported.tasks.len();
            *data = imported;
            Ok((
                format!("Imported {members_count} member(s) and {tasks_count} task(s)."),
                true,
            ))
        }

        other => Err(format!("Unknown tool: {other}")),
    }
}

fn parse_tag_from_args(args: &Value) -> Result<TaskTag, String> {
    if let Some(status) = args.get("status").and_then(Value::as_str) {
        return match status.trim().to_ascii_lowercase().as_str() {
            "urgent" => Ok(TaskTag::Urgent),
            "in_review" | "in review" | "review" => Ok(TaskTag::InReview),
            other => Err(format!(
                "Invalid status \"{other}\". Expected 'urgent' or 'in_review'."
            )),
        };
    }

    if let Some(due) = args.get("due").and_then(Value::as_str) {
        let trimmed = due.trim();
        if trimmed.is_empty() {
            return Ok(TaskTag::None);
        }
        let iso = datetime::parse_to_iso(trimmed)?;
        return Ok(TaskTag::DateTime(iso));
    }

    Ok(TaskTag::None)
}

fn task_to_json(task: &TaskItem) -> Value {
    let mut obj = json!({
        "id": task.id,
        "member_id": task.member_id,
        "title": task.title,
        "done": task.done,
    });

    match &task.tag {
        TaskTag::None => {}
        TaskTag::DateTime(iso) => {
            obj["due"] = Value::String(iso.clone());
            obj["due_display"] = Value::String(datetime::format_display(iso));
        }
        TaskTag::Urgent => {
            obj["status"] = Value::String("urgent".into());
        }
        TaskTag::InReview => {
            obj["status"] = Value::String("in_review".into());
        }
    }

    obj
}

fn tool_ok(text: &str) -> Value {
    json!({
        "content": [
            { "type": "text", "text": text }
        ],
        "isError": false
    })
}

fn tool_error(message: &str) -> Value {
    json!({
        "content": [
            { "type": "text", "text": message }
        ],
        "isError": true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_and_tools_list() {
        let init_req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2024-11-05" }
        });
        let init_resp = handle_jsonrpc(&init_req).unwrap();
        assert_eq!(init_resp["result"]["serverInfo"]["name"], SERVER_NAME);

        let list_req = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list"
        });
        let list_resp = handle_jsonrpc(&list_req).unwrap();
        let tools = list_resp["result"]["tools"].as_array().unwrap();
        assert!(tools.iter().any(|t| t["name"] == "add_task"));
        assert!(tools.iter().any(|t| t["name"] == "export_json"));
    }

    #[test]
    fn mcp_tools_add_member_and_task_with_iso_due() {
        let mut data = AppData::default();

        let (_, mutated) = execute_tool("add_member", &json!({ "name": "Alex" }), &mut data)
            .expect("add member");
        assert!(mutated);
        assert_eq!(data.members.len(), 1);

        let (_, mutated) = execute_tool(
            "add_task",
            &json!({
                "member": "Alex",
                "title": "Review onboarding copy",
                "due": "2026-11-30 11:30 AM"
            }),
            &mut data,
        )
        .expect("add task");
        assert!(mutated);
        assert_eq!(data.tasks.len(), 1);
        assert_eq!(
            data.tasks[0].tag,
            TaskTag::DateTime("2026-11-30T11:30:00".into())
        );

        let (exported, mutated) =
            execute_tool("export_json", &json!({}), &mut data).expect("export json");
        assert!(!mutated);
        assert!(exported.contains("\"due\": \"2026-11-30T11:30:00\""));
    }
}
