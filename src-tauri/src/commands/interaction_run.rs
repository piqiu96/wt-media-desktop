#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testing::{requests, serving};
    use crate::config::{load_with, Environment, PRODUCTION_TOML};
    use crate::state::AgentToken;
    use crate::token::RuntimeToken;
    use std::collections::BTreeMap;

    const TASK_ID: &str = "9007199254740993";
    const ITEM_ID: &str = "9007199254740995";
    const SCENE_ID: &str = "0123456789abcdef0123456789abcdef";

    fn args(user: &str) -> InteractionRunArgs {
        InteractionRunArgs {
            user_id: user.into(),
            task_id: TASK_ID.into(),
            item_id: ITEM_ID.into(),
        }
    }

    fn context(port: u16) -> (LocalAgentClient, AgentTokenState) {
        let config = load_with(
            &BTreeMap::new(),
            &PRODUCTION_TOML.replace("port = 8765", &format!("port = {port}")),
            Environment::Production,
        )
        .unwrap();
        let client = LocalAgentClient::new(&config, RuntimeToken::generate());
        let tokens = AgentTokenState::default();
        let generation = tokens.begin_configuration().unwrap();
        assert!(tokens.set_for_user(
            AgentToken {
                token: "cloud-secret".into(),
                expires_at: Some(4_000_000_000),
            },
            "9".into(),
            generation,
        ));
        (client, tokens)
    }

    #[test]
    fn scene_and_resume_send_the_exact_local_contract() {
        let (port, seen) = serving(|path| {
            let status = if path.ends_with("/resume") {
                "resume_requested"
            } else {
                "awaiting_human"
            };
            (
                "200 OK".into(),
                json!({"data": {"task_id": TASK_ID, "item_id": ITEM_ID, "scene_id": SCENE_ID, "status": status}}).to_string(),
            )
        });
        let (client, tokens) = context(port);
        let open =
            tauri::async_runtime::block_on(request(&client, &tokens, args("9"), None)).unwrap();
        assert_eq!(open.scene_id, SCENE_ID);
        assert_eq!(open.status, "awaiting_human");
        let resume = tauri::async_runtime::block_on(request(
            &client,
            &tokens,
            args("9"),
            Some(open.scene_id),
        ))
        .unwrap();
        assert_eq!(resume.status, "resume_requested");
        let wires = requests(&seen);
        assert_eq!(wires.len(), 2);
        for (wire, operation, body) in [
            (&wires[0], "scene", json!({})),
            (&wires[1], "resume", json!({"scene_id": SCENE_ID})),
        ] {
            assert!(wire.starts_with(&format!(
                "POST /api/v1/interaction-run/{TASK_ID}/items/{ITEM_ID}/{operation} "
            )));
            assert!(wire
                .to_ascii_lowercase()
                .contains("x-interaction-user-id: 9\r\n"));
            assert!(wire.lines().any(|line| line.eq_ignore_ascii_case(&format!(
                "authorization: Bearer {}",
                client.token().expose()
            ))));
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(wire.split_once("\r\n\r\n").unwrap().1)
                    .unwrap(),
                body
            );
            assert!(!wire.contains("cloud-secret"));
        }
    }

    #[test]
    fn refuses_wrong_identity_and_malformed_ids_before_network_io() {
        let (port, seen) = serving(|_| ("500 Internal Server Error".into(), String::new()));
        let (client, tokens) = context(port);
        let run =
            |args, scene| tauri::async_runtime::block_on(request(&client, &tokens, args, scene));
        assert_eq!(
            run(args("10"), None).unwrap_err().code,
            "interaction_identity_required"
        );
        let mut invalid = args("9");
        invalid.item_id = "../2".into();
        assert_eq!(
            run(invalid, None).unwrap_err().code,
            "interaction_input_invalid"
        );
        assert_eq!(
            run(args("9"), Some(SCENE_ID.to_ascii_uppercase()))
                .unwrap_err()
                .code,
            "interaction_input_invalid"
        );
        assert!(requests(&seen).is_empty());
    }

    #[test]
    fn preserves_agent_conflicts_and_rejects_a_mismatched_receipt() {
        let (port, _) = serving(|path| {
            if path.ends_with("/resume") {
                (
                    "409 Conflict".into(),
                    json!({"error": {"code": "interaction_scene_unavailable", "message": "原互动现场已变化"}})
                        .to_string(),
                )
            } else {
                (
                    "200 OK".into(),
                    json!({"data": {"task_id": TASK_ID, "item_id": "2", "scene_id": SCENE_ID, "status": "awaiting_human"}})
                        .to_string(),
                )
            }
        });
        let (client, tokens) = context(port);
        assert!(
            tauri::async_runtime::block_on(request(&client, &tokens, args("9"), None)).is_err()
        );
        let error = tauri::async_runtime::block_on(request(
            &client,
            &tokens,
            args("9"),
            Some(SCENE_ID.into()),
        ))
        .unwrap_err();
        assert_eq!(error.code, "interaction_scene_unavailable");
        assert_eq!(error.message, "原互动现场已变化");
    }
}
use crate::dto::GuardRefusal;
use crate::http::LocalAgentClient;
use crate::state::AgentTokenState;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::State;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InteractionRunArgs {
    user_id: String,
    task_id: String,
    item_id: String,
}

