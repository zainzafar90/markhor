/* service worker entry; built to /push-worker.js */

import { isOfflineScope, listenOffline } from "../offline/offline-cache-worker.ts";
import {
  chatPath,
  clickedChat,
  clickedView,
  openInWindow,
  openScheduleInWindow,
  pickWindow,
  schedulePath,
} from "./push-click-route.ts";
import { FALLBACK_NOTICE, readPushNotice } from "./push-notice-read.ts";

/* DOM lib lacks worker types; guards instead */
type Waitable = Event & { waitUntil(promise: Promise<unknown>): void };
type PushLike = Waitable & { data: { json(): unknown } | null };
type ClickLike = Waitable & { notification: Notification };
type WorkerWindow = {
  focused: boolean;
  visibilityState: string;
  focus(): Promise<unknown>;
  postMessage(message: unknown, transfer: Transferable[]): void;
  navigate(url: string): Promise<unknown>;
};
type WorkerScope = {
  registration: ServiceWorkerRegistration;
  clients: {
    claim(): Promise<void>;
    matchAll(options: { type: "window"; includeUncontrolled: boolean }): Promise<WorkerWindow[]>;
    openWindow(url: string): Promise<unknown>;
  };
  addEventListener(type: string, listener: (event: Event) => void): void;
};

function isWorkerScope(scope: unknown): scope is WorkerScope {
  return (
    typeof scope === "object" && scope !== null && "registration" in scope && "clients" in scope
  );
}

function isWaitable(event: Event): event is Waitable {
  return "waitUntil" in event;
}

function isPush(event: Event): event is PushLike {
  return isWaitable(event) && "data" in event;
}

function isClick(event: Event): event is ClickLike {
  return isWaitable(event) && "notification" in event;
}

function payload(event: PushLike): unknown {
  try {
    return event.data?.json() ?? null;
  } catch {
    return null;
  }
}

async function openSchedule(scope: WorkerScope): Promise<void> {
  const path = schedulePath(globalThis.location.origin);
  const windows = await scope.clients.matchAll({ type: "window", includeUncontrolled: true });
  const target = pickWindow(windows);

  if (target === null) {
    await scope.clients.openWindow(path);
    return;
  }

  try {
    await openScheduleInWindow(target, path);
  } catch (error) {
    console.error("markhor: notification click could not reach a window", error);
    await scope.clients.openWindow(path);
  }
}

async function openChat(scope: WorkerScope, conversationId: string | null): Promise<void> {
  const windows = await scope.clients.matchAll({ type: "window", includeUncontrolled: true });
  const target = pickWindow(windows);

  if (target === null) {
    await scope.clients.openWindow(chatPath(conversationId));
    return;
  }

  try {
    await openInWindow(target, conversationId);
  } catch (error) {
    console.error("markhor: notification click could not reach a window", error);
    await scope.clients.openWindow(chatPath(conversationId));
  }
}

function listen(scope: WorkerScope): void {
  scope.addEventListener("activate", (event) => {
    if (isWaitable(event)) {
      event.waitUntil(scope.clients.claim());
    }
  });

  scope.addEventListener("push", (event) => {
    if (!isPush(event)) {
      return;
    }

    const notice = readPushNotice(payload(event)) ?? FALLBACK_NOTICE;
    const options: NotificationOptions & { renotify: boolean } = {
      body: notice.body,
      tag: notice.tag,
      renotify: true,
      icon: "/icon-192.png",
      data: { conversationId: notice.conversationId, opens: notice.opens },
    };

    event.waitUntil(scope.registration.showNotification(notice.title, options));
  });

  scope.addEventListener("notificationclick", (event) => {
    if (!isClick(event)) {
      return;
    }

    event.notification.close();
    const data = event.notification.data;

    event.waitUntil(
      clickedView(data) === "schedule" ? openSchedule(scope) : openChat(scope, clickedChat(data)),
    );
  });
}

const scope: unknown = globalThis;

if (isOfflineScope(scope)) {
  listenOffline(scope);
}

if (isWorkerScope(scope)) {
  listen(scope);
} else {
  console.error("markhor: push worker loaded outside a service worker");
}
