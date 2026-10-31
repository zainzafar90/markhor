export type CopyResult =
  | { kind: "copied" }
  | { kind: "selected" }
  | { kind: "failed"; message: string };

export type CopyEnvironment = {
  secure: boolean;
  writeText: ((text: string) => Promise<void>) | null;
  selectText(): boolean;
};

/* no secure context: select so the user copies */
export async function copyCode(text: string, env: CopyEnvironment): Promise<CopyResult> {
  if (env.secure && env.writeText) {
    try {
      await env.writeText(text);

      return { kind: "copied" };
    } catch {
      /* permission denied: fall through to selecting */
    }
  }

  if (env.selectText()) {
    return { kind: "selected" };
  }

  return { kind: "failed", message: "Copy is not available here" };
}

export function copyLabel(result: CopyResult | null): string {
  switch (result?.kind) {
    case "copied": {
      return "Copied";
    }
    case "selected": {
      return "Selected: copy it now";
    }
    case "failed": {
      return result.message;
    }
    default: {
      return "Copy";
    }
  }
}
