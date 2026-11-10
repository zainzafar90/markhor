use markhor_contract::pull_request_list::{PrListFilter, PrListState};

/* host and group/subgroup/project of a remote */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitlabProject {
    pub host: String,
    pub path: String,
}

impl GitlabProject {
    /* full URL pins the instance */
    pub fn repo_arg(&self) -> String {
        format!("https://{}/{}", self.host, self.path)
    }
}

/* glab mr list has no portable @me filters */
pub fn unsupported_filter(filter: &PrListFilter) -> Option<&'static str> {
    if filter.mine {
        return Some("the mine filter is not available for GitLab projects");
    }

    filter
        .review_requested
        .then_some("the review requested filter is not available for GitLab projects")
}

/* gitlab caps a page at 100 */
pub const LIST_PAGE: usize = 100;

/* page number and skip count */
pub fn page_of(cursor: usize) -> (usize, usize) {
    (cursor / LIST_PAGE + 1, cursor % LIST_PAGE)
}

/* per_page=1 page holding the row after this page */
pub fn probe_page(page: usize) -> usize {
    page * LIST_PAGE + 1
}

pub fn list_args(
    project: &GitlabProject,
    filter: &PrListFilter,
    per_page: usize,
    page: usize,
) -> Vec<String> {
    let mut args = ["mr", "list", "--repo"].map(str::to_owned).to_vec();

    args.push(project.repo_arg());
    args.extend(["-F", "json", "--per-page"].map(str::to_owned));
    args.extend([per_page.to_string(), "--page".to_owned(), page.to_string()]);

    match filter.state {
        PrListState::Open => {}
        PrListState::Closed => args.push("--closed".to_owned()),
        PrListState::Merged => args.push("--merged".to_owned()),
    }

    if filter.draft {
        args.push("--draft".to_owned());
    }

    if let Some(label) = filter.label.as_deref().filter(|label| !label.is_empty()) {
        args.push(format!("--label={label}"));
    }

    args
}

pub fn view_args(project: &GitlabProject, number: u64) -> Vec<String> {
    ["mr", "view"]
        .map(str::to_owned)
        .into_iter()
        .chain([number.to_string(), "--repo".to_owned(), project.repo_arg()])
        .chain(["-F".to_owned(), "json".to_owned()])
        .collect()
}

/* pins the instance for glab api */
pub fn api_args(project: &GitlabProject, path: String) -> Vec<String> {
    ["api", "--hostname", &project.host, &path]
        .map(str::to_owned)
        .to_vec()
}
