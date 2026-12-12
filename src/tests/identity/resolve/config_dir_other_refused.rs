use super::*;
use crate::identity::resolve_caller;

#[tokio::test]
async fn a_session_kept_in_another_config_dir_is_not_found() {
    let env = DirKeyedEnvironment { config_dir: "C:/Users/me/.claude-kokage", session: session(50, "s1", 500) };
    let candidate = Candidate::Claude { pid: 50, session_id: "s1".into(), config_dir: "C:/Users/me/.claude".into() };

    let refusal = resolve_caller(&[candidate], 1, &env, &NoCalls).await.unwrap_err();

    assert!(refusal.0.contains("no session file in C:/Users/me/.claude"), "{}", refusal.0);
}
