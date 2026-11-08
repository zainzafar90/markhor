/* ported from T3 Code (MIT): packages/provider-core/src/server/maintenanceResolver.ts */
use std::path::PathBuf;

use crate::agent_cli::find::is_executable;
use crate::agent_cli::update_plan::UpdatePlan;

/* real path inside a Cellar or Caskroom keg */
pub struct Keg {
    prefix: PathBuf,
    name: String,
    cask: bool,
}

pub fn homebrew_keg(real: &str) -> Option<Keg> {
    let text = real.replace('\\', "/");
    let lower = text.to_ascii_lowercase();
    let (at, marker, cask) = [("/cellar/", false), ("/caskroom/", true)]
        .into_iter()
        .filter_map(|(marker, cask)| Some((lower.rfind(marker)?, marker, cask)))
        .max_by_key(|(at, ..)| *at)?;
    let mut rest = text[at + marker.len()..].splitn(3, '/');
    let name = rest.next().filter(|name| !name.is_empty())?;

    rest.next().filter(|version| !version.is_empty())?;
    rest.next()?;

    Some(Keg {
        prefix: PathBuf::from(if at == 0 { "/" } else { &text[..at] }),
        name: name.to_owned(),
        cask,
    })
}

/* no brew beside keg, or mise: no guess */
pub fn homebrew_plan(keg: Keg) -> UpdatePlan {
    let brew = keg.prefix.join("bin/brew");

    if keg.name.eq_ignore_ascii_case("mise") || !is_executable(&brew) {
        return UpdatePlan::Manual;
    }

    let cask = keg.cask.then(|| "--cask".to_owned());
    let args = ["upgrade".to_owned()]
        .into_iter()
        .chain(cask)
        .chain([keg.name])
        .collect();

    UpdatePlan::Brew { brew, args }
}
