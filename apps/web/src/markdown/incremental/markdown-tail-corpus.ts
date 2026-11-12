/* fixed documents for the incremental parse tests */
export const CORPUS: readonly string[] = [
  "## Plan\n\nThe **durable** queue runs *each* `step`.\n\nSee [spec](https://x.dev/s?id=1) and ~~old~~.\n\nEnd.",
  "| a | b |\n|---|--:|\n| `c` | **d** |\n| e | f |\n\nAfter the table.\n\n| x |\n|---|\n| 1 |\n\nLast",
  "```ts\nconst a = 1;\n\nconst b = 2;\n```\n\nText between.\n\n~~~\nopen fence\n\nstill code",
  "- one\n- two\n  - nested a\n  - nested b\n\n- three\n\nParagraph.\n\n1. first\n2. second\n\n   continued\n\n3. third",
  "> quote line\n> continues\n\n> second quote\nlazy continuation\n\n> [!NOTE]\n> callout text\n\nAfter.",
  "Setext heading\n---\n\nAnother\n===\n\nText\n\n---\n\nrule above",
  "Intro [ref] and [other][o].\n\n[ref]: https://a.dev\n[o]: https://b.dev\n\nAfter defs [ref].",
  "Early [late] link.\n\nMiddle paragraph.\n\n[late]: https://late.dev\n\nEnd.",
  "Note[^1] here.\n\nMiddle.\n\n[^1]: The note.\n\nEnd[^1].",
  "<details>\n<summary>More</summary>\n\nInside text.\n\n</details>\n\nOutside.",
  "Привет мир. 你好，世界。\n\nباراگراف دوم\n\n- 🚀 emoji item\n- naïve café\n\nنهایت",
  "Math $$x^2$$ inline.\n\n$$\na + b\n\n$$\n\nAfter `code` and $y$ single.\n\n\\[ z \\] end",
  "Stray ` tick here.\n\nMiddle text.\n\nAnother ` tick.\n\nEnd.",
  "    indented code\n\n    still code\n\nParagraph after.\n\n    code again",
  "> ```\n> quoted fence\n\nafter quote\n\n- item\n  ```\n  list fence\n\nend",
  "Line one\r\n\r\nLine two\r\n\r\n| a |\r\n|---|\r\n| 1 |\r\n\r\nEnd",
  "<div>\nhtml block\n\nstill html?\n</div>\n\nPlain.\n\n<!-- comment\n\nstill comment -->\n\nEnd.",
  "Intro\n\n1. one\n2. two\n\n   continued\n3. three\n\n\n1. again\n2. more",
  "Intro\n\n    indented code\n\n\n- \n\n- x\n\n    code\n\n* \n\nend",
  "# Title\n\nPara one.\n\n## Sub\n\nPara two with trailing  \nhard break.\n\n###### Deep\n\nDone",
];

type Pick = (count: number) => number;

const FRAGMENTS: readonly string[] = [
  "A plain paragraph with **bold**, *em*, `code` and a [link](https://x.dev).",
  "# Heading with `code`",
  "Setext heading\n---",
  "Another setext\n===",
  "- item a\n- item b\n  - nested\n    - deeper\n- item c",
  "1. one\n2. two\n\n   continued para\n3. three",
  "- [x] done\n- [ ] todo",
  "> quote line\n> second\nlazy line",
  "> [!WARNING]\n> careful",
  "> > nested quote",
  "| h1 | h2 |\n|:--|--:|\n| a | b |\n| c | d |",
  "```js\nlet a = 1;\n\nlet b = 2;\n```",
  "~~~\ntilde fence\n~~~",
  "```\nunclosed fence\n\nmore",
  "    indented code",
  "---",
  "$$\nx^2 + y^2\n$$",
  "Inline $z$ and \\(w\\) math.",
  "Ref use [alpha] and [beta][b].",
  "[alpha]: https://alpha.dev",
  '[b]: https://b.dev "Title"',
  "Foot[^n] note.",
  "[^n]: footnote text",
  "<details>\n<summary>S</summary>\n\nbody\n\n</details>",
  "<div>raw html</div>",
  "Unicode: Привет, 你好, مرحبا, naïve 🚀",
  "Stray ` tick",
  "Hard break  \nnext line",
  "![alt](https://x.dev/i.png) and https://auto.link",
  "- item\n\n  para in item\n\n- next",
  "   - indented list\n   - again",
  "* star item\n* star two",
  "***",
  "| no | lead |\n--|--\nx | y",
  "trailing spaces   ",
  "<!-- note -->",
  "\\*escaped\\* and ***both***",
  "- a\n\n\n- b",
  "10. ten\n11. eleven",
  "\ttabbed line",
  "#hashtag and > not quote",
];

const JOINERS: readonly string[] = ["\n\n", "\n\n", "\n\n", "\n", "\n\n\n", "\n  \n"];

function random(seed: number): Pick {
  let state = seed;

  return (count) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;

    return (state >>> 8) % count;
  };
}

/* seeded block mix; coupled ones are rare */
export function generated(seed: number): string {
  const pick = random(seed * 7919);
  const calm = FRAGMENTS.filter((_, index) => index < 18 || index >= 25);
  const parts: string[] = [];

  for (let count = 4 + pick(10); count > 0; count -= 1) {
    const pool = seed % 4 === 0 ? FRAGMENTS : calm;

    parts.push(pool[pick(pool.length)] ?? "");
    parts.push(JOINERS[pick(JOINERS.length)] ?? "\n\n");
  }

  return parts.join("");
}
