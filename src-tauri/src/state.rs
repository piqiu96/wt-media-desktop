//! Native state managed by Tauri and read by the command modules.
//!
//! None of this reaches Vue. `DesktopSession` can act for this machine's Desktop
//! login, so it stays in native memory: the command that acquires it answers
//! whether it is held and when it expires, never the token itself.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tauri_plugin_shell::process::CommandChild;
use uuid::Uuid;

/// Owns the Local Agent child for the lifetime of the Desktop session.
/// Keeping the handle here makes start/stop deterministic in both packaged
/// sidecar mode and the Python fallback used by development builds.
#[derive(Default)]
pub struct AgentProcess(pub Mutex<Option<CommandChild>>);

/// The id of the Agent session Desktop is currently supervising, if any.
///
/// **In-process only**, by ruling (D-10): Desktop sends no `X-Operation-Id`, the
/// Agent consumes no such header, and the value never enters the sidecar's
/// environment. It exists so the records *around* one Agent session — start,
/// health, stop, exit — can be read as one session rather than as a series of
/// unrelated lines, and so two sessions in one desktop run are told apart.
///
/// Held beside `AgentProcess` because the two answer the same question and must
/// not disagree: `start` sets it when it stores a child, `stop` clears it when it
/// takes the child away.
#[derive(Clone, Default)]
pub struct OperationId(Arc<Mutex<Option<String>>>);

impl OperationId {
    /// A fresh id for one Agent session.
    ///
    /// v4, from the dependency `RuntimeToken` already uses. Not derived from the
    /// token, the port or the clock: it is a label for a session, and a label
    /// that could be read back into anything else would be a second way to ask
    /// this process what it is doing.
    pub fn generate() -> String {
        Uuid::new_v4().to_string()
    }

    /// Remember `id` as the supervised session's.
    ///
    /// A poisoned lock is deliberately not an error. The id is diagnostic
    /// metadata, and failing a start because a label could not be written would
    /// trade a missing label for a broken feature; the records then read exactly
    /// as they do outside a session, which is a shape the reader already knows.
    pub fn set(&self, id: String) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = Some(id);
        }
    }

    /// Forget the session — the Agent is no longer being supervised.
    pub fn clear(&self) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = None;
        }
    }

    /// The session's id, or `None` when no session is being supervised.
    ///
    /// Returns an owned `String` because the lock cannot be held across the call
    /// sites: a record is emitted while the guard would still be alive.
    pub fn current(&self) -> Option<String> {
        self.0.lock().ok().and_then(|slot| slot.clone())
    }
}

/// The sidecar's recent output, for diagnostics only.
///
/// Shared rather than owned by the reader so a failed start or health check can
/// report what the sidecar last printed. The buffer's rules (capacity, blank
/// handling, the summary shape) live in `sidecar::drain`; this is only the
/// handle Tauri manages.
#[derive(Clone, Default)]
pub struct SidecarLog(pub Arc<Mutex<VecDeque<String>>>);
#[derive(Clone)]
pub struct DesktopSession {
    pub user_id: String,
    pub generation: u64,
    pub token: String,
    pub expires_at: Option<i64>,
}

#[derive(Default)]
struct DesktopSessionContext {
    token: Option<DesktopSession>,
    generation: u64,
}

#[derive(Default)]
pub struct DesktopSessionState {
    context: Mutex<DesktopSessionContext>,
    pub configuration: tokio::sync::Mutex<()>,
}

impl DesktopSessionState {
    pub fn get(&self) -> Option<DesktopSession> {
        self.context.lock().ok().and_then(|slot| slot.token.clone())
    }

    #[cfg(test)]
    pub fn set(&self, token: DesktopSession) {
        if let Ok(mut slot) = self.context.lock() {
            slot.token = Some(token);
            slot.generation += 1;
        }
    }

    pub fn begin_configuration(&self) -> Result<u64, String> {
        let mut slot = self.context.lock().map_err(|_| "本机身份暂不可用")?;
        slot.generation += 1;
        slot.token = None;
        Ok(slot.generation)
    }

    pub fn install(&self, session: DesktopSession) -> bool {
        let Ok(mut slot) = self.context.lock() else {
            return false;
        };
        if slot.generation != session.generation {
            return false;
        }
        slot.token = Some(session);
        true
    }

    pub fn clear_session(&self) {
        if let Ok(mut slot) = self.context.lock() {
            slot.token = None;
            slot.generation += 1;
        }
    }

