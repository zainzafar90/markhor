use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::session::session_core::Session;

impl Session {
    pub fn set_shelf_rule(&self, rule: ShelfRule) {
        {
            let mut state = self.lock();

            if state.shelf == rule {
                return;
            }

            state.shelf = rule;
        }

        self.touch();
    }
}
