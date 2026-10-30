use markhor_server::AgentCliConfig;

pub struct Launch {
    pub allow_public_bind: bool,
    pub agent_cli: AgentCliConfig,
}

impl Launch {
    pub fn plain() -> Self {
        Self::with_agent_cli(AgentCliConfig::from_process())
    }

    pub fn public_bind() -> Self {
        Self {
            allow_public_bind: true,
            ..Self::plain()
        }
    }

    pub fn with_agent_cli(agent_cli: AgentCliConfig) -> Self {
        Self {
            allow_public_bind: false,
            agent_cli,
        }
    }
}
