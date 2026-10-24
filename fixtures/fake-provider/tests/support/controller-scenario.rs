use serde_json::Value;

use super::Fixture;
use super::controller::Controller;

pub fn dispatch(controller: &mut Controller, provider: &mut Fixture, mode: &str) -> Vec<String> {
    controller.send(&format!("dispatch 9 {mode}"));
    controller.barrier("before_send");
    controller.send("send");
    let command = controller.outbound();
    assert_eq!(command, format!("submit 9 {mode}"));
    controller.barrier("sent");
    provider.send(&command);
    provider.barrier("before_accept");
    vec![command]
}

pub fn receive(controller: &mut Controller, provider: &Fixture) -> Value {
    let line = provider.event();
    let event: Value = serde_json::from_str(&line).unwrap();
    controller.send(&format!("event {line}"));
    controller.barrier(&format!("received {}", event["type"].as_str().unwrap()));
    event
}

pub fn persist(controller: &mut Controller, event: &Value) {
    controller.send("persist");
    controller.barrier(&format!("persisted {}", event["type"].as_str().unwrap()));
}

pub fn ack(controller: &mut Controller, provider: &mut Fixture) -> Value {
    provider.send("release before_accept");
    provider.barrier("before_ack");
    provider.send("release before_ack");
    let event = receive(controller, provider);
    assert_eq!(event["type"], "fake.ack");
    provider.barrier("before_effect");
    event
}
