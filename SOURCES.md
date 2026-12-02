# Sources and licenses

Skynet combines existing open-source implementations with a Rust host launcher, a Rust administration service, Windows setup, and instance-specific branding and policies. This distribution uses the GNU Affero General Public License v3. Component licenses and attribution remain applicable.

| Component | Source used |
| --- | --- |
| Accounts, servers, roles, Rust HTTP API, events, storage and voice integration | [Stoat backend v0.16.5](https://github.com/stoatchat/stoatchat/tree/7eaa89a1a38b26e359cec3c77818ac6de36e2647), AGPL-3.0 |
| Layouts, buttons, transitions, composer, server navigation, profile cards and voice UI | [Stoat for Web](https://github.com/stoatchat/for-web/tree/7e46da7da1c7e4edd6ea5606fa5c0a0b5de54345), AGPL-3.0. Skynet's changes are in `branding/client.patch`. The web repository pins the JavaScript SDK and Solid LiveKit components. |
| Windows and Android client shell | [Tauri 2](https://github.com/tauri-apps/tauri), MIT or Apache-2.0. Skynet's Rust shell loads the self-hosted chat client and requests operating-system media permissions. |
| Container topology, proxy routing and configuration | Adapted from [Stoat Self-Hosted](https://github.com/stoatchat/self-hosted/tree/b435b8e2201051dc4265e49be1534eb0db296ce9), AGPL-3.0 |
| Voice, camera and screen transport | [Stoat LiveKit server](https://github.com/stoatchat/livekit-server), using the v1.9.14 upstream deployment image |
| Local audio worklet and WASM | [Dadadah/livekit-rnnoise-processor](https://github.com/Dadadah/livekit-rnnoise-processor/tree/5edbd8a06a95c2c1736d38458ed34793e8d90bae), from the distribution used by the web client. [License](licenses/rnnoise-processor.txt). RNNoise is by [Xiph.Org](https://github.com/xiph/rnnoise), [BSD license](licenses/rnnoise.txt). |
| Website button interaction | The landing page layout and CSS are original Skynet code. Button hover, pressed, and keyboard-focus treatments are informed by [FreeFrontend's CSS button examples](https://freefrontend.com/generators/css-button-generator/); the implementation is written for this site. |
| Broadcast mark and website icons | [Bootstrap Icons 1.13.1](https://github.com/twbs/icons/tree/v1.13.1). The app icon adapts the broadcast glyph. [MIT license](licenses/bootstrap-icons.txt). |
| Website typography | [Barlow Condensed](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) and [DM Sans](https://github.com/google/fonts/tree/main/ofl/dmsans), served locally under the [Barlow](licenses/barlow.txt) and [DM Sans](licenses/dm-sans.txt) OFL notices. |
| Animated GIF picker | Eight unchanged animations from [Google Noto Animated Emoji](https://googlefonts.github.io/noto-emoji-files/), licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Included codepoints are 1F389, 1F44B, 1F602, 1F525, 2764 FE0F, 1F440, 1F44F, and 1F680. |
| Orbital photograph | NASA/JSC, ISS Crew Earth Observations Facility, Expedition 73. [The Galaxy Next Door, ISS073-E-1198989](https://science.nasa.gov/earth/earth-observatory/the-galaxy-next-door/). The website crops the photograph to fit. |
| Terms and guidelines | Original household-specific text. Public policy references consulted include [37signals policies](https://github.com/basecamp/policies) and the [Contributor Covenant](https://www.contributor-covenant.org/version/2/1/code_of_conduct/). |
| HTTPS and device setup | [Caddy local HTTPS](https://caddyserver.com/docs/automatic-https#local-https) and [MDN microphone access](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia). |

Skynet is independently operated. Stoat, Discord, NASA, and the upstream maintainers do not operate this instance.
