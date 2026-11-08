#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Terminal,
    /* hub token drives moves, not a user device */
    Hub,
    /* reaches the host's loopback dev servers */
    Preview,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Capabilities {
    terminal: bool,
    hub: bool,
    preview: bool,
}

impl Capabilities {
    pub const ALL: Self = Self {
        terminal: true,
        hub: true,
        preview: true,
    };

    pub fn has(self, capability: Capability) -> bool {
        match capability {
            Capability::Terminal => self.terminal,
            Capability::Hub => self.hub,
            Capability::Preview => self.preview,
        }
    }

    pub fn set(&mut self, capability: Capability, enabled: bool) {
        match capability {
            Capability::Terminal => self.terminal = enabled,
            Capability::Hub => self.hub = enabled,
            Capability::Preview => self.preview = enabled,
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
        assert!(!Capabilities::default().has(Capability::Preview));
        assert!(Capabilities::ALL.has(Capability::Preview));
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
