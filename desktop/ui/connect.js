const addressField = document.querySelector("#server-address");
const form = document.querySelector("#connect-form");
const formError = document.querySelector("#form-error");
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
