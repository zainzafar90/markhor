/* no-server page; text only, never innerHTML */
const invoke = (cmd, args) => window.__TAURI_INTERNALS__.invoke(cmd, args);
const byId = (id) => document.getElementById(id);

const PROBE_TEXT = {
  unreachable: "does not answer",
  other_service: "answers, but it is not Markhor (another app holds this port)",
  markhor: "answers",
};

function portOf(bind) {
  return Number(bind.split(":").pop());
}

function renderTried(tried) {
  const list = byId("tried");

  list.replaceChildren(
    ...tried.map((item) => {
      const row = document.createElement("li");
      const name = document.createElement("strong");

      name.textContent = item.name;
      row.append(name, ` ${item.origin} ${PROBE_TEXT[item.probe] ?? item.probe}`);
      return row;
    }),
  );
  list.hidden = tried.length === 0;
}

function noServerDetail(state) {
  if (state.launchd_installed) {
    return "The Markhor launchd agent (local.markhor, or the older local.zenro) is installed but not answering. launchd restarts it on its own; see ~/Library/Logs/markhor/markhor.log.";
  }

  if (state.can_start) {
    return "Start Markhor on this Mac, or connect to a server you already run.";
  }

  return "Connect to a server, install the launchd agent (docs/mac.md), or allow this app to start Markhor (local_server.allowed in Settings, ⌘,).";
}

function render(state) {
  const title = byId("title");
  const detail = byId("detail");
  const startRow = byId("start-row");

  byId("tried").hidden = true;
  startRow.hidden = true;
  byId("retry").textContent = state.phase === "add_server" ? "Back" : "Retry";

  switch (state.phase) {
    case "no_server": {
      const port = portOf(state.bind);
      const taken = state.tried.some(
        (item) => item.probe === "other_service" && portOf(item.origin) === port,
      );
      const portInput = byId("port");

      title.textContent = "No Markhor server answered";
      detail.textContent = noServerDetail(state);
      renderTried(state.tried);
      startRow.hidden = !state.can_start;
      portInput.hidden = !taken;
      portInput.value = taken ? String(port + 1) : "";
      byId("start").textContent = taken ? `Port ${port} is taken. Start on port` : "Start Markhor here";
      break;
    }
    case "starting":
      title.textContent = "Starting Markhor…";
      detail.textContent = "";
      break;
    case "add_server":
      title.textContent = "Add a server";
      detail.textContent =
        "Paste its address or a pairing link. Back returns to the server you were using.";
      break;
    case "failed":
      title.textContent = "Markhor could not connect";
      detail.textContent = state.message;
      break;
    default:
      title.textContent = "Looking for your Markhor server…";
      detail.textContent = "";
  }
}

/* retries only while this page is open */
let retryDelay = 1000;
let retryTimer = null;

function scheduleRetry(state) {
  clearTimeout(retryTimer);

  if (state.phase !== "no_server") {
    retryDelay = 1000;
    return;
  }

  byId("detail").append(` Retrying in ${retryDelay / 1000} s.`);
  retryTimer = setTimeout(() => void invoke("local_retry"), retryDelay);
  retryDelay = Math.min(retryDelay * 2, 10_000);
}

async function refresh() {
  try {
    const state = await invoke("local_state");

    render(state);
    scheduleRetry(state);
  } catch (error) {
    byId("error").textContent = String(error);
  }
}

byId("retry").addEventListener("click", () => {
  byId("error").textContent = "";
  void invoke("local_retry");
});

byId("start").addEventListener("click", () => {
  const portInput = byId("port");
  const port = portInput.hidden ? null : Number(portInput.value);

  if (port !== null && !(Number.isInteger(port) && port > 0 && port < 65536)) {
    byId("error").textContent = "Pick a port between 1 and 65535.";
    return;
  }

  void invoke("local_start", { port });
});

byId("connect").addEventListener("submit", async (event) => {
  event.preventDefault();
  byId("error").textContent = "";

  try {
    const name = byId("name").value.trim();

    await invoke("local_connect", { address: byId("address").value, name: name || null });
  } catch (error) {
    byId("error").textContent = String(error);
  }
});

window.markhorLocal = { refresh };
void refresh();
