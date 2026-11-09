use super::*;

#[test]
fn a_host_id_is_one_plain_token() {
    assert_eq!(node_id_of("PRR_kwDO1\n").unwrap(), "PRR_kwDO1");
    assert_eq!(
        node_id_of("MDEyOklzc3VlQ29tbWVudDE=").unwrap(),
        "MDEyOklzc3VlQ29tbWVudDE="
    );
    assert!(node_id_of("a+b/c=").is_ok());
    assert!(node_id_of("").is_err());
    assert!(node_id_of("a b").is_err());
    assert!(node_id_of("a\"){evil}").is_err());
    assert!(node_id_of(&"a".repeat(257)).is_err());
}
