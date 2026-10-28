#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Terminal,
    /* this token is the hub that drives moves, not a user device */
    Hub,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Capabilities {
    terminal: bool,
    hub: bool,
}

impl Capabilities {
    pub const ALL: Self = Self {
        terminal: true,
        hub: true,
    };

    pub fn has(self, capability: Capability) -> bool {
        match capability {
            Capability::Terminal => self.terminal,
            Capability::Hub => self.hub,
        }
    }

    pub fn set(&mut self, capability: Capability, enabled: bool) {
        match capability {
            Capability::Terminal => self.terminal = enabled,
            Capability::Hub => self.hub = enabled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_set_has_nothing_and_the_host_set_has_everything() {
        assert!(!Capabilities::default().has(Capability::Terminal));
        assert!(!Capabilities::default().has(Capability::Hub));
        assert!(Capabilities::ALL.has(Capability::Terminal));
        assert!(Capabilities::ALL.has(Capability::Hub));
    }

    #[test]
    fn the_hub_and_terminal_switches_are_independent() {
        let mut set = Capabilities::default();

        set.set(Capability::Hub, true);
        assert!(set.has(Capability::Hub));
        assert!(!set.has(Capability::Terminal));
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
