"""Create the GitHub Releases JSON consumed by Tauri's signed Windows updater."""
from datetime import datetime, timezone
from pathlib import Path
import json
import sys


root = Path(__file__).resolve().parents[1]
if len(sys.argv) != 3:
    raise SystemExit("usage: create-tauri-update-manifest.py VERSION BUILD_NUMBER")

version, build_number = sys.argv[1], sys.argv[2]
assets = root / "release-assets"
signature_path = assets / "Skynet-Client-Windows.exe.sig"
if not signature_path.is_file():
    raise SystemExit("Tauri did not produce a signed Windows updater bundle")

manifest = {
    "version": version,
    "notes": f"Skynet client update {version}",
    "pub_date": datetime.now(timezone.utc).isoformat(),
    "platforms": {
        "windows-x86_64": {
            "signature": signature_path.read_text(encoding="utf-8").strip(),
            "url": (
                "https://github.com/bliper2/Skynet/releases/download/"
                f"build-{build_number}/Skynet-Client-Windows.exe"
            ),
        }
    },
}
(assets / "latest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
print(f"Created signed Windows update manifest for Skynet {version}.")
