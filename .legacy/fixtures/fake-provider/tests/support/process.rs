use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

pub fn wait_for_exit(child: &mut Child) -> ExitStatus {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }

        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("fixture failed to exit within three seconds");
        }

        std::thread::sleep(Duration::from_millis(2));
    }
}
