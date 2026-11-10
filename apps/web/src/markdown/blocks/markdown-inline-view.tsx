import type { MouseEvent, ReactElement, ReactNode } from "react";

import { useFlag } from "../rich/rich-flag-store.ts";
import { selectConversation } from "../../conversations/use-selected-conversation.ts";

import { FilePathLink, InlineCode, WithoutFileLinks } from "../../file-links/linked-text.tsx";
import { previewTarget } from "../../preview/preview-address.ts";
import { linkInPaneFlag, opensInPane } from "../../preview/prefs/preview-flags.ts";
import { usePreviewOpener } from "../../preview/preview-opener.ts";
import { chatLinkId } from "../parse/chat-link/markdown-chat-link.ts";
import { safeLinkHref, safeWebHref } from "../parse/markdown-href.ts";
import type { MdInline } from "../parse/markdown-tree.ts";
import { FootnoteRef } from "../rich/rich-footnotes-view.tsx";
import {
  LazyDataImage,
  LazyLocalImage,
  LazyMathInline,
  LazyRemoteImage,
} from "../rich/rich-lazy-views.tsx";

function ExternalLink(props: { href: string; children: ReactNode }): ReactElement {
  const open = usePreviewOpener();
  const target = open === null ? null : previewTarget(props.href);
  const inPane = useFlag(linkInPaneFlag);

  return (
    <>
      <a
        className="md-link"
        href={props.href}
        target="_blank"
        rel="noopener noreferrer"
        onClick={(event) => {
          if (open !== null && target !== null && opensInPane(inPane, event)) {
            event.preventDefault();
            open(target);
          }
        }}
      >
        {props.children}
      </a>
      {open !== null && target !== null && (
        <button type="button" className="button small md-preview-open" onClick={() => open(target)}>
          Open preview
        </button>
      )}
    </>
  );
}

function ChatLink(props: { id: string; children: ReactNode }): ReactElement {
  function onClick(event: MouseEvent): void {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey) {
      return;
    }

    event.preventDefault();
    selectConversation(props.id);
  }

  return (
    <a className="md-link" href={`?c=${props.id}`} onClick={onClick}>
      {props.children}
    </a>
  );
}

/* http and unknown images are only linked */
function ImageLink(props: { href: string | null; alt: string }): ReactElement {
  const label = `Image: ${props.alt || "untitled"}`;
  const href = safeWebHref(props.href);

  if (href === null) {
    return <span className="md-image">{label}</span>;
  }

  return (
    <ExternalLink href={href}>
      <span className="md-image">{label}</span>
    </ExternalLink>
  );
}

function InlineNode(props: { node: MdInline }): ReactNode {
  const { node } = props;

  switch (node.kind) {
    case "text": {
      return node.text;
    }
    case "emphasis": {
      return (
        <em>
          <Inlines nodes={node.children} />
        </em>
      );
    }
    case "strong": {
      return (
        <strong>
          <Inlines nodes={node.children} />
        </strong>
      );
    }
    case "delete": {
      return (
        <del>
          <Inlines nodes={node.children} />
        </del>
      );
    }
    case "inline_code": {
      return <InlineCode text={node.text} />;
    }
    case "link": {
      const chat = chatLinkId(node.href, window.location.href);
      const href = safeLinkHref(node.href);
      const children = (
        <WithoutFileLinks>
          <Inlines nodes={node.children} />
        </WithoutFileLinks>
      );

      if (chat !== null) {
        return <ChatLink id={chat}>{children}</ChatLink>;
      }

      if (href === null) {
        return <FilePathLink href={node.href}>{children}</FilePathLink>;
      }

      return <ExternalLink href={href}>{children}</ExternalLink>;
    }
    case "image": {
      if (node.href !== null && node.href.startsWith("https:")) {
        return <LazyRemoteImage href={node.href} alt={node.alt} />;
      }

      return <ImageLink href={node.href} alt={node.alt} />;
    }
    case "break": {
      return <br />;
    }
    case "html_tag": {
      const Tag = node.tag;

      return (
        <Tag>
          <Inlines nodes={node.children} />
        </Tag>
      );
    }
    case "footnote_ref": {
      return <FootnoteRef number={node.number} />;
    }
    case "math": {
      return <LazyMathInline tex={node.tex} display={node.display} />;
    }
    case "local_image": {
      return <LazyLocalImage path={node.path} alt={node.alt} />;
    }
    case "data_image": {
      return <LazyDataImage href={node.href} alt={node.alt} />;
    }
  }
}

export function Inlines(props: { nodes: readonly MdInline[] }): ReactElement {
  return (
    <>
      {props.nodes.map((node, index) => (
        <InlineNode key={index} node={node} />
      ))}
    </>
  );
}
