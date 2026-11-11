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

/* sub-agent task ids to stop, for one turn */
#[derive(Debug, Default)]
pub struct StopInbox {
    receiver: Option<mpsc::Receiver<String>>,
}

impl StopInbox {
    pub fn listen(receiver: mpsc::Receiver<String>) -> Self {
        Self {
            receiver: Some(receiver),
        }
    }

    /* pends once the server side is gone */
    pub async fn next(&mut self) -> Option<String> {
        let task = match self.receiver.as_mut() {
            Some(receiver) => receiver.recv().await,
            None => std::future::pending().await,
        };

        if task.is_none() {
            self.receiver = None;
        }

        task
    }
}
