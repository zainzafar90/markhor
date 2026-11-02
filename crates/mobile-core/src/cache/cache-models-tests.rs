use std::sync::Arc;

use markhor_contract::harness::Harness;
use markhor_contract::model_list::ModelsReply;

use super::{read, save};

const MODELS: &str = include_str!("../../../contract/fixtures/reply-models.json");

#[test]
fn writes_at_the_same_time_keep_every_list() {
    let dir = tempfile::tempdir().unwrap();
    let path = Arc::new(dir.path().to_str().unwrap().to_owned());
    let reply: ModelsReply = serde_json::from_str(MODELS).unwrap();

    for _ in 0..40 {
        let writers: Vec<_> = [Harness::Claude, Harness::Codex, Harness::Opencode]
            .into_iter()
            .map(|harness| {
                let (path, reply) = (Arc::clone(&path), reply.clone());

                std::thread::spawn(move || save(&path, harness, &reply).unwrap())
            })
            .collect();

        writers.into_iter().for_each(|each| each.join().unwrap());

        assert_eq!(read(&path).unwrap().agents.len(), 3);

        std::fs::remove_file(dir.path().join(super::FILE)).unwrap();
    }
}
