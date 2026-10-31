import type { fromMarkdown } from "mdast-util-from-markdown";

type MdastNode = ReturnType<typeof fromMarkdown>["children"][number];

/* iterative so hostile nesting cannot overflow */
export function plainText(root: MdastNode): string {
  const parts: string[] = [];
  const stack: MdastNode[] = [root];

  while (stack.length > 0) {
    const node = stack.pop();

    if (!node) {
      break;
    }

    if ("value" in node) {
      parts.push(node.value);
    } else if (node.type === "image") {
      parts.push(node.alt ?? "");
    } else if ("children" in node) {
      for (let index = node.children.length - 1; index >= 0; index -= 1) {
        const child = node.children[index];

        if (child) {
          stack.push(child);
        }
      }
    }
  }

  return parts.join("");
}
