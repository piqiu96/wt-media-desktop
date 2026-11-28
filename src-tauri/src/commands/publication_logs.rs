//! Task log windows only read the owner and task encoded by the native opener.
use crate::http::LocalAgentClient;
use serde_json::{json, Value};
use tauri::{Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const WINDOW_PREFIX: &str = "publication-log-";

fn canonical_id(value: &str) -> bool {
    value
        .parse::<u64>()
        .is_ok_and(|id| id > 0 && id.to_string() == value)
}

pub async fn request(client: &LocalAgentClient, body: Value) -> Result<Value, String> {
    let response = client
        .post("/api/v1/publication-logs")
        .json(&body)
        .send()
        .await
        .map_err(|_| "本机执行服务不可用".to_owned())?;
    if !response.status().is_success() {
        return Err(if response.status().as_u16() == 401 {
            "本机会话已失效"
        } else {
            "本机日志暂不可用"
        }
        .into());
    }
    let value: Value = response
        .json()
        .await
        .map_err(|_| "本机日志响应无效".to_owned())?;
    value
        .get("data")
        .cloned()
        .ok_or_else(|| "本机日志响应无效".into())
}

#[tauri::command]
pub async fn local_task_log_metadata(
    client: State<'_, LocalAgentClient>,
    user_id: String,
    task_id: String,
) -> Result<Value, String> {
    request(
        &client,
        json!({"action":"metadata", "user_id":user_id, "task_id":task_id}),
    )
    .await
}

#[tauri::command]
pub async fn local_task_log_open(
    window: WebviewWindow,
    client: State<'_, LocalAgentClient>,
    user_id: String,
    task_id: String,
) -> Result<(), String> {
    if !canonical_id(&user_id) || !canonical_id(&task_id) {
        return Err("任务日志标识无效".into());
    }
    let metadata = local_task_log_metadata(client, user_id.clone(), task_id.clone()).await?;
    if metadata.get("exists").and_then(Value::as_bool) != Some(true) {
        return Err("本机暂无该任务的发布日志".into());
    }
    let label = format!("{WINDOW_PREFIX}{user_id}-{task_id}");
    let app = window.app_handle();
    if let Some(viewer) = app.get_webview_window(&label) {
        viewer.unminimize().map_err(|error| error.to_string())?;
        return viewer.set_focus().map_err(|error| error.to_string());
    }
    WebviewWindowBuilder::new(
        app,
        label,
        WebviewUrl::App("index.desktop.html?publication-log=1".into()),
    )
    .title(format!("发布日志 · {task_id}.log"))
    .inner_size(900.0, 560.0)
    .min_inner_size(480.0, 280.0)
    .build()
    .map_err(|error| error.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn local_task_log_read(
    window: WebviewWindow,
    client: State<'_, LocalAgentClient>,
    offset: u64,
    file_key: String,
) -> Result<Value, String> {
    let (user_id, task_id) = window
        .label()
        .strip_prefix(WINDOW_PREFIX)
        .and_then(|label| label.split_once('-'))
        .ok_or("无效的日志窗口")?;
    request(&client, json!({"action":"read", "user_id":user_id, "task_id":task_id, "offset":offset, "file_key":file_key})).await
}

#[tauri::command]
pub async fn local_task_log_files(client: State<'_, LocalAgentClient>) -> Result<Value, String> {
    request(&client, json!({"action":"list"})).await
}

#[tauri::command]
pub async fn local_task_log_cleanup(client: State<'_, LocalAgentClient>) -> Result<Value, String> {
    request(&client, json!({"action":"cleanup"})).await
}
