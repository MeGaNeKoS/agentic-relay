use super::*;

#[test]
fn reply_request_round_trips_with_the_frame_it_answers() {
    let request = Request::Reply {
        message_id: "5b0f0a52-6c1c-4c8e-9a52-1d6e0d2f1f10".into(),
        caller_candidates: vec![Candidate::Agy { conversation_id: "a".into() }],
        target: Target::Claude { session_id: "s".into(), config_dir: "C:/cfg".into() },
        text: "answer".into(),
        in_reply_to: "7d1c2e3f-0000-4000-8000-000000000001".into(),
    };
    let line = serde_json::to_string(&request).unwrap();
    assert!(line.contains(r#""action":"reply""#));
    let back: Request = serde_json::from_str(&line).unwrap();
    let Request::Reply { in_reply_to, text, .. } = back else { panic!("expected a reply request") };
    assert_eq!(in_reply_to, "7d1c2e3f-0000-4000-8000-000000000001");
    assert_eq!(text, "answer");
}

#[test]
fn accepted_response_serialises_as_its_own_status() {
    let line = serde_json::to_string(&Response::Accepted { message_id: "m".into() }).unwrap();
    assert_eq!(line, r#"{"status":"accepted","message_id":"m"}"#);
}
