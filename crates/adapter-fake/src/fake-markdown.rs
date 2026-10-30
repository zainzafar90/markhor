use crate::fake_rng::SeededRng;

const NOUNS: &str = "queue,journal,dispatcher,cursor,snapshot,receipt,adapter,stream,worker,index,page,session,block,buffer,router,schema";

const VERBS: &str = "flushes,replays,validates,coalesces,claims,rebuilds,streams,pages,retries,parses,reconciles,indexes";

const ADJECTIVES: &str = "durable,bounded,stale,pending,ordered,cached,idle,active,recovered";

const TITLES: &str =
    "What changed,Why it works,Edge cases,How to test it,Next steps,The failure mode,Trade-offs";

fn sentence(rng: &mut SeededRng) -> String {
    let words = [
        "The",
        rng.pick(ADJECTIVES),
        rng.pick(NOUNS),
        rng.pick(VERBS),
        "each",
        rng.pick(NOUNS),
        "before the",
        rng.pick(ADJECTIVES),
        rng.pick(NOUNS),
    ];

    match rng.below(4) {
        0 => format!(
            "{} with `{}_{}`.",
            words.join(" "),
            rng.pick(NOUNS),
            rng.pick(NOUNS)
        ),
        1 => format!(
            "{}, so **{}** stays {}.",
            words.join(" "),
            rng.pick(NOUNS),
            rng.pick(ADJECTIVES)
        ),
        _ => format!("{}.", words.join(" ")),
    }
}

fn paragraph(rng: &mut SeededRng) -> String {
    let count = 2 + rng.below(4);

    (0..count)
        .map(|_| sentence(rng))
        .collect::<Vec<_>>()
        .join(" ")
}

fn list(rng: &mut SeededRng) -> String {
    let count = 3 + rng.below(4);
    let style = rng.below(3);

    (0..count)
        .map(|index| {
            let item = format!(
                "{} the {} {}",
                rng.pick(VERBS),
                rng.pick(ADJECTIVES),
                rng.pick(NOUNS)
            );

            match style {
                0 => format!("- {item}"),
                1 => format!("{}. {item}", index + 1),
                _ => format!("- [{}] {item}", if index % 2 == 0 { "x" } else { " " }),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn table(rng: &mut SeededRng) -> String {
    let mut rows = vec![
        "| Step | Owner | Latency |".to_owned(),
        "|---|---|---:|".to_owned(),
    ];

    for _ in 0..3 + rng.below(4) {
        rows.push(format!(
            "| {} {} | `{}` | {} ms |",
            rng.pick(VERBS),
            rng.pick(NOUNS),
            rng.pick(NOUNS),
            1 + rng.below(250)
        ));
    }

    rows.join("\n")
}

fn code(rng: &mut SeededRng, index: usize) -> String {
    let name = rng.pick(NOUNS);
    let other = rng.pick(NOUNS);
    let limit = 10 + rng.below(990);

    match index % 3 {
        0 => format!(
            "```ts\nexport function {name}Ready(items: readonly string[]): boolean {{\n  const {other} = items.filter((item) => item.length > 0);\n\n  if ({other}.length > {limit}) {{\n    return false;\n  }}\n\n  return {other}.every((item) => item.startsWith(\"{name}\"));\n}}\n```"
        ),
        1 => format!(
            "```rust\npub fn {name}_limit({other}: &[u64]) -> Result<u64, String> {{\n    let total: u64 = {other}.iter().sum();\n\n    if total > {limit} {{\n        return Err(format!(\"{name} over {limit}: {{total}}\"));\n    }}\n\n    Ok(total)\n}}\n```"
        ),
        _ => format!(
            "```bash\nset -euo pipefail\ncargo test -p markhor-{name} -- --nocapture\nfor run in $(seq 1 {limit}); do\n  curl -sf \"http://127.0.0.1:7420/v1/{other}?run=$run\" > /dev/null\ndone\n```"
        ),
    }
}

/* one heading-led section; index rotates the code language */
pub fn markdown_section(rng: &mut SeededRng, index: usize) -> String {
    let mut parts = vec![format!("## {}", rng.pick(TITLES)), paragraph(rng)];

    if rng.below(2) == 0 {
        parts.push(list(rng));
    }

    if index % 3 == 2 {
        parts.push(table(rng));
    }

    parts.push(code(rng, index));
    parts.push(paragraph(rng));

    parts.join("\n\n") + "\n\n"
}

/* at least min_chars, ending on a section boundary */
pub fn markdown_document(seed: u64, min_chars: usize) -> String {
    let mut rng = SeededRng::new(seed);
    let mut document = String::new();
    let mut index = 0;

    while document.len() < min_chars {
        document.push_str(&markdown_section(&mut rng, index));
        index += 1;
    }

    document
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_writes_the_same_markdown() {
        assert_eq!(markdown_document(7, 4000), markdown_document(7, 4000));
        assert_ne!(markdown_document(7, 4000), markdown_document(8, 4000));
    }

    #[test]
    fn a_document_mixes_every_markdown_shape() {
        let document = markdown_document(42, 6000);

        for marker in [
            "## ",
            "\n- ",
            "| Step |",
            "```ts\n",
            "```rust\n",
            "```bash\n",
            "**",
        ] {
            assert!(document.contains(marker), "missing {marker:?}");
        }

        assert!(document.len() >= 6000);
        assert_eq!(document.matches("```").count() % 2, 0);
    }
}
