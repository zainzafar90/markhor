use std::sync::{Mutex, PoisonError};

/* the one server this app is paired with */
#[derive(Default)]
pub struct MobileState {
    origin: Mutex<Option<String>>,
    allowed: Mutex<Vec<String>>,
}

impl MobileState {
    pub fn origin(&self) -> Option<String> {
        self.origin
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn set_origin(&self, origin: &str) {
        *self.origin.lock().unwrap_or_else(PoisonError::into_inner) = Some(origin.to_owned());
    }

    /* true once per origin; capabilities cannot repeat */
    pub fn first_allow(&self, origin: &str) -> bool {
        let mut allowed = self.allowed.lock().unwrap_or_else(PoisonError::into_inner);

        if allowed.iter().any(|known| known == origin) {
            return false;
        }

        allowed.push(origin.to_owned());
        true
    }
}
