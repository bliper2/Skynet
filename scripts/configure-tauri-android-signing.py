"""Bind the generated Tauri Android Gradle project to the CI release keystore."""
from pathlib import Path
import re


root = Path(__file__).resolve().parents[1]
app_dir = root / "desktop/src-tauri/gen/android/app"
gradle_file = app_dir / "build.gradle.kts"
if not gradle_file.is_file():
    raise SystemExit(f"Expected generated Android Gradle file: {gradle_file}")

content = gradle_file.read_text(encoding="utf-8")
for setting in ("compileSdk", "targetSdk"):
    content, replacements = re.subn(
        rf'(?m)^(\s*{setting}\s*=\s*)\d+\s*$',
        rf"\g<1>36",
        content,
        count=1,
    )
    if replacements != 1:
        raise SystemExit(f"Could not set Android {setting} to stable API 36")

if "create(\"release\")" not in content:
    signing_block = '''    signingConfigs {
        create("release") {
            val keystorePropertiesFile = rootProject.file("keystore.properties")
            if (!keystorePropertiesFile.exists()) {
                throw GradleException("Missing CI Android release keystore configuration")
            }
            val keystoreProperties = Properties()
            FileInputStream(keystorePropertiesFile).use { keystoreProperties.load(it) }
            keyAlias = keystoreProperties["keyAlias"] as String
            keyPassword = keystoreProperties["password"] as String
            storeFile = file(keystoreProperties["storeFile"] as String)
            storePassword = keystoreProperties["password"] as String
        }
    }

'''
    match = re.search(r"(?m)^\s*buildTypes\s*\{", content)
    if not match:
        raise SystemExit("Could not find Android buildTypes block")
    content = content[: match.start()] + signing_block + content[match.start() :]

    if "import java.io.FileInputStream" not in content:
        content = "import java.io.FileInputStream\n" + content

release_block = re.search(r'(?m)^(\s*)getByName\("release"\)\s*\{', content)
if not release_block:
    raise SystemExit("Could not find Android release build type")
block_start = release_block.end()
if "signingConfig" not in content[block_start : block_start + 400]:
    indent = release_block.group(1) + "    "
    content = (
        content[:block_start]
        + f'\n{indent}signingConfig = signingConfigs.getByName("release")'
        + content[block_start:]
    )

gradle_file.write_text(content, encoding="utf-8")
print("Configured the Android release build to use the stable CI signing key.")
