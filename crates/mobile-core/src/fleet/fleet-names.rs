/* (slot, machine name, host) in; (slot, name) out */
pub fn display_names(servers: &[(String, Option<String>, String)]) -> Vec<(String, String)> {
    let label =
        |each: &(String, Option<String>, String)| each.1.clone().unwrap_or_else(|| each.2.clone());

    servers
        .iter()
        .map(|each| {
            let name = label(each);
            let shared = servers.iter().filter(|other| label(other) == name).count() > 1;

            match shared && each.1.is_some() {
                true => (each.0.clone(), format!("{name} ({})", each.2)),
                false => (each.0.clone(), name),
            }
        })
        .collect()
}
