pub struct FakeGroup(pub u32);

impl Drop for FakeGroup {
    fn drop(&mut self) {
        let group = i32::try_from(self.0).unwrap();
        let sent = unsafe { libc::killpg(group, libc::SIGKILL) };

        /* a just-emptied group can answer EPERM */
        let gone = [Some(libc::ESRCH), Some(libc::EPERM)];

        if sent != 0 {
            assert!(gone.contains(&std::io::Error::last_os_error().raw_os_error()));
        }
    }
}
