use markhor_contract::model_list::{ModelInfo, ModelSource, ProbedModels};

/* --effort values in Claude Code 2.1.310 --help */
const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

/* Claude Code 2.1.310 aliases: id, label, env family */
const ALIASES: [[&str; 3]; 8] = [
    ["fable", "Fable", "FABLE"],
    ["opus", "Opus", "OPUS"],
    ["sonnet", "Sonnet", "SONNET"],
    ["haiku", "Haiku", "HAIKU"],
    ["fable[1m]", "Fable, 1M context", "FABLE"],
    ["opus[1m]", "Opus, 1M context", "OPUS"],
    ["sonnet[1m]", "Sonnet, 1M context", "SONNET"],
    ["opusplan", "Opus plan, Sonnet build", "OPUS"],
];

/* env as Claude Code reads it: ANTHROPIC_DEFAULT_* */
pub fn claude_models(env: impl Fn(&str) -> Option<String>) -> ProbedModels {
    let default_label = match env("ANTHROPIC_MODEL") {
        Some(model) => format!("Default ({model})"),
        None => "Default".to_owned(),
    };
    let mut models = vec![ModelInfo {
        id: "default".to_owned(),
        label: default_label,
        is_default: true,
        efforts: Some(efforts()),
        context_window: None,
        /* a pin may name any model */
        accepts_images: env("ANTHROPIC_MODEL").is_none().then_some(true),
    }];

    for [id, label, family] in ALIASES {
        let named = env(&format!("ANTHROPIC_DEFAULT_{family}_MODEL_NAME"));
        let pinned = env(&format!("ANTHROPIC_DEFAULT_{family}_MODEL"));
        let variant = id.contains('[') || id == "opusplan";
        let label = match (named, pinned) {
            (Some(name), _) if !variant => name,
            (None, Some(model)) if !variant => format!("{label} ({model})"),
            _ => label.to_owned(),
        };

        models.push(ModelInfo {
            id: id.to_owned(),
            label,
            is_default: false,
            efforts: (family != "HAIKU").then(efforts),
            context_window: None,
            /* every Claude alias takes images */
            accepts_images: Some(true),
        });
    }

    ProbedModels {
        source: ModelSource::Static,
        models,
    }
}

/* default stays; an alias allows its 1M variant */
pub fn restrict(mut models: ProbedModels, allowed: &[String]) -> ProbedModels {
    if allowed.is_empty() {
        return models;
    }

    models.models.retain(|model| {
        let base = model.id.split('[').next().unwrap_or(&model.id);

        model.is_default || allowed.iter().any(|name| name == &model.id || name == base)
    });

    models
}

/* a pin means this list, not the account's */
pub fn is_pinned(env: impl Fn(&str) -> Option<String>) -> bool {
    env("ANTHROPIC_MODEL").is_some()
        || ALIASES.into_iter().any(|[_, _, family]| {
            env(&format!("ANTHROPIC_DEFAULT_{family}_MODEL")).is_some()
                || env(&format!("ANTHROPIC_DEFAULT_{family}_MODEL_NAME")).is_some()
        })
}

/* the handshake leaves these out */
pub fn variant_rows() -> Vec<ModelInfo> {
    claude_models(|_| None)
        .models
        .into_iter()
        .filter(|model| model.id.contains('[') || model.id == "opusplan")
        .collect()
}

fn efforts() -> Vec<String> {
    EFFORTS.map(str::to_owned).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(models: &ProbedModels) -> Vec<&str> {
        models.models.iter().map(|m| m.label.as_str()).collect()
    }

    #[test]
    fn plain_list_is_static_with_one_default() {
        let models = claude_models(|_| None);
        let defaults = models.models.iter().filter(|m| m.is_default).count();

        assert_eq!(models.source, ModelSource::Static);
        assert_eq!(defaults, 1);
        assert_eq!(&labels(&models)[..3], ["Default", "Fable", "Opus"]);
        assert_eq!(models.models[4].efforts, None);
    }

    #[test]
    fn aliases_take_images_and_a_pinned_default_does_not_say() {
        let plain = claude_models(|_| None);
        let pinned =
            claude_models(|key| (key == "ANTHROPIC_MODEL").then(|| "gateway-x".to_owned()));

        assert!(plain.models.iter().all(|m| m.accepts_images == Some(true)));
        assert_eq!(pinned.models[0].accepts_images, None);
        assert!(
            pinned.models[1..]
                .iter()
                .all(|m| m.accepts_images == Some(true))
        );
    }

    #[test]
    fn available_models_narrow_the_list_but_keep_default() {
        let allowed = ["opus".to_owned(), "haiku".to_owned()];
        let models = restrict(claude_models(|_| None), &allowed);
        let ids: Vec<&str> = models.models.iter().map(|m| m.id.as_str()).collect();

        assert_eq!(ids, ["default", "opus", "haiku", "opus[1m]"]);
        assert_eq!(restrict(claude_models(|_| None), &[]).models.len(), 9);
    }

    #[test]
    fn env_names_and_pins_relabel_their_alias_only() {
        let env = |key: &str| match key {
            "ANTHROPIC_MODEL" => Some("claude-opus-5-5".to_owned()),
            "ANTHROPIC_DEFAULT_OPUS_MODEL_NAME" => Some("Team Opus".to_owned()),
            "ANTHROPIC_DEFAULT_SONNET_MODEL" => Some("claude-sonnet-5".to_owned()),
            _ => None,
        };
        let models = claude_models(env);
        let all = labels(&models);

        assert_eq!(all[0], "Default (claude-opus-5-5)");
        assert_eq!(all[2], "Team Opus");
        assert_eq!(all[3], "Sonnet (claude-sonnet-5)");
        assert_eq!(all[6], "Opus, 1M context");
    }
}
