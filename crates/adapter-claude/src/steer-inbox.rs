use markhor_contract::turn_input::SteerInput;
use tokio::sync::mpsc;

/* steers from the server for one turn */
#[derive(Debug, Default)]
pub struct SteerInbox {
    receiver: Option<mpsc::Receiver<SteerInput>>,
}

impl SteerInbox {
    pub fn listen(&mut self, receiver: mpsc::Receiver<SteerInput>) {
        self.receiver = Some(receiver);
    }

    pub fn listening(&self) -> bool {
        self.receiver.is_some()
    }

    pub async fn next(&mut self) -> Option<SteerInput> {
        match self.receiver.as_mut() {
            Some(receiver) => receiver.recv().await,
            None => std::future::pending().await,
        }
    }

    pub fn close(&mut self) {
        self.receiver = None;
    }
}
