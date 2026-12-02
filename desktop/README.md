# Skynet native client

The Windows and Android apps are Rust/Tauri clients for a Skynet server running on a PC. They do not host Docker services on a phone. Enter the host's HTTPS address, trust its `Skynet-home.crt` certificate on the device, then sign in or use an account invite.

## Windows

Install the Rust MSVC toolchain, Microsoft C++ Build Tools, and WebView2. From this directory run `cargo tauri build`. The NSIS installer is written below `src-tauri/target/release/bundle/nsis/`.

## Android APK

Install Android Studio, the Android SDK, NDK, and Java 17. Set `ANDROID_HOME`, `NDK_HOME`, and `JAVA_HOME`. Then run:

```powershell
cargo tauri android init
python ../scripts/prepare-tauri-android.py
cargo tauri android build --apk --debug
```

The debug APK is for sideloading and local testing. It uses the machine's Android debug key. The host certificate must be installed on the phone before connecting. On Android, the client asks the operating system before it uses the camera, microphone, or screen capture. If you install APKs built with different debug keys, Android requires uninstalling the older copy first.
