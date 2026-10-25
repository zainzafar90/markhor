/* styles that change where text wraps */
const COPIED = [
  "boxSizing",
  "width",
  "paddingTop",
  "paddingRight",
  "paddingBottom",
  "paddingLeft",
  "borderTopWidth",
  "borderRightWidth",
  "borderBottomWidth",
  "borderLeftWidth",
  "fontFamily",
  "fontSize",
  "fontWeight",
  "fontStyle",
  "letterSpacing",
  "lineHeight",
  "tabSize",
  "textTransform",
  "wordSpacing",
] as const;

export type CaretEdges = { first: boolean; last: boolean };

/* a hidden copy of the box, marker at the caret */
function measure(box: HTMLTextAreaElement, caret: number): CaretEdges {
  const style = getComputedStyle(box);
  const mirror = document.createElement("div");
  const marker = document.createElement("span");

  for (const key of COPIED) {
    mirror.style[key] = style[key];
  }

  Object.assign(mirror.style, {
    position: "absolute",
    visibility: "hidden",
    top: "0",
    left: "-9999px",
    whiteSpace: "pre-wrap",
    overflowWrap: "break-word",
    height: "auto",
  });
  mirror.textContent = box.value.slice(0, caret);
  marker.textContent = "​";
  mirror.append(marker, document.createTextNode(box.value.slice(caret)));
  document.body.append(mirror);

  const top = marker.offsetTop - parseFloat(style.paddingTop);
  const line = marker.offsetHeight;
  const content =
    mirror.scrollHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);

  mirror.remove();

  return { first: top < line / 2, last: top + line * 1.5 > content };
}

/* only a collapsed caret sits on an edge */
export function caretEdges(box: HTMLTextAreaElement): CaretEdges {
  const { selectionStart, selectionEnd, value } = box;

  if (selectionStart !== selectionEnd) {
    return { first: false, last: false };
  }

  const firstByText = !value.slice(0, selectionStart).includes("\n");
  const lastByText = !value.slice(selectionStart).includes("\n");

  if (!firstByText && !lastByText) {
    return { first: false, last: false };
  }

  const wrapped = measure(box, selectionStart);

  return { first: firstByText && wrapped.first, last: lastByText && wrapped.last };
}
