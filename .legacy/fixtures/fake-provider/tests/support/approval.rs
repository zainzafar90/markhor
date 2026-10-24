use serde_json::Value;

use super::Fixture;

pub struct PendingApproval {
    pub request: Value,
    pub request_id: u64,
}

impl PendingApproval {
    pub fn check(&self, line: &str, kind: &str) -> Value {
        let event: Value = serde_json::from_str(line).unwrap();
        assert_eq!(event["type"], kind);
        assert_eq!(event["command_id"], self.request["command_id"]);
        assert_eq!(event["run_id"], self.request["run_id"]);
        if kind == "fake.approval_resolved" {
            assert_eq!(event["request_id"], self.request["request_id"]);
        }
        event
    }
}

pub fn request_approval(fixture: &mut Fixture, drop_ack: bool) -> PendingApproval {
    fixture.send("submit 9 approval");
    fixture.barrier("before_accept");
    fixture.send("release before_accept");
    fixture.barrier("before_ack");
    fixture.send(if drop_ack {
        "drop_ack"
    } else {
        "release before_ack"
    });
    let ack = if drop_ack {
        None
    } else {
        Some(fixture.event())
    };
    let request: Value = serde_json::from_str(&fixture.event()).unwrap();
    assert_eq!(request["type"], "fake.approval_requested");
    assert_eq!(request["command_id"], "9");
    request["run_id"].as_str().unwrap().parse::<u64>().unwrap();
    let request_id = request["request_id"].as_str().unwrap().parse().unwrap();
    let approval = PendingApproval {
        request,
        request_id,
    };
    if let Some(ack) = ack {
        approval.check(&ack, "fake.ack");
    }
    fixture.barrier("approval");
    approval
}
