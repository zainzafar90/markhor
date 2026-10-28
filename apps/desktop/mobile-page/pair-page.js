/* bundled pair page; text only, never innerHTML */
const invoke = (cmd, args) => window.__TAURI_INTERNALS__.invoke(cmd, args);
const byId = (id) => document.getElementById(id);

byId("pair").addEventListener("submit", async (event) => {
  event.preventDefault();
  byId("error").textContent = "";

  try {
    await invoke("mobile_pair", { link: byId("link").value });
  } catch (error) {
    byId("error").textContent = String(error);
  }
});
