use markhor_contract::agent_stdout_lines::AgentLines;
use tokio::io::AsyncWriteExt;

use super::read_answer;

#[tokio::test]
async fn an_endless_line_ends_the_probe_instead_of_filling_memory() {
    let (source, mut writer) = tokio::io::duplex(64 * 1024);
    let flood = tokio::spawn(async move {
        let chunk = vec![b'a'; 1024 * 1024];

        for _ in 0..20 {
            if writer.write_all(&chunk).await.is_err() {
                return;
            }
        }
    });
    let mut lines = AgentLines::new(source);
    let answer = read_answer(&mut lines).await;

    flood.abort();

    assert!(
        matches!(&answer, Err(error) if error.starts_with("cannot read pi")),
        "{answer:?}"
    );
}

#[tokio::test]
async fn the_answer_is_found_among_other_frames() {
    let frames = concat!(
        r#"{"type":"event","x":1}"#,
        "\n",
        r#"{"type":"response","id":"markhor-commands","success":true,"data":{"commands":[]}}"#,
        "\n"
    );
    let mut lines = AgentLines::new(frames.as_bytes());

    assert!(read_answer(&mut lines).await.is_ok());
}
