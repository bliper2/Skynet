"""Prepare the public download website from the locally served website."""
from pathlib import Path
from hashlib import sha256
import re
import shutil

destination = Path("target/pages")
destination.mkdir(parents=True, exist_ok=True)
shutil.copytree("site/static", destination / "static", dirs_exist_ok=True)
css_version = sha256(Path("site/static/site.css").read_bytes()).hexdigest()[:12]
release = "https://github.com/bliper2/Skynet/releases/latest"
for source in Path("site").glob("*.html"):
    text = source.read_text(encoding="utf-8").replace("/welcome/", "/Skynet/")
    text = text.replace(
        "/Skynet/static/site.css",
        f"/Skynet/static/site.css?v={css_version}",
    )
    text = text.replace('href="/"', f'href="{release}"')
    text = text.replace("Open chat", "Download").replace("Open Skynet", "Download for Windows")
    text = text.replace('href="/login/create"', 'href="/Skynet/setup.html"')
    text = re.sub(r'<a href="/host-admin">.*?</a>', "", text, flags=re.S)
    text = re.sub(r'<script[^>]+notice.js[^>]*></script>', "", text)
    if source.name == "index.html":
        text = text.replace(
            "Messages, voice, and the good stuff in between. Skynet runs on your own PC, so your family can stay in touch on the home network.",
            "A free, self-hosted place for family messages and voice. Download the Windows host to run Skynet on your PC, then join from a browser on the same home network.",
        )
    if source.name == "setup.html":
        text = text.replace('<h1>Device setup</h1>', '<h1>Device setup</h1><h2>Host on Windows</h2><p>Install and start Docker Desktop with Linux containers. <a href="' + release + '">Download Skynet-Windows-x64.exe</a> and open it. It extracts its files into your local application data folder and starts your home server. The first start downloads and builds the required open-source services. Internet access and several gigabytes of free disk space are needed for this setup. Follow the address printed in the window.</p>')
    (destination / source.name).write_text(text, encoding="utf-8")
(destination / ".nojekyll").touch()
