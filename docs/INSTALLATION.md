# Install and join Skynet

Skynet has two parts: a Windows PC runs the family's server, and each person joins from a browser or client app. The Windows and Android clients do not host the server. Everyone should be on the same home Wi-Fi or wired network.

For current download links, see the [latest GitHub release](https://github.com/bliper2/Skynet/releases/latest) or the [Skynet website](https://bliper2.github.io/Skynet/).

## 1. Start the home server on Windows

The host PC needs Windows 10 or 11, Docker Desktop using Linux containers, several gigabytes of free disk space, and internet access for the first start. Keep the PC awake and Docker Desktop running while the family uses chat or calls.

1. Install and start Docker Desktop. Wait until Docker reports that it is running.
2. Download [Skynet-Windows-x64.exe](https://github.com/bliper2/Skynet/releases/latest/download/Skynet-Windows-x64.exe) from the official release and open it. If Windows asks about network access, allow it on your private home network.
3. Keep the console open while Skynet prepares its files and Docker downloads the service images. The first start can take several minutes.
4. When it says Skynet is ready, copy the HTTPS address it prints, for example `https://192.168.1.10:8443`. Share that address with the family. Use the host's private LAN address, not `localhost`.
5. On the host PC, open the welcome page at that address plus `/welcome/`.

The bundled host files live in `%LOCALAPPDATA%\Skynet`. The public certificate to give each device is `%LOCALAPPDATA%\Skynet\runtime\Skynet-home.crt`. Compare its SHA-256 fingerprint with the host over a separate trusted channel before installing it. On the host, run:

```powershell
certutil -hashfile "$env:LOCALAPPDATA\Skynet\runtime\Skynet-home.crt" SHA256
```

Follow the [device certificate guide](https://bliper2.github.io/Skynet/setup.html) to install the certificate on Windows, Android, or another supported browser device. The certificate is public, but installing it gives that local certificate authority permission to identify Skynet's HTTPS server, so verify the fingerprint first.

### Create an account invite

After the server is ready, run the host executable with the `invite` argument. If it is in Downloads, open PowerShell and run:

```powershell
& "$env:USERPROFILE\Downloads\Skynet-Windows-x64.exe" invite
```

Give the printed one-time code to one family member. Repeat for each new account. At `/welcome/`, they create an account with that code. Then create a server invite in Skynet and share it with your brothers so they can join your server.

For a source checkout, see [Start on Windows in the README](../README.md#start-on-windows). The same host executable also accepts `status` and `stop` arguments.

## 2. Install a Windows client

The desktop client gives you a separate Skynet window. It connects to a host; it does not run Docker or store the family's server data.

### Installer (recommended)

1. Download [Skynet-Client-Windows.exe](https://github.com/bliper2/Skynet/releases/latest/download/Skynet-Client-Windows.exe) from the latest release and run it.
2. Open Skynet and enter the HTTPS address printed by the host, including port `8443`. The client remembers this address on that device.
3. Install the host's `Skynet-home.crt` certificate, then connect and sign in or create an account with your one-time invite code.

Windows may show a SmartScreen or publisher warning because the downloads do not have a Windows Authenticode publisher signature. Use the official GitHub release, and compare the executable's SHA-256 with its entry in that release's `SHA256SUMS.txt` if you want to verify the download.

The installer checks the signed update feed when it opens and shows an update action when a newer version is available. Choose the action to install it. The updater feed uses Tauri's signed updater format.

### Portable ZIP

1. Download [Skynet-Client-Windows-Portable.zip](https://github.com/bliper2/Skynet/releases/latest/download/Skynet-Client-Windows-Portable.zip).
2. Extract the ZIP into a folder you can write to. Keep `Skynet.exe`, `portable.flag`, and `README.txt` together.
3. Run `Skynet.exe`, enter the host's HTTPS address, and connect.

The portable version requires the Microsoft Edge WebView2 Runtime. It does not install updates itself: download the new portable ZIP and replace the files in the folder.

## 3. Install the Android app

1. Download [Skynet-Android.apk](https://github.com/bliper2/Skynet/releases/latest/download/Skynet-Android.apk) on the phone.
2. If Android asks, allow the browser or file manager to install apps from that source, then open the APK and confirm installation.
3. Install the host certificate using Android Settings and the [device setup guide](https://bliper2.github.io/Skynet/setup.html).
4. Open Skynet, enter the host's HTTPS address, and sign in or create an account with a one-time invite code. Allow camera or microphone access when you use those features.

The Android client checks for a newer release when it opens. Choose the download action and confirm the install in Android. If you still have the old debug-signed `v0.1.3` APK, uninstall it before installing the release-signed APK for the first time. Later signed releases install over one another.

## 4. Join from a browser instead

You do not need either client app. On the same home network, install the host certificate, then open the host's HTTPS address in a browser. The welcome page is `/welcome/`; the chat is at `/`. The web app can be installed as a PWA in compatible browsers.

## Troubleshooting

- **The client cannot connect:** Confirm the host is running, both devices are on the same non-guest network, and you used the host's LAN IP. `localhost` only points to the device where it is entered.
- **The browser or app rejects the certificate:** Install the exact `Skynet-home.crt` from the host and verify its SHA-256 fingerprint. Restart the browser or app after installing it.
- **Docker is unavailable:** Start Docker Desktop and make sure it is using Linux containers, then retry the host executable.
- **The server address changed:** Start the host again and share its new address. Reserving the host PC's IP address in your router keeps the address stable. Port forwarding is not needed for devices on the home network.
- **Skynet reports an existing instance or missing secrets:** Restore the original `runtime/secrets.env` from backup. Do not delete the `runtime` directory or Docker volumes; they contain the keys and data needed to read stored messages and attachments.

For host administration, backups, GIF provider setup, and source builds, continue with the [README](../README.md).