#[derive(Deserialize)]
struct InteractionRunResponse {
    data: InteractionScene,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct InteractionScene {
    task_id: String,
    item_id: String,
    scene_id: String,
    status: String,
}

fn canonical_id(value: &str) -> bool {
    value
        .parse::<u64>()
        .is_ok_and(|id| id > 0 && id.to_string() == value)
}

fn valid_scene_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn owner(tokens: &AgentTokenState, user_id: &str) -> Result<String, GuardRefusal> {
    tokens.publication_user(user_id).map_err(|_| GuardRefusal {
        code: "interaction_identity_required".into(),
        message: "请使用互动任务所属账号重新登录后处理原现场".into(),
        ..Default::default()
    })
}

async fn request(
    client: &LocalAgentClient,
    tokens: &AgentTokenState,
    args: InteractionRunArgs,
    scene_id: Option<String>,
) -> Result<InteractionScene, GuardRefusal> {
    if !canonical_id(&args.task_id)
        || !canonical_id(&args.item_id)
        || scene_id.as_deref().is_some_and(|id| !valid_scene_id(id))
    {
        return Err(GuardRefusal {
            code: "interaction_input_invalid".into(),
            message: "互动任务、明细或现场信息无效，请刷新后重试".into(),
            ..Default::default()
        });
    }
    let user = owner(tokens, &args.user_id)?;
    let (operation, body, expected_status) = match &scene_id {
        Some(id) => ("resume", json!({"scene_id": id}), "resume_requested"),
        None => ("scene", json!({}), "awaiting_human"),
    };
    let path = format!(
        "/api/v1/interaction-run/{}/items/{}/{operation}",
        args.task_id, args.item_id
    );
    let response = client
        .post(&path)
        .header("X-Interaction-User-ID", user)
        .json(&body)
        .send()
        .await
        .map_err(GuardRefusal::unreachable)?;
    let status = response.status();
    let text = response.text().await.map_err(GuardRefusal::unreachable)?;
    if !status.is_success() {
        return Err(GuardRefusal::from_agent(status, &text));
    }
    owner(tokens, &args.user_id)?;
    let response: InteractionRunResponse =
        serde_json::from_str(&text).map_err(|_| GuardRefusal::unreadable(status))?;
    let scene = response.data;
    if scene.task_id != args.task_id
        || scene.item_id != args.item_id
        || !valid_scene_id(&scene.scene_id)
        || scene.status != expected_status
        || scene_id.is_some_and(|id| id != scene.scene_id)
    {
        return Err(GuardRefusal::unreadable(status));
    }
    Ok(scene)
}

#[tauri::command]
pub async fn local_interaction_scene(
    client: State<'_, LocalAgentClient>,
    tokens: State<'_, AgentTokenState>,
    args: InteractionRunArgs,
) -> Result<InteractionScene, GuardRefusal> {
    request(&client, &tokens, args, None).await
}

#[tauri::command]
pub async fn local_interaction_resume(
    client: State<'_, LocalAgentClient>,
    tokens: State<'_, AgentTokenState>,
    args: InteractionRunArgs,
    scene_id: String,
) -> Result<InteractionScene, GuardRefusal> {
    request(&client, &tokens, args, Some(scene_id)).await
}
