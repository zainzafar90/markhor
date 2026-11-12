import { SHELL_KEY } from "./offline-fetch-rule.ts";

export type Precache = { cache: string; build: string; paths: readonly string[]; origin: string };

/* written last: its presence means complete */
export const COMPLETE_KEY = "/__markhor-complete";

function isAsset(path: string): boolean {
  return path.startsWith("/assets/");
}

function isHtml(response: Response): boolean {
  return response.headers.get("content-type")?.startsWith("text/html") ?? false;
}

function shellMarker(build: string): string {
  return `<meta name="markhor-build" content="${build}" />`;
}

/* hashed names: same url, same bytes */
async function reuseOlder(cache: Cache, path: string): Promise<boolean> {
  if (!isAsset(path)) {
    return false;
  }

  const older = await caches.match(path, { ignoreVary: true });

  if (older === undefined || isHtml(older)) {
    return false;
  }

  await cache.put(path, older);
  return true;
}

/* a 200 may be the SPA fallback */
async function checkBody(path: string, response: Response, build: string): Promise<void> {
  if (path !== SHELL_KEY && isHtml(response)) {
    throw new Error(`precache ${path} answered html`);
  }

  if (path === SHELL_KEY && !(await response.clone().text()).includes(shellMarker(build))) {
    throw new Error(`precache ${path} belongs to another build`);
  }
}

async function download(cache: Cache, job: Precache, path: string): Promise<void> {
  const response = await fetch(new Request(new URL(path, job.origin), { cache: "no-cache" }));

  if (!response.ok) {
    throw new Error(`precache ${path} answered ${response.status}`);
  }

  await checkBody(path, response, job.build);
  await cache.put(path, response);
}

async function drain(cache: Cache, job: Precache, queue: string[]): Promise<void> {
  for (let path = queue.shift(); path !== undefined; path = queue.shift()) {
    try {
      await download(cache, job, path);
    } catch (error) {
      queue.length = 0;
      throw error;
    }
  }
}

/* any failed file fails the install */
export async function precache(job: Precache): Promise<void> {
  const cache = await caches.open(job.cache);
  const reused = await Promise.all(job.paths.map((path) => reuseOlder(cache, path)));
  const queue = job.paths.filter((_path, index) => !reused[index]);

  /* two lanes leave sockets free for the page */
  await Promise.all([drain(cache, job, queue), drain(cache, job, queue)]);
  await cache.put(COMPLETE_KEY, new Response(job.build));

  if (!(await caches.has(job.cache))) {
    throw new Error(`precache ${job.cache} no longer exists`);
  }
}