    pub fn publication_user(&self, expected: &str) -> Result<String, String> {
        let slot = self.context.lock().map_err(|_| "本机身份暂不可用")?;
        let user = slot
            .token
            .as_ref()
            .map(|session| session.user_id.as_str())
            .filter(|user| *user == expected && !user.is_empty())
            .ok_or("登录身份已变化，请重新登录后处理发布内容")?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "本机时间无效")?
            .as_secs() as i64;
        if slot
            .token
            .as_ref()
            .and_then(|token| token.expires_at)
            .is_none_or(|expiry| expiry <= now)
        {
            return Err("登录已过期，请重新登录后处理发布内容".into());
        }
        Ok(user.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// 没配置过就是没配置过；配置后读回同一个值。
    #[test]
    fn the_desktop_session_is_held_until_it_is_replaced() {
        let state = DesktopSessionState::default();
        assert!(state.get().is_none());

        state.set(DesktopSession {
            user_id: "9".into(),
            generation: 1,
            token: "v1.first".into(),
            expires_at: Some(1_800_000_000),
        });
        let held = state.get().expect("the token must be readable back");
        assert_eq!(held.token, "v1.first");
        assert_eq!(held.expires_at, Some(1_800_000_000));

        state.set(DesktopSession {
            user_id: "9".into(),
            generation: 1,
            token: "v1.second".into(),
            expires_at: None,
        });
        assert_eq!(state.get().expect("replaced").token, "v1.second");
    }

    #[test]
    fn logout_clears_session_and_fences_pending_configuration() {
        let state = DesktopSessionState::default();
        state.set(DesktopSession {
            user_id: String::new(),
            generation: 1,
            token: "opaque.unverified".into(),
            expires_at: Some(4_000_000_000),
        });
        assert!(
            state.publication_user("9").is_err(),
            "opaque token has no trusted draft identity"
        );
        let generation = state.begin_configuration().unwrap();
        assert!(state.install(DesktopSession {
            user_id: "9".into(),
            generation,
            token: "issued".into(),
            expires_at: Some(4_000_000_000)
        }));
        assert_eq!(state.publication_user("9").unwrap(), "9");
        assert!(
            state.publication_user("10").is_err(),
            "page cannot select another owner"
        );
        state.clear_session();
        assert!(state.get().is_none());
        assert!(state.publication_user("9").is_err());
        assert!(
            !state.install(DesktopSession {
                user_id: "9".into(),
                generation,
                token: "late".into(),
                expires_at: Some(4_000_000_000)
            }),
            "logout fences an in-flight sync"
        );
        let generation = state.begin_configuration().unwrap();
        state.install(DesktopSession {
            user_id: "9".into(),
            generation,
            token: "expired".into(),
            expires_at: Some(1),
        });
        assert!(state.publication_user("9").is_err());
    }

    /// Nothing is supervised until a start says so.
    #[test]
    fn a_fresh_holder_has_no_session() {
        assert_eq!(OperationId::default().current(), None);
    }

    /// Set, read back, clear — and clear is a real change of state, not a
    /// no-op that happens to read as `None` afterwards.
    #[test]
    fn the_session_is_held_until_it_is_cleared() {
        let session = OperationId::default();
        session.set("session-one".to_string());
        assert_eq!(session.current().as_deref(), Some("session-one"));

        session.clear();
        assert_eq!(session.current(), None, "clearing must be observable");

        session.set("session-two".to_string());
        assert_eq!(session.current().as_deref(), Some("session-two"));
    }

    /// Every session gets its own id, and it is a v4 UUID.
    ///
    /// The shape is pinned because "distinct strings" alone would accept a
    /// counter, and a counter in a log line reads as a sequence number rather
    /// than as an identifier. The count of distinct values is what rules out a
    /// constant, which is the mutation this exists for.
    #[test]
    fn each_session_gets_its_own_uuid() {
        let ids: Vec<String> = (0..32).map(|_| OperationId::generate()).collect();

        assert_eq!(
            ids.iter().collect::<BTreeSet<_>>().len(),
            32,
            "ids must not repeat within a run: {ids:?}"
        );
        for id in &ids {
            assert_eq!(id.len(), 36, "not a UUID: {id}");
            assert_eq!(
                id.chars().filter(|c| *c == '-').count(),
                4,
                "not a hyphenated UUID: {id}"
            );
            assert!(
                id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'),
                "not hexadecimal: {id}"
            );
        }
    }
}
