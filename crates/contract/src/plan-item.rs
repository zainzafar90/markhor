use serde::{Deserialize, Serialize};

/* ExitPlanMode tool input */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanItem {
    pub plan: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl PlanItem {
    /* none: a blank plan is no plan */
    pub fn new(markdown: &str) -> Option<Self> {
        if markdown.trim().is_empty() {
            return None;
        }

        Some(Self {
            plan: markdown.to_owned(),
            title: heading_title(markdown),
        })
    }

    pub fn tool_input(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

/* first heading of level 1 to 3 */
pub fn heading_title(markdown: &str) -> Option<String> {
    markdown.lines().find_map(|line| {
        let text = line.trim_start_matches('#');
        let level = line.len() - text.len();
        let title = text.strip_prefix(' ').or_else(|| text.strip_prefix('\t'))?;

        ((1..=3).contains(&level) && !title.trim().is_empty()).then(|| title.trim().to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_is_the_first_heading_up_to_level_three() {
        assert_eq!(
            heading_title("intro\n## Do it  \n- a"),
            Some("Do it".into())
        );
        assert_eq!(heading_title("#### deep\n# Top"), Some("Top".into()));
        assert_eq!(heading_title("#nospace\n- a"), None);
        assert_eq!(heading_title("# \n- a"), None);
    }

    #[test]
    fn a_blank_plan_is_none_and_the_input_keeps_the_plan_key() {
        assert_eq!(PlanItem::new("  \n"), None);

        let item = PlanItem::new("# A\n- b").unwrap();
        let input: serde_json::Value = serde_json::from_str(&item.tool_input().unwrap()).unwrap();

        assert_eq!(input["plan"], "# A\n- b");
        assert_eq!(input["title"], "A");
        assert!(PlanItem::new("- b").unwrap().title.is_none());
    }
}
