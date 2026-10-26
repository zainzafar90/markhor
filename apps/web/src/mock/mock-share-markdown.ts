import type { ShareItem } from "../contract/share-contract.ts";

function quote(text: string): string {
  return text
    .split("\n")
    .map((line) => (line === "" ? ">" : `> ${line}`))
    .join("\n");
}

function block(item: ShareItem): string {
  switch (item.kind) {
    case "user": {
      const head = `## You${item.time === null ? "" : ` · ${item.time}`}${item.starred ? " ★" : ""}`;
      const images =
        item.attachments.length > 0 ? `\n\nImages: ${item.attachments.join(", ")}` : "";

      return `${head}\n\n${quote(item.text)}${images}`;
    }
    case "agent": {
      return `**${item.agent} · ${item.model}**`;
    }
    case "reply": {
      return item.text.trimEnd();
    }
    case "tool": {
      const output = item.output === null ? "" : `\n\n  \`\`\`\n  ${item.output}\n  \`\`\``;

      return `- ${item.line}${output}`;
    }
    case "thinking": {
      return `> **Thinking**\n>\n${quote(item.text.trimEnd())}`;
    }
    case "notice": {
      return `*${item.text.replaceAll("*", "\\*")}*`;
    }
  }
}

/* the mock's stand-in for the server's Markdown */
export function mockMarkdown(title: string, items: readonly ShareItem[]): string {
  return `${[`# ${title}`, ...items.map(block)].join("\n\n")}\n`;
}
