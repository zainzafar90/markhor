use tokio::sync::Notify;

#[derive(Default)]
pub struct Hold {
    pub reached: Notify,
    pub proceed: Notify,
}
