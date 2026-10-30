import { useRef, useState, type ReactElement } from "react";

import { useWindowCapture } from "../attachments/use-window-capture.ts";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import type { SteerMode } from "../steer/steer-gate.ts";
import { Menu } from "../ui/menu.tsx";
import { DotsIcon } from "../art/icon.tsx";
import { composerMoreItems, type ModeChoice } from "./composer-more-items.ts";
import { StashMenu } from "./stash/stash-menu.tsx";
import type { ComposerStash } from "./stash/use-composer-stash.ts";
import type { ComposerText } from "./use-composer-text.ts";

/* desktop: one flat menu for what the bar leaves out */
export function ComposerMore(props: {
  envLabel: string;
  draft: ComposerText;
  stash: ComposerStash;
  plan: ChatSetting | null;
  modeChoice: ModeChoice | null;
  steerMode: SteerMode | null;
  recall: (() => void) | null;
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement {
  const { stash, draft } = props;
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const flip = useShortcutHint("composer.flip")?.cap ?? null;
  const capture = useWindowCapture(props.onFiles, props.onNotice);
  const items = composerMoreItems({
    envLabel: props.envLabel,
    plan: props.plan,
    modeChoice: props.modeChoice,
    recall: props.recall,
    steerMode: props.steerMode,
    flip,
    capture,
    openStash: () => {
      stash.stash.refresh();
      stash.setOpen(true);
    },
  });

  return (
    <>
      <button
        ref={trigger}
        type="button"
        className="composer-quiet"
        aria-label="More composer options"
        aria-haspopup="menu"
        aria-expanded={open}
        title="Permissions, plan mode, queue or steer, drafts, screenshot"
        onClick={() => setOpen(true)}
      >
        <DotsIcon size={16} />
      </button>
      {open && (
        <Menu
          label="More composer options"
          items={items}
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
