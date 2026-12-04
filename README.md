<p align="center">
  <img src="branding/skynet-logo.png" alt="Skynet logo" width="480" />
</p>

# Skynet

Skynet is a free, invite-only family chat app that runs on a Windows PC. Everyone connects with a browser or client app on the same Wi-Fi or wired network, or through a private Tailscale tailnet. The chat engine and host tools are Rust. The browser interface is adapted from Stoat for Web, with its real channel layout, controls, animations, and messaging code.

[Install guide](docs/INSTALLATION.md) · [Latest downloads](https://github.com/bliper2/Skynet/releases/latest) · [Skynet website](https://bliper2.github.io/Skynet/)

## Start on Windows

Download [Skynet-Windows-x64.exe](https://github.com/bliper2/Skynet/releases/latest/download/Skynet-Windows-x64.exe) for a packaged Windows host. Docker Desktop with Linux containers must be installed and running. Open the EXE to extract its bundled source and configuration into `%LOCALAPPDATA%\Skynet` and start the services. The first launch needs internet access and several gigabytes of free disk space. The browser provides the chat interface. For the full first-run walkthrough, certificate setup, invite codes, and client installation, see the [install guide](docs/INSTALLATION.md).

The public [Skynet website](https://bliper2.github.io/Skynet/) provides downloads and device instructions. Each push to `main` rebuilds the website and, when the native builds succeed, publishes the Windows host and clients plus Android APK as the newest GitHub release. The Windows installer checks for signed updates when it opens. Android checks for a newer APK and opens it for installation confirmation. Portable Windows copies are updated by replacing the ZIP contents. Each family's chat runs at the HTTPS address printed by its own host.

For a source checkout, use the instructions below.

Install Git, stable Rust with Cargo, and Docker Desktop running Linux containers. Start Docker Desktop. The first build needs internet access to download open-source dependencies and container images.

```powershell
git clone https://github.com/bliper2/Skynet.git
cd Skynet
cargo run --locked -- start
```

You can also double-click **Start Skynet.cmd** in the checkout. The launcher fetches the web source and its required public submodules, creates local keys, builds the app, and prints the HTTPS address. It binds to your private IPv4 address. If your PC has a VPN or more than one adapter, specify your home address with `cargo run --locked -- start 192.168.1.10`.

For access away from home without router port forwarding, install [Tailscale](https://tailscale.com/download) on the host and every family device, sign them into the same tailnet, then start Skynet with `cargo run --locked -- start tailscale`. For the packaged host, run `Skynet-Windows-x64.exe start tailscale` from PowerShell. Skynet uses the host's Tailscale IPv4 address (`100.x.x.x`) for web, chat, and voice; share the printed HTTPS URL and the verified `runtime/Skynet-home.crt` with family. All clients must be connected to that tailnet and allowed by its access policy. This mode uses one address at a time; to return to LAN access, start again with the host's private LAN IP. [Tailscale IP overview](https://tailscale.com/docs/concepts/tailscale-ip-addresses).

1. Open the printed URL ending in `/welcome/` for the website. The chat is at the same address on `/`.
2. Copy **only** `runtime/Skynet-home.crt` directly to each participating device, including the host browser. Compare the SHA-256 file hash with the host over a separate trusted channel. On Windows, run `certutil -hashfile runtime\Skynet-home.crt SHA256` on the host and the same command on the transferred file. The welcome website includes device-specific trust instructions at `/welcome/setup.html`. The private CA key stays in the Caddy volume.
3. Open **New Invite.cmd** or run `cargo run --locked -- invite` for each new account. Each code is for registration. No mail server is configured, so a unique email-shaped sign-in name such as `alex@example.test` is sufficient. Save your password.
4. Create an account and choose **Create a group or server**. Use the channel menu to create a server invite for your brothers. Make a voice channel, join it, and allow microphone access.
5. Keep the PC awake and Docker running. The app can be installed from a compatible browser as a PWA.

The PC publishes TCP 8443 for the site, chat, and signaling, UDP 7882 for media, and TCP 7881 as the media fallback. Allow Docker Desktop through the Windows firewall on the network you use. Use the main network if the guest Wi-Fi isolates devices. For Tailscale, allow TCP 8443 and 7881 plus UDP 7882 between family devices and the host in your tailnet access policy. Router port forwarding is unnecessary.

## Host admin

Open [the host panel](http://127.0.0.1:8477/) on the hosting PC or use **Host admin (host PC)** on the app home or website. Enter the value after the equals sign in `runtime/admin.env`. Keep this file on the host.

- Find a username, set **Member since** to a date such as **2015-01-01**, and save. Reopen the profile to see the new date. **Reset** restores the date derived from the original account ID. Chat timestamps, server join dates, permissions, and the original registration date are preserved.
- Create one-time registration codes without using a terminal.
- Set or clear a house notice displayed on the website and app home.

The control port binds to loopback. Every admin API action checks the host key. Signed-in members can read a displayed date through the same user-visibility check as the chat API. The house notice is public to visitors of this local website.

## KLIPY and GIPHY search

The GIF picker includes Skynet's local family GIFs and separate KLIPY and GIPHY search tabs. Add provider API keys to `runtime/host.env` on the host PC, then start Skynet again to rebuild the web client:

```dotenv
SKYNET_KLIPY_API_KEY=your-key
SKYNET_GIPHY_API_KEY=your-key
```

Create a KLIPY API key in its Partner Panel. Testing keys are limited to 100 API requests per hour; request production access there when ready. The picker uses KLIPY's direct GIF Search and Trending API endpoints with the high content filter and shows KLIPY attribution. See the [KLIPY GIF API guide](https://docs.klipy.com/gifs-api/gifs-view-trigger-api), [KLIPY attribution and integration requirements](https://docs.klipy.com/gif-api/gifs-search-api), and [GIPHY API quickstart](https://developers.giphy.com/docs/api/).

These provider keys are sent to the browser and are visible to signed-in members, so use keys restricted to the relevant API. GIF search terms and each member's IP address go directly to the selected provider. When a KLIPY GIF is sent, Skynet also sends KLIPY the search term and a random browser ID for its share tracking. KLIPY media loads directly from its returned URLs, and its results stay in their own tab. Do not publish `runtime/host.env`.

## Features and limits

| Feature | Included |
| --- | --- |
| Chat | Servers, text channels, DMs, groups, replies, reactions, message editing, search, roles, invites, attachments, and per-device drafts that survive app restarts |
| Calls | Voice rooms, camera, screen sharing, local noise suppression, and a self-hosted LiveKit media server |
| Personalization | Avatars, profile backgrounds, themes, server emoji, local family GIFs, and optional KLIPY and GIPHY search |
| Free member limits | 500 MiB per attachment, 4,000 characters per message, 10 attachments, 200 servers per account, and up to 250 custom emoji per server |
| Media limits | A 2560 × 1440 server ceiling. Screen share offers up to 144 FPS; device, browser, encoder, and network determine actual capture quality |
| Website | Joining instructions, Terms of Service, community guidelines, privacy, and a host-managed notice |

Accounts have the same limits from day one. Skynet provides local equivalents to common Nitro perks. Discord subscriptions, boosts, Discord accounts, its store, and its public network are separate services. Third-party embeds and optional remote emoji styles may require internet access. Stored messages and DMs are accessible to the PC operator.

## Operations

```powershell
cargo run --locked -- status
cargo run --locked -- stop
cargo run --locked -- start
```

Stopping the stack retains its data. For recovery, back up the private `runtime` directory and the Compose project's named volumes together while stopped. In particular, the file encryption key and object storage must be restored together. Never publish the runtime folder. Volume deletion also removes the database, uploads, and certificate authority. After an IP change, start again with the new LAN IP and give the family the new URL.

## Source and verification

[Source provenance and asset licenses](SOURCES.md) lists the upstream repositories, pinned versions, website references, and image credit. The `engine` submodule points to the Rust backend source used by the official images. The `client` submodule plus [the client patch](branding/client.patch) reproduces Skynet’s web client. The [host launcher](src/main.rs) and [admin service](admin/src/main.rs) are Rust.

Run `cargo test --locked` for the launcher. The admin image runs its date tests during its build. To run end-to-end tests, stop the family stack first because both projects use the same ports. The following commands create a separate Compose project with its own database, files, and CA. The tests create disposable accounts.

```powershell
cargo run --locked -- configure
docker compose -p skynet-check --env-file runtime/secrets.env --env-file runtime/host.env up -d --build --wait
python tests/smoke.py --browser-fixture
npm ci --prefix tests
$env:SKYNET_BROWSER = "C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
node tests/browser.cjs
docker compose -p skynet-check --env-file runtime/secrets.env --env-file runtime/host.env stop
cargo run --locked -- start
```

The browser check signs two users in with external HTTP requests blocked, sends a message through the composer, and checks media packets on both ends with simulated devices.
