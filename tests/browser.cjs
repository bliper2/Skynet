// Run after smoke.py --browser-fixture. Dependencies are in tests/package.json.
const { chromium } = require("playwright-core");
const { build } = require("esbuild");
const fs = require("node:fs");
const data = JSON.parse(fs.readFileSync("runtime/check-browser.json"));
const host = new URL(data.base).hostname;

(async () => {
  const sdk = await build({
    entryPoints: [require.resolve("livekit-client")],
    bundle: true,
    platform: "browser",
    format: "iife",
    globalName: "LiveKit",
    write: false,
  });
  const browser = await chromium.launch({
    executablePath: process.env.SKYNET_BROWSER,
    args: [
      "--use-fake-ui-for-media-stream",
      "--use-fake-device-for-media-stream",
      "--autoplay-policy=no-user-gesture-required",
    ],
  });
  try {
    const pages = await Promise.all(
      data.users.map(async (user) => {
        const ctx = await browser.newContext({
          ignoreHTTPSErrors: true,
          permissions: ["microphone", "camera"],
          serviceWorkers: "block",
        });
        await ctx.route("**/*", (route) => {
          const url = new URL(route.request().url());
          return ["data:", "blob:"].includes(url.protocol) ||
            url.hostname === host
            ? route.continue()
            : route.abort();
        });
        const page = await ctx.newPage();
        await page.addInitScript(() => {
          window.mediaPeers = [];
          const Peer = window.RTCPeerConnection;
          window.RTCPeerConnection = class extends Peer {
            constructor(...args) {
              super(...args);
              window.mediaPeers.push(this);
            }
          };
        });
        await page.goto(data.base + "/login/auth");
        await page.locator("input[type=email]").fill(user.email);
        await page.locator("input[type=password]").fill(user.password);
        await page.getByRole("button", { name: "Log in", exact: true }).click();
        await page.waitForURL((url) => !url.pathname.startsWith("/login/"), {
          timeout: 25000,
        });
        await page
          .getByText("Create a group or server", { exact: true })
          .waitFor();
        await page.goto(
          data.base + "/server/" + data.server + "/channel/" + data.channel,
        );
        await page
          .getByText("Movie night at nine?", { exact: true })
          .first()
          .waitFor({ timeout: 25000 });
        return page;
      }),
    );
    const msg = "On the home network " + Date.now();
    const editor = pages[0].locator("[contenteditable=true]").last();
    await editor.fill(msg);
    await editor.press("Enter");
    await pages[1]
      .getByText(msg, { exact: true })
      .first()
      .waitFor({ timeout: 12000 });
    console.log(
      "Passed: two browser sign-ins, visible history and live message delivery with external HTTP blocked.",
    );
    await pages[0].getByText("gif", { exact: true }).last().click();
    await pages[0].getByRole("button", { name: "Send party GIF" }).click();
    await pages[1].getByAltText("party GIF").last().waitFor();
    const admin = await browser.newPage();
    await admin.goto("http://127.0.0.1:8477/");
    await admin
      .getByLabel("Host key")
      .fill(fs.readFileSync("runtime/admin.env", "utf8").trim().split("=")[1]);
    await admin.getByRole("button", { name: "Unlock", exact: true }).click();
    const user = await pages[1].evaluate(
      async ({ id, token }) => {
        const r = await fetch("/api/users/" + id, {
          headers: { "x-session-token": token },
        });
        return (await r.json()).username;
      },
      { id: data.users[0].id, token: data.users[1].token },
    );
    await admin.getByLabel("Find a member").fill(user);
    const row = admin.locator("tbody tr").filter({ hasText: user });
    await row.getByLabel("Member since for " + user).fill("2015-05-16");
    await row.getByRole("button", { name: "Save", exact: true }).click();
    await admin
      .getByRole("status")
      .filter({ hasText: "Updated" })
      .first()
      .waitFor();
    await pages[1].getByText(user, { exact: true }).first().click();
    await pages[1].getByText(/2015/).first().waitFor({ timeout: 10000 });
    await row.getByRole("button", { name: "Reset" }).click();
    await admin.waitForFunction(
      () => document.querySelector("tbody input").value !== "2015-05-16",
    );
    await admin.close();
    console.log(
      "Passed: local GIF delivery and a 2015 profile date set and reset from the host admin UI.",
    );
    await Promise.all(
      pages.map(async (page) => {
        await page.goto(
          data.base + "/server/" + data.server + "/channel/" + data.voice,
        );
        await page
          .getByText("Join the voice channel", { exact: true })
          .first()
          .click();
        await page.waitForFunction(
          async () => {
            for (const peer of window.mediaPeers) {
              const stats = await peer.getStats();
              if (
                [...stats.values()].some(
                  (s) =>
                    s.type === "inbound-rtp" &&
                    s.kind === "audio" &&
                    s.bytesReceived > 0,
                )
              )
                return true;
            }
            return false;
          },
          null,
          { timeout: 25000 },
        );
      }),
    );
    console.log(
      "Passed: both clients joined Lounge using the voice-channel UI and received audio.",
    );
    await Promise.all(
      pages.map(async (page, i) => {
        await page.goto(data.base + "/welcome/");
        await page.addScriptTag({ content: sdk.outputFiles[0].text });
        await page.evaluate(
          async ({ id, token }) => {
            const response = await fetch("/api/channels/" + id + "/join_call", {
              method: "POST",
              headers: {
                "Content-Type": "application/json",
                "x-session-token": token,
              },
              body: JSON.stringify({
                node: "worldwide",
                force_disconnect: true,
              }),
            });
            if (!response.ok)
              throw Error("Voice token request returned " + response.status);
            const call = await response.json();
            window.room = new LiveKit.Room();
            await room.connect(call.url, call.token);
            await room.localParticipant.setMicrophoneEnabled(true);
            await room.localParticipant.setCameraEnabled(true);
          },
          { id: data.voice, token: data.users[i].token },
        );
      }),
    );
    for (const page of pages) {
      await page.waitForFunction(
        async () => {
          for (const peer of room.remoteParticipants.values()) {
            const received = new Set();
            for (const pub of peer.trackPublications.values()) {
              const stats = await pub.track?.getRTCStatsReport();
              stats?.forEach((report) => {
                if (report.type === "inbound-rtp" && report.bytesReceived > 0)
                  received.add(report.kind);
              });
            }
            if (received.has("audio") && received.has("video")) return true;
          }
          return false;
        },
        null,
        { timeout: 25000 },
      );
    }
    console.log(
      "Passed: bidirectional audio and video RTP received in isolated browser contexts using simulated devices.",
    );
  } finally {
    await browser.close();
  }
})().catch((error) => {
  console.error(error.message.replace(/eyJ[\w.-]+/g, "[redacted]"));
  process.exitCode = 1;
});
