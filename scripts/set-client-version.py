"""Set one monotonically increasing version for the Windows and Android clients."""
from pathlib import Path
import json
import re
import sys


root = Path(__file__).resolve().parents[1]
if len(sys.argv) != 3:
    raise SystemExit("usage: set-client-version.py VERSION BUILD_NUMBER")

version = sys.argv[1]
build_number = int(sys.argv[2])
if not re.fullmatch(r"\d+\.\d+\.\d+", version):
    raise SystemExit("client version must use numeric semantic versioning")
version_code = 2_000_000 + build_number
if not 1 <= version_code <= 2_100_000_000:
    raise SystemExit("Android version code is outside the supported range")

cargo_manifest = root / "desktop/src-tauri/Cargo.toml"
cargo_text = cargo_manifest.read_text(encoding="utf-8")
cargo_text, replacements = re.subn(
    r'(?m)^version = "[^"]+"$', f'version = "{version}"', cargo_text, count=1
)
if replacements != 1:
    raise SystemExit("could not find the client version in Cargo.toml")
cargo_manifest.write_text(cargo_text, encoding="utf-8")

config_path = root / "desktop/src-tauri/tauri.conf.json"
config = json.loads(config_path.read_text(encoding="utf-8"))
config["version"] = version
config["bundle"]["android"]["versionCode"] = version_code
config_path.write_text(json.dumps(config, indent=2) + "\n", encoding="utf-8")
print(f"Configured Skynet client {version} (Android version code {version_code}).")
