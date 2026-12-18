//! Generic standalone task log windows for cloud-backed task logs (e.g. compose, future crawl/sync).
//!
//! Security boundary: never accepts arbitrary URLs or filesystem paths from the page —
//! only a validated symbolic `kind` and canonical positive numeric `task_id`.
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const TASK_LOG_WINDOW_PREFIX: &str = "task-log-";
pub const LOG_WINDOW_WIDTH: f64 = 900.0;
pub const LOG_WINDOW_HEIGHT: f64 = 560.0;
pub const LOG_WINDOW_MIN_WIDTH: f64 = 480.0;
pub const LOG_WINDOW_MIN_HEIGHT: f64 = 280.0;

pub fn canonical_kind(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || bytes.len() > 32 {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

pub fn canonical_task_id(value: &str) -> bool {
    value
        .parse::<u64>()
        .is_ok_and(|id| id > 0 && id.to_string() == value)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskLogWindowSpec {
    pub label: String,
    pub entry_url: String,
    pub title: String,
}

pub fn build_task_log_window_spec(
    kind: &str,
    task_id: &str,
    title: Option<&str>,
) -> Result<TaskLogWindowSpec, String> {
    let clean_kind = kind.trim();
    let clean_id = task_id.trim();
    if !canonical_kind(clean_kind) || !canonical_task_id(clean_id) {
        return Err("任务日志标识无效".into());
    }
    let resolved_title = title
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("任务日志 · {clean_id}"));
    Ok(TaskLogWindowSpec {
        label: format!("{TASK_LOG_WINDOW_PREFIX}{clean_kind}-{clean_id}"),
        entry_url: format!("index.desktop.html?task-log={clean_kind}&id={clean_id}"),
        title: resolved_title,
    })
}

pub(crate) fn open_or_focus_log_window(
    app: &AppHandle,
    label: &str,
    url: WebviewUrl,
    title: &str,
) -> Result<(), String> {
    if let Some(viewer) = app.get_webview_window(label) {
        viewer.unminimize().map_err(|error| error.to_string())?;
        return viewer.set_focus().map_err(|error| error.to_string());
    }
    WebviewWindowBuilder::new(app, label, url)
        .title(title)
        .inner_size(LOG_WINDOW_WIDTH, LOG_WINDOW_HEIGHT)
        .min_inner_size(LOG_WINDOW_MIN_WIDTH, LOG_WINDOW_MIN_HEIGHT)
        .build()
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn open_task_log_window(
    window: WebviewWindow,
    kind: String,
    task_id: String,
    title: Option<String>,
) -> Result<(), String> {
    let spec = build_task_log_window_spec(&kind, &task_id, title.as_deref())?;
    open_or_focus_log_window(
        window.app_handle(),
        &spec.label,
        WebviewUrl::App(spec.entry_url.into()),
        &spec.title,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_spec_for_compose_and_future_kinds() {
        let spec = build_task_log_window_spec("compose", "921", Some("合成日志 · 任务 921"))
            .expect("valid spec");
        assert_eq!(spec.label, "task-log-compose-921");
        assert_eq!(spec.entry_url, "index.desktop.html?task-log=compose&id=921");
        assert_eq!(spec.title, "合成日志 · 任务 921");

        let fallback = build_task_log_window_spec("crawl-v2", "42", Some("   "))
            .expect("valid fallback title");
        assert_eq!(fallback.label, "task-log-crawl-v2-42");
        assert_eq!(fallback.title, "任务日志 · 42");
    }

    #[test]
    fn rejects_invalid_kind_or_non_canonical_id() {
        for bad_kind in ["", "../etc", "Compose", "bad/path", "1abc", "a_b"] {
            assert!(
                build_task_log_window_spec(bad_kind, "1", None).is_err(),
                "kind {bad_kind:?} should be rejected"
            );
        }
        for bad_id in ["", "0", "01", "-5", "12abc", "1&evil=1"] {
            assert!(
                build_task_log_window_spec("compose", bad_id, None).is_err(),
                "id {bad_id:?} should be rejected"
            );
        }
    }
}
