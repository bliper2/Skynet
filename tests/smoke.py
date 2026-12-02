"""Exercise two users on the disposable skynet-check stack. Run from the project root."""
import json
import os
from pathlib import Path
import secrets
import ssl
import subprocess
import sys
import urllib.error
import urllib.request

env = {**os.environ, "COMPOSE_PROJECT_NAME": "skynet-check"}
ip = Path("runtime/host.env").read_text().strip().split("=")[1]
base = f"https://{ip}:8443"
compose = ["docker", "compose", "-p", "skynet-check", "--env-file", "runtime/secrets.env",
           "--env-file", "runtime/host.env"]
binding = subprocess.check_output([*compose, "port", "caddy", "8443"], text=True).strip()
assert binding == f"{ip}:8443", "Start the isolated QA stack first."
subprocess.run([*compose, "cp", "caddy:/data/caddy/pki/authorities/local/root.crt",
                "runtime/check-ca.crt"], check=True)
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}),
    urllib.request.HTTPSHandler(context=ssl.create_default_context(cafile="runtime/check-ca.crt")))

def call(method, path, data=None, token=None):
    headers = {"Content-Type": "application/json"}
    if token:
        headers["x-session-token"] = token
    req = urllib.request.Request(base + "/api" + path, headers=headers, method=method,
                                 data=None if data is None else json.dumps(data).encode())
    try:
        with opener.open(req, timeout=20) as response:
            return json.loads(response.read() or b"null")
    except urllib.error.HTTPError as err:
        raise RuntimeError(f"{method} {path}: {err.code} {err.read()[:250]!r}") from err

def account(label):
    code = subprocess.check_output(["cargo", "run", "--locked", "--quiet", "--", "invite"],
                                   text=True, env=env).strip()
    suffix = secrets.token_hex(4)
    email = f"{label.lower()}.{suffix}@example.org"
    password = secrets.token_urlsafe(24)
    call("POST", "/auth/account/create", {"email": email, "password": password, "invite": code})
    token = call("POST", "/auth/session/login", {"email": email, "password": password,
                                                 "friendly_name": "Skynet test"})["token"]
    user = call("POST", "/onboard/complete", {"username": label + suffix}, token)
    return {"email": email, "password": password, "token": token, "id": user["_id"]}

cfg = call("GET", "")
assert cfg["features"]["invite_only"] and cfg["features"]["livekit"]["enabled"]
assert cfg["features"]["limits"]["new_user"] == cfg["features"]["limits"]["default"]
a, b = account("Orion"), account("Lyra")
first, second = a["token"], b["token"]
server = call("POST", "/servers/create", {"name": "Family room"}, first)
sid, text_id = server["server"]["_id"], server["channels"][0]["_id"]
invite = call("POST", f"/channels/{text_id}/invites", {}, first)
call("POST", "/invites/" + invite["_id"], token=second)
msg = call("POST", f"/channels/{text_id}/messages", {"content": "Movie night at eight?"}, first)
history = call("GET", f"/channels/{text_id}/messages", token=second)
assert any(m["_id"] == msg["_id"] for m in history)
call("PATCH", f"/channels/{text_id}/messages/{msg['_id']}", {"content": "Movie night at nine?"}, first)
assert call("GET", f"/channels/{text_id}/messages/{msg['_id']}", token=second)["content"].endswith("nine?")
call("POST", f"/channels/{text_id}/messages", {"content": "I’ll bring the popcorn."}, second)
call("PUT", "/users/" + b["id"] + "/friend", token=first)
call("PUT", "/users/" + a["id"] + "/friend", token=second)
dm = call("GET", "/users/" + b["id"] + "/dm", token=first)
sent = call("POST", f"/channels/{dm['_id']}/messages", {"content": "Private test"}, first)
assert call("GET", f"/channels/{dm['_id']}/messages/{sent['_id']}", token=second)["content"] == "Private test"
voice = call("POST", f"/servers/{sid}/channels", {"name": "Lounge", "type": "Voice"}, first)
payload = secrets.token_bytes(21 * 1024 * 1024)
boundary = secrets.token_hex(16)
form = (f'--{boundary}\r\nContent-Disposition: form-data; name="file"; filename="party.bin"\r\n'
        'Content-Type: application/octet-stream\r\n\r\n').encode() + payload + f'\r\n--{boundary}--\r\n'.encode()
upload = urllib.request.Request(base + "/autumn/attachments", method="POST", data=form,
    headers={"x-session-token":first, "Content-Type":f"multipart/form-data; boundary={boundary}"})
with opener.open(upload, timeout=60) as response:
    file_id = json.load(response)["id"]
shared = call("POST", f"/channels/{text_id}/messages", {"attachments":[file_id]}, first)
received = call("GET", f"/channels/{text_id}/messages/{shared['_id']}", token=second)
assert received["attachments"][0]["_id"] == file_id
with opener.open(base + f"/autumn/attachments/{file_id}/party.bin", timeout=30) as response:
    assert response.read() == payload
calls = [call("POST", f"/channels/{voice['_id']}/join_call", {"node":"worldwide"}, t)
         for t in (first, second)]
assert all(c["url"] == f"wss://{ip}:8443/livekit" for c in calls)
if "--browser-fixture" in sys.argv:
    # This file stays outside Git, and contains credentials only for the test stack.
    Path("runtime/check-browser.json").write_text(json.dumps(
        {"base":base,"users":[a,b],"server":sid,"channel":text_id,"voice":voice["_id"]}))
print("Passed: account registration, two logins, server invite, shared history, edit, DM, 21 MiB upload/download, and two voice tokens.")
