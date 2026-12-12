use super::*;
use crate::identity::{Identity, resolve_caller};

#[tokio::test]
async fn a_session_is_found_in_the_config_dir_its_candidate_names() {
    let env = DirKeyedEnvironment { config_dir: "C:/Users/me/.claude-kokage", session: session(50, "s1", 500) };
    let candidate = Candidate::Claude { pid: 50, session_id: "s1".into(), config_dir: "C:/Users/me/.claude-kokage".into() };

    let identity = resolve_caller(&[candidate], 1, &env, &NoCalls).await.unwrap().identity;

    assert_eq!(identity, Identity::Claude { session_id: "s1".into(), config_dir: "C:/Users/me/.claude-kokage".into() });
}
