use crate::find::query::find_words;

/* every 3-block mix of fences, links, non-ASCII */
const BLOCKS: [&str; 20] = [
    "foo\n",
    "bar\n",
    "seq x\n",
    "```ts\n",
    "```\n",
    "~~~ts\n",
    "~~~\n",
    "  ```ts\n",
    "`foo` bar\n",
    "[a](u) foo\n",
    "[a]: u\n",
    "Ünï foo\n",
    "foo ```ts bar\n",
    "foo, \n",
    "foo — \n",
    "```ts —\n",
    "```é\n",
    "seq```py\n",
    "x ~~~ts ```py\n",
    "é```ts\n",
];

const QUERIES: [&str; 16] = [
    "seq", "ts", "se", "foo", "bar", "foo bar", "seq ts", "bar foo", "foo ts", "foo b", "seq x",
    "a b", "ts py", "foo py", "x ts", "seq py",
];

pub fn texts() -> Vec<String> {
    let mut texts = Vec::new();

    for one in BLOCKS {
        for two in BLOCKS {
            for three in BLOCKS {
                texts.push(format!("{one}{two}{three}"));
            }
        }
    }

    texts
}

pub fn queries() -> Vec<Vec<String>> {
    QUERIES.iter().map(|query| find_words(query)).collect()
}
