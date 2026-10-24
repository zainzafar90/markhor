use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use tokio::sync::{mpsc, watch};
use zenro_contract::adapter::{
    Adapter, AdapterError, AdapterEvent, Capabilities, TurnEndStatus, TurnHandle, TurnRequest,
};

use crate::fake_barriers::Barriers;
use crate::fake_script::{Script, Step};

const FAKE_MODEL: &str = "fake-model";

enum Plan {
    Run(Script),
    FailStart(String),
}

pub struct FakeAdapter {
    plans: Mutex<VecDeque<Plan>>,
    starts: Mutex<Vec<TurnRequest>>,
    barriers: Arc<Barriers>,
}

impl FakeAdapter {
    pub fn new(barriers: Arc<Barriers>) -> Arc<Self> {
        Arc::new(Self {
            plans: Mutex::new(VecDeque::new()),
            starts: Mutex::new(Vec::new()),
            barriers,
        })
    }

    pub fn barriers(&self) -> Arc<Barriers> {
        self.barriers.clone()
    }

    pub fn push_script(&self, script: Script) {
        lock(&self.plans).push_back(Plan::Run(script));
    }

    pub fn fail_next_start(&self, message: &str) {
        lock(&self.plans).push_back(Plan::FailStart(message.to_owned()));
    }

    pub fn starts(&self) -> Vec<TurnRequest> {
        lock(&self.starts).clone()
    }
}

impl Adapter for FakeAdapter {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: false,
            interrupt: true,
        }
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

        let plan = lock(&self.plans).pop_front();
        let script = match plan {
            Some(Plan::FailStart(message)) => return Err(AdapterError::Spawn(message)),
            Some(Plan::Run(script)) => script,
            None => Script::echo(&request),
        };

        lock(&self.starts).push(request.clone());

        let (events, receiver) = mpsc::channel(64);
        let (interrupt, interrupt_rx) = watch::channel(false);
        let turn = Turn {
            request,
            events,
            interrupt: interrupt_rx,
            barriers: self.barriers.clone(),
            sent_output: false,
        };

        runtime.spawn(turn.play(script));

        Ok(TurnHandle {
            events: receiver,
            interrupt,
            decisions: tokio::sync::mpsc::channel(16).0,
        })
    }
}

struct Turn {
    request: TurnRequest,
    events: mpsc::Sender<AdapterEvent>,
    interrupt: watch::Receiver<bool>,
    barriers: Arc<Barriers>,
    sent_output: bool,
}

enum Flow {
    Continue,
    Stop,
}

impl Turn {
    async fn play(mut self, script: Script) {
        for step in script.steps {
            if let Flow::Stop = self.run_step(step).await {
                return;
            }
        }

        self.exit_without_ended().await;
    }

    async fn run_step(&mut self, step: Step) -> Flow {
        match step {
            Step::Delay(duration) => self.wait_or_interrupt(tokio::time::sleep(duration)).await,
            Step::Barrier(point) => {
                let barriers = self.barriers.clone();

                self.wait_or_interrupt(barriers.reach(point)).await
            }
            Step::Hang => self.wait_or_interrupt(std::future::pending()).await,
            Step::SessionStarted => {
                let event = AdapterEvent::SessionStarted {
                    native_session_id: self.request.native_session_id.clone(),
                    model: self.request.model.clone().unwrap_or(FAKE_MODEL.to_owned()),
                };

                self.send(event).await
            }
            Step::Emit(event) => self.send(event).await,
            Step::CrashBeforeOutput | Step::CrashMidOutput => {
                self.exit_without_ended().await;

                Flow::Stop
            }
        }
    }

    async fn wait_or_interrupt(&mut self, wait: impl Future<Output = ()>) -> Flow {
        let interrupt = &mut self.interrupt;
        let requested = tokio::select! {
            () = wait => return Flow::Continue,
            requested = async { interrupt.wait_for(|requested| *requested).await.is_ok() } => requested,
        };

        if requested {
            self.end(TurnEndStatus::Interrupted, None).await;
        }

        Flow::Stop
    }

    async fn send(&mut self, event: AdapterEvent) -> Flow {
        let ended = matches!(event, AdapterEvent::Ended { .. });

        if self.events.send(event).await.is_err() || ended {
            return Flow::Stop;
        }

        self.sent_output = true;

        Flow::Continue
    }

    /* mirrors the adapter rule for a process exit */
    async fn exit_without_ended(&mut self) {
        if self.sent_output {
            self.end(TurnEndStatus::Failed, Some("agent exited mid-turn"))
                .await;
        } else {
            self.end(
                TurnEndStatus::Unknown,
                Some("agent exited before any output"),
            )
            .await;
        }
    }

    async fn end(&mut self, status: TurnEndStatus, error: Option<&str>) {
        let event = AdapterEvent::Ended {
            status,
            error: error.map(str::to_owned),
        };

        let _ = self.events.send(event).await;
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
