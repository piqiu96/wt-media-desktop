use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct SyncSessionArgs {
    pub cloud_base_url: String,
    pub session_token: String,
}

#[derive(Deserialize)]
pub struct SessionUser {
    pub id: u64,
    pub role: String,
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct SessionFacts {
    pub configured: bool,
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub invalidated: bool,
    #[serde(default, skip_serializing)]
    pub generation: u64,
}

#[derive(Deserialize)]
pub struct SessionAck {
    pub data: SessionFacts,
}
