export type PushSupport = "ready" | "needs-https" | "install-first" | "unsupported";

export type PushPlatform = {
  secure: boolean;
  serviceWorker: boolean;
  pushManager: boolean;
  appleMobile: boolean;
  standalone: boolean;
};

/* iOS only offers push to Home Screen apps */
export function pushSupport(platform: PushPlatform): PushSupport {
  if (!platform.secure) {
    return "needs-https";
  }

  if (platform.appleMobile && !platform.standalone) {
    return "install-first";
  }

  return platform.serviceWorker && platform.pushManager ? "ready" : "unsupported";
}

function isStandalone(): boolean {
  const legacy = "standalone" in navigator && navigator.standalone === true;

  return legacy || window.matchMedia("(display-mode: standalone)").matches;
}

/* iPadOS reports itself as a Mac */
function isAppleMobile(): boolean {
  const touchMac = navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1;

  return /iPhone|iPad|iPod/.test(navigator.userAgent) || touchMac;
}

export function browserPushSupport(): PushSupport {
  return pushSupport({
    secure: window.isSecureContext,
    serviceWorker: "serviceWorker" in navigator,
    pushManager: "PushManager" in window,
    appleMobile: isAppleMobile(),
    standalone: isStandalone(),
  });
}
