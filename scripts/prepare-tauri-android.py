"""Prepare the generated Tauri Android project for Skynet's local HTTPS CA and media APIs."""
from pathlib import Path
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[1]
android = root / "desktop/src-tauri/gen/android/app/src/main"
manifest = android / "AndroidManifest.xml"
if not manifest.is_file():
    raise SystemExit("Run `cargo tauri android init` before preparing the Android project.")

ET.register_namespace("android", "http://schemas.android.com/apk/res/android")
android_attr = "{http://schemas.android.com/apk/res/android}"
tree = ET.parse(manifest)
document = tree.getroot()
permissions = (
    "android.permission.CAMERA",
    "android.permission.RECORD_AUDIO",
    "android.permission.MODIFY_AUDIO_SETTINGS",
)
existing = {
    element.get(f"{android_attr}name")
    for element in document.findall("uses-permission")
}
for name in permissions:
    if name not in existing:
        ET.SubElement(document, "uses-permission", {f"{android_attr}name": name})

application = document.find("application")
if application is None:
    raise SystemExit("Tauri's Android manifest has no application element.")
application.set(f"{android_attr}networkSecurityConfig", "@xml/network_security_config")

resource_dir = android / "res/xml"
resource_dir.mkdir(parents=True, exist_ok=True)
(resource_dir / "network_security_config.xml").write_bytes(
    (root / "desktop/android/network_security_config.xml").read_bytes()
)
tree.write(manifest, encoding="utf-8", xml_declaration=True)
