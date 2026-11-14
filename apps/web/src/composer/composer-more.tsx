import { useRef, useState, type ReactElement } from "react";

import { useImagesAsFiles } from "../attachments/images-choice/images-as-files-choice.ts";
import { useWindowCapture } from "../attachments/use-window-capture.ts";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import type { SteerMode } from "../steer/steer-gate.ts";
import { withMenuIcons } from "../art/menu-icons.tsx";
import { Menu } from "../ui/menu.tsx";
import { Tooltip } from "../ui/tooltip.tsx";
import { DotsIcon } from "../art/icon.tsx";
import { planToggle } from "../controls/plan-toggle.ts";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { composerMoreItems } from "./composer-more-items.ts";
import { StashMenu } from "./stash/stash-menu.tsx";
import type { ComposerStash } from "./stash/use-composer-stash.ts";
import type { ComposerText } from "./use-composer-text.ts";

export function ComposerMore(props: {
  envKey: string;
  envLabel: string;
  conversationId: string;
  draft: ComposerText;
  stash: ComposerStash;
  steerMode: SteerMode | null;
  plan: ChatSetting | null;
  recall: (() => void) | null;
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement {
  const { stash, draft } = props;
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const flip = useShortcutHint("composer.flip")?.cap ?? null;
  const capture = useWindowCapture(props.onFiles, props.onNotice, {
    envKey: props.envKey,
    conversationId: props.conversationId,
  });
  const [asFiles, setAsFiles] = useImagesAsFiles(props.conversationId);
  const items = composerMoreItems({
    envLabel: props.envLabel,
    recall: props.recall,
    steerMode: props.steerMode,
    plan: props.plan === null ? null : planToggle(props.plan),
    flip,
    capture,
    imagesAsFiles: { on: asFiles, set: setAsFiles },
    openStash: () => {
      stash.stash.refresh();
      stash.setOpen(true);
    },
  });

  return (
    <>
      <Tooltip label="More: queue or steer, drafts, screenshot, image sending">
        <button
          ref={trigger}
          type="button"
          className="composer-quiet"
          aria-label="More composer options"
          aria-haspopup="menu"
          aria-expanded={open}
          onClick={() => setOpen(true)}
        >
          <DotsIcon size={16} />
        </button>
      </Tooltip>
      {open && (
        <Menu
          label="More composer options"
          items={withMenuIcons(items)}
          anchor={trigger}
          align="start"
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              trigger.current?.focus();
            }
          }}
        />
      )}
      <StashMenu
        anchor={trigger}
        stash={stash.stash}
        draft={draft.text}
        open={stash.open}
        onOpen={stash.setOpen}
        onSave={stash.save}
        onRestore={stash.restore}
      />
    </>
  );
}
