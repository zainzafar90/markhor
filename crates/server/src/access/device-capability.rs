#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Terminal,
}

/* what a paired device may use; the host token has all */
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Capabilities {
    terminal: bool,
}

impl Capabilities {
    pub const ALL: Self = Self { terminal: true };

    pub fn has(self, capability: Capability) -> bool {
        match capability {
            Capability::Terminal => self.terminal,
        }
    }

    pub fn set(&mut self, capability: Capability, enabled: bool) {
        match capability {
            Capability::Terminal => self.terminal = enabled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_set_has_nothing_and_the_host_set_has_everything() {
        assert!(!Capabilities::default().has(Capability::Terminal));
        assert!(Capabilities::ALL.has(Capability::Terminal));
    }

    #[test]
    fn a_capability_turns_on_and_off() {
        let mut set = Capabilities::default();

        set.set(Capability::Terminal, true);
        assert!(set.has(Capability::Terminal));
        set.set(Capability::Terminal, false);
        assert!(!set.has(Capability::Terminal));
    }
}
