use super::*;

#[test]
fn other_variables_pass_through_and_the_block_ends_with_two_nuls() {
    let vars = [("A", "1"), ("PATH", "x;y")].map(|(name, value)| (OsString::from(name), OsString::from(value)));

    let block = environment_block(vars.into_iter());

    let expected: Vec<u16> = "A=1\0PATH=x;y\0\0".encode_utf16().collect();
    assert_eq!(block, expected);
}
