use super::*;

#[test]
fn agy_address_takes_a_conversation_or_title_and_a_message() {
    let (target, text) = resolve(&["send", "agy", "my-task", "hello"]).unwrap();
    assert_eq!(target, Target::Agy { id_or_title: "my-task".into() });
    assert_eq!(text, "hello");
}
