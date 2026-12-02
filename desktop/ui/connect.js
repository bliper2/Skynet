const addressField = document.querySelector("#server-address");
const form = document.querySelector("#connect-form");
const formError = document.querySelector("#form-error");
const updatePanel = document.querySelector("#update-panel");
const updateTitle = document.querySelector("#update-title");
const updateDescription = document.querySelector("#update-description");
const updateAction = document.querySelector("#update-action");
let savedAddress;
try {
  savedAddress = localStorage.getItem("skynet.client.server");
} catch {
  // The address can still be entered manually when storage is unavailable.
}

if (savedAddress) addressField.value = savedAddress;

form.addEventListener("submit", (event) => {
  event.preventDefault();
  formError.hidden = true;

  let address = addressField.value.trim();
  if (!address) {
    showError("Enter the HTTPS address from the host PC.");
    addressField.focus();
    return;
  }

  if (!/^[a-z][a-z\d+.-]*:\/\//i.test(address)) {
    address = `https://${address}`;
  }

  let server;
  try {
    server = new URL(address);
  } catch {
    showError("That server address does not look right. Check it with the host.");
    addressField.focus();
    return;
  }

  if (
    server.protocol !== "https:" ||
    server.username ||
    server.password ||
    server.search ||
    server.hash
  ) {
    showError("Use the host’s HTTPS address, without a username or query string.");
    addressField.focus();
    return;
  }

  if (!isHomeNetworkAddress(server.hostname)) {
    showError("Use a private home-network IP address or a .local server name.");
    addressField.focus();
    return;
  }

  const chatAddress = new URL("/", server.origin);
  try {
    localStorage.setItem("skynet.client.server", server.origin);
  } catch {
    // Connection still works if this device blocks local storage.
  }
  window.location.assign(chatAddress.href);
});

function isHomeNetworkAddress(hostname) {
  const parts = hostname.split(".").map(Number);
  if (
    parts.length === 4 &&
    parts.every((part) => Number.isInteger(part) && part >= 0 && part <= 255)
  ) {
    return (
      parts[0] === 10 ||
      (parts[0] === 172 && parts[1] >= 16 && parts[1] <= 31) ||
      (parts[0] === 192 && parts[1] === 168)
    );
  }

  return hostname.toLowerCase().endsWith(".local");
}

function showError(message) {
  formError.textContent = message;
  formError.hidden = false;
}

checkForClientUpdate();

async function checkForClientUpdate() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  try {
    const client = await invoke("client_info");
    const response = await fetch(
      "https://api.github.com/repos/bliper2/Skynet/releases/latest",
      { cache: "no-store", headers: { Accept: "application/vnd.github+json" } },
    );
    if (!response.ok) return;

    const release = await response.json();
    const versionMatch = String(release.name ?? "").match(/\bv?(\d+\.\d+\.\d+)\b/i);
    const newest = versionMatch?.[1] ?? "";
    if (!isNewerVersion(newest, client.version)) return;

    let action;
    if (client.platform === "android") {
      updateTitle.textContent = `Skynet ${newest} is ready`;
      updateDescription.textContent = "Download the signed Android update, then confirm the install in Android.";
      updateAction.textContent = "Download Android update ↗";
      action = () => invoke("open_android_update");
    } else if (client.portable) {
      updateTitle.textContent = `Skynet ${newest} is ready`;
      updateDescription.textContent = "Download the new portable ZIP and replace the files in this folder.";
      updateAction.textContent = "Download portable ZIP ↗";
      action = () => invoke("open_portable_download");
    } else {
      const available = await invoke("check_for_update");
      if (!available) return;
      updateTitle.textContent = `Skynet ${available} is ready`;
      updateDescription.textContent = "Install the verified update now. Skynet will close and reopen when it finishes.";
      updateAction.textContent = "Install update ↗";
      action = () => invoke("install_update");
    }

    updateAction.addEventListener("click", async () => {
      updateAction.disabled = true;
      updateDescription.textContent = "Opening the update…";
      try {
        await action();
      } catch (error) {
        updateDescription.textContent = `Update did not start: ${String(error)}`;
        updateAction.disabled = false;
      }
    }, { once: true });
    updatePanel.hidden = false;
  } catch {
    // Keep the connection screen usable if GitHub is unavailable.
  }
}

function isNewerVersion(candidate, current) {
  const toParts = (version) => version.split(".").map((part) => Number.parseInt(part, 10));
  const newer = toParts(candidate);
  const installed = toParts(current);
  if (newer.length !== 3 || installed.length !== 3 || [...newer, ...installed].some(Number.isNaN)) return false;
  for (let index = 0; index < 3; index += 1) {
    if (newer[index] !== installed[index]) return newer[index] > installed[index];
  }
  return false;
}
