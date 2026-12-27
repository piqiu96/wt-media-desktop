use crate::dto::{
    CloudEnvelope, LocalErrorBody, SessionAck, SessionFacts, SessionUser, SyncSessionArgs,
};
use crate::http::{CloudClient, LocalAgentClient};
use crate::state::{DesktopSession, DesktopSessionState};
use tauri::State;

const SESSION_PATH: &str = "/api/v1/desktop-session";

async fn read_facts(response: reqwest::Response) -> Result<SessionFacts, String> {
    let status = response.status();
    let text = response.text().await.map_err(|_| "读取本机会话失败")?;
    if !status.is_success() {
        let code = LocalErrorBody::code_of(&text).unwrap_or_default();
        return Err(format!("同步本机会话失败（{status} {code}）"));
    }
    serde_json::from_str::<SessionAck>(&text)
        .map(|ack| ack.data)
        .map_err(|_| "本机会话响应无效".into())
}

pub(crate) async fn push(
    client: &LocalAgentClient,
    session: &DesktopSession,
) -> Result<(), String> {
    let response = client
        .post(SESSION_PATH)
        .json(&serde_json::json!({
            "session_token":session.token, "user_id":session.user_id,
            "expires_at":session.expires_at, "generation":session.generation,
        }))
        .send()
        .await
        .map_err(|_| "无法连接本机 Agent")?;
    if !read_facts(response).await?.configured {
        return Err("本机 Agent 尚未同步桌面会话".into());
    }
    Ok(())
}

async fn clear(client: &LocalAgentClient) -> Result<(), String> {
    let response = client
        .post(SESSION_PATH)
        .json(&serde_json::json!({"clear":true}))
        .send()
        .await
        .map_err(|_| "本机 Agent 不可用")?;
    read_facts(response).await.map(|_| ())
}

#[tauri::command]
pub async fn local_agent_sync_session(
    client: State<'_, LocalAgentClient>,
    cloud: State<'_, CloudClient>,
    tokens: State<'_, DesktopSessionState>,
    config: State<'_, crate::config::DesktopConfig>,
    args: SyncSessionArgs,
) -> Result<SessionFacts, String> {
    let base = config.cloud.base_url.trim().trim_end_matches('/');
    if base.is_empty()
        || base != args.cloud_base_url.trim().trim_end_matches('/')
        || args.session_token.trim().is_empty()
    {
        return Err("桌面会话或 Cloud 地址无效".into());
    }
    let _guard = tokens.configuration.lock().await;
    let changed = tokens
        .get()
        .is_some_and(|old| old.token != args.session_token);
    if changed {
        tokens.clear_session();
        clear(&client).await?;
    }
    let response = cloud
        .get(&format!("{base}/api/v1/auth/me"))
        .header("X-Session-Token", &args.session_token)
        .send()
        .await
        .map_err(|_| "无法验证桌面会话")?;
    match response.status() {
        reqwest::StatusCode::UNAUTHORIZED => {
            tokens.clear_session();
            clear(&client).await?;
            return Err("桌面登录已失效，请重新登录".into());
        }
        reqwest::StatusCode::FORBIDDEN => {
            tokens.clear_session();
            clear(&client).await?;
            return Err("当前用户没有本机执行权限".into());
        }
        reqwest::StatusCode::OK => {}
        status => return Err(format!("Cloud 暂时无法验证桌面会话（{status}）")),
    }
    let expires_at = response
        .headers()
        .get("X-Session-Expires-At")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<i64>().ok())
        .ok_or("需要桌面端登录")?;
    let text = response.text().await.map_err(|_| "读取桌面身份失败")?;
    let envelope: CloudEnvelope<SessionUser> =
        serde_json::from_str(&text).map_err(|_| "桌面身份响应无效")?;
    let user = envelope
        .data
        .filter(|user| envelope.errcode == 0 && user.id > 0)
        .ok_or("桌面身份响应无效")?;
    if !matches!(user.role.as_str(), "operator" | "senior_operator") {
        tokens.clear_session();
        clear(&client).await?;
        return Err("当前用户没有本机执行权限".into());
    }
    let generation = match tokens.get() {
        Some(current) if current.user_id == user.id.to_string() => current.generation,
        _ => tokens.begin_configuration()?,
    };
    let session = DesktopSession {
        token: args.session_token,
        user_id: user.id.to_string(),
        expires_at: Some(expires_at),
        generation,
    };
    if !tokens.install(session.clone()) {
        return Err("登录身份已发生变化".into());
    }
    push(&client, &session).await?;
    Ok(SessionFacts {
        configured: true,
        expires_at: session.expires_at,
        generation,
        invalidated: false,
    })
}

#[tauri::command]
pub async fn local_agent_clear_session(
    client: State<'_, LocalAgentClient>,
    tokens: State<'_, DesktopSessionState>,
) -> Result<(), String> {
    let _guard = tokens.configuration.lock().await;
    tokens.clear_session();
    clear(&client).await
}

#[tauri::command]
pub async fn local_agent_session_facts(
    client: State<'_, LocalAgentClient>,
    tokens: State<'_, DesktopSessionState>,
) -> Result<SessionFacts, String> {
    let _guard = tokens.configuration.lock().await;
    let Some(session) = tokens.get() else {
        return Ok(SessionFacts::default());
    };
    let response = client
        .get(SESSION_PATH)
        .send()
        .await
        .map_err(|_| "无法读取本机会话")?;
    let facts = read_facts(response).await?;
    if facts.generation != session.generation {
        return Ok(SessionFacts::default());
    }
    if facts.invalidated {
        tokens.clear_session();
    }
    Ok(facts)
}
