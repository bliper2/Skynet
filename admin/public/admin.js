const el = (id) => document.getElementById(id);
let key = "";
let members = [];
function status(message) {
  el("status").textContent = message;
}
async function request(path, method = "GET", body) {
  const response = await fetch(path, {
    method,
    headers: {
      Authorization: "Bearer " + key,
      "Content-Type": "application/json",
    },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!response.ok)
    throw Error(
      response.status === 401
        ? "The host key was not accepted."
        : "Request failed (" + response.status + ").",
    );
  return response.status === 204 ? null : response.json();
}
function action(label, handler, secondary = false) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = label;
  if (secondary) button.className = "secondary";
  button.onclick = async () => {
    button.disabled = true;
    try {
      await handler();
    } catch (e) {
      status(e.message);
    } finally {
      button.disabled = false;
    }
  };
  return button;
}
function render() {
  const list = el("members");
  list.replaceChildren();
  for (const u of members.filter((u) =>
    u.username.toLowerCase().includes(el("search").value.toLowerCase()),
  )) {
    const row = list.insertRow();
    row.insertCell().textContent = u.username;
    row.insertCell().textContent = u.registered;
    const date = document.createElement("input");
    date.type = "date";
    date.max = new Date().toISOString().slice(0, 10);
    date.value = u.since || u.registered;
    date.setAttribute("aria-label", "Member since for " + u.username);
    row.insertCell().append(date);
    async function change(since) {
      await request("/control/members/" + u.id, "PUT", { since });
      u.since = since;
      date.value = since || u.registered;
      status("Updated " + u.username + ". Reopen the profile to see the date.");
    }
    row.insertCell().append(
      action("Save", () => {
        if (!date.value || !date.reportValidity())
          throw Error("Choose a valid date.");
        return change(date.value);
      }),
      action("Reset", () => change(null), true),
    );
  }
  if (!list.rows.length) {
    const cell = list.insertRow().insertCell();
    cell.colSpan = 4;
    cell.textContent = members.length
      ? "No matching members."
      : "Members appear here after creating an account and choosing a username.";
  }
}
el("unlock").onsubmit = async (event) => {
  event.preventDefault();
  key = el("key").value.trim();
  try {
    members = await request("/control/members");
    el("notice").value = (await request("/skynet/notice")).text;
    render();
    el("key").value = "";
    el("unlock").hidden = true;
    el("controls").hidden = false;
    el("lock").hidden = false;
    status("");
  } catch (e) {
    key = "";
    status(e.message);
  }
};
el("lock").onclick = () => location.reload();
el("search").oninput = render;
el("invite").onclick = async () => {
  el("invite").disabled = true;
  try {
    el("code").textContent = (await request("/control/invite", "POST")).code;
    status("Invite created.");
  } catch (e) {
    status(e.message);
  } finally {
    el("invite").disabled = false;
  }
};
el("notice-form").onsubmit = async (event) => {
  event.preventDefault();
  try {
    await request("/control/notice", "PUT", { text: el("notice").value });
    status("House notice saved.");
  } catch (e) {
    status(e.message);
  }
};
