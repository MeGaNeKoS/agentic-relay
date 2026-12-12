use super::*;
use crate::transport::agy::transcript::turn_since;

#[test]
fn turn_since_keeps_only_the_steps_after_the_boundary() {
    let records = [
        record(1, "USER_EXPLICIT", "USER_INPUT", "old"),
        record(4, "MODEL", "PLANNER_RESPONSE", "old answer"),
        record(5, "USER_EXPLICIT", "USER_INPUT", "new"),
    ];

    let turn = turn_since(&records, Some(4));

    assert_eq!(turn.len(), 1);
    assert_eq!(turn[0].content, "new");
    assert_eq!(turn_since(&records, None).len(), 3);
}
