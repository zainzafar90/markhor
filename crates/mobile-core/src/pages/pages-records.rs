/* url is absolute, built from the paired origin only */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PageLink {
    pub link_id: String,
    pub url: String,
    pub title: String,
    pub size: u64,
    pub expires_in_secs: u64,
}
