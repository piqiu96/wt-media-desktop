//! Tauri command modules, grouped by the surface they drive.
//!
//! `register_commands` was a placeholder with no caller; the real registration
//! is `invoke_handler!` in `main.rs`, which still owns the command order.

pub mod account;
pub mod agent;
pub mod agent_token;
pub mod bit_account;
pub mod cleanup;
pub mod device;
pub mod diagnostic;
pub mod downloads;
pub mod interaction_run;
pub mod profile;
pub mod public_config;
pub mod publication_draft;
pub mod publication_logs;
pub mod publication_run;
pub mod reveal;
pub mod saved_files;
pub mod settings;
pub mod storage;
pub mod task_logs;
pub mod webview;

#[cfg(test)]
pub(crate) mod testing;
