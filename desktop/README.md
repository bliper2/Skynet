# Skynet native client

The Windows and Android apps are Rust/Tauri clients for a Skynet server running on a PC. They do not host Docker services on a phone. Enter the host's HTTPS address, trust its `Skynet-home.crt` certificate on the device, then sign in or use an account invite.

## Windows

Install the Rust MSVC toolchain, Microsoft C++ Build Tools, and WebView2. From this directory run `cargo tauri build`. The NSIS installer and its updater signature are written below `src-tauri/target/release/bundle/nsis/`.

The published installer checks the GitHub release feed and offers a signed update from the connection screen. A portable ZIP is also published; extract it and run `Skynet.exe`. Portable copies use a replacement ZIP for updates and require the Microsoft Edge WebView2 Runtime already present on Windows.

## Android APK

Install Android Studio, the Android SDK, NDK, and Java 17. Set `ANDROID_HOME`, `NDK_HOME`, and `JAVA_HOME`. Then run:

```powershell
cargo tauri android init
python ../scripts/prepare-tauri-android.py
cargo tauri android build --apk --debug
```

GitHub builds use the stable release keystore stored in repository Actions secrets. Android checks the current GitHub release, opens the APK download in the system browser, and then Android asks you to confirm installation. The older v0.1.3 APK was debug-signed and must be uninstalled once before the first release-signed APK can be installed. Later APK updates use the same release key and can be installed over the existing app. The host certificate must be installed on the phone before connecting. On Android, the client asks the operating system before it uses the camera, microphone, or screen capture.

Each push to `main` builds version `0.2.<GitHub run number>`, publishes Windows and Android packages to a GitHub release, and publishes the website through GitHub Pages. Existing Windows v0.1.x installs need the new installer once to add the updater; later updates can be installed from inside the client.
