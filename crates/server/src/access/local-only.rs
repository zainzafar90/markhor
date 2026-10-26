use crate::server_app::App;

/* the server allows a public bind */
#[derive(Debug, PartialEq, Eq)]
pub struct PublicBind;

/* terminals and previews are for loopback or private binds only */
pub fn local_only_gate(app: &App) -> Result<(), PublicBind> {
    match app.local_only {
        true => Ok(()),
        false => Err(PublicBind),
    }
}
