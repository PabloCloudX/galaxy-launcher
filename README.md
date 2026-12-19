# Galaxy Launcher

Galaxy Launcher is an Android launcher for **Minecraft: Java Edition 26.3**, built from the Horizon Android engine. The engine is written in Rust with `wgpu` and runs on **Android 9+ (API 28–35)** using Vulkan or OpenGL ES.

It is an unofficial project, not affiliated with Mojang or Microsoft. It does not bundle Minecraft assets and does not run arbitrary Minecraft JAR versions.

## The Supernova look

Galaxy Launcher's default **Supernova** theme is built around deep-space indigo (`#06050F`), a cyan core (`#7DE8FF`) for accents and focus, and plasma magenta (`#FF5CD6`) with violet (`#7A4DFF`) for highlights. The animated Supernova Bloom background is the default, and themes, backgrounds, and accent colors can be changed in Settings.

## Features

- **Play and resources:** Download and verify the Minecraft 26.3 resources needed to play directly on the device, reuse verified files offline, and launch single-player worlds or Java multiplayer servers. Profiles keep separate saves and settings.
- **Mods, packs, and shaders:** Browse and install mods (`.hmod`), resource packs, and shader packs (native `.hshader` or classic shader ZIPs); import add-ons from files or HTTPS URLs; enable, disable, or remove them from **Installed**.
- **On-device module compiler:** Ports Java `.jar` mods and `.mrpack` modpacks into sandboxed `.hmod` packages using the native Galaxy compiler pipeline.
- **Touch controls and layout editor:** Includes MCPE-style controls and **Galaxy Touch**, with a layout editor for moving, resizing, styling, and rebinding controls and a draggable floating menu. Imports **PojavControl** layouts (PojavLauncher v1–v8) with GLFW key mappings, multi-key buttons, drawers, toggles, swipeable/pass-through buttons and Pojav special keys. Physical keyboards and mice are supported.
- **Themes:** Supernova is the default preset, with additional presets and custom colors and backgrounds in Settings.
- **Files and SAF:** A Storage Access Framework provider exposes mods, resource packs, shader packs, worlds, configuration, and reports to system file managers. The **Installed** tab includes an import/export file manager and folder/world import-export through Android's picker.
- **Accounts and skins:** Microsoft sign-in, Ely.by sign-in, offline accounts, saved accounts, and a **Skins** page with local skin and cape galleries and a 3D preview.
- **Updater:** In-app GitHub Releases check, download, and APK install. The update repository is currently the placeholder `galaxy-launcher/galaxy-launcher` until Galaxy Launcher releases are published.

## Build

Prerequisites and full Android build, test, and publication instructions are in [docs/android.md](docs/android.md). The build is driven by [tools/android_build.py](tools/android_build.py):

```sh
python3 tools/android_build.py --abi arm64-v8a --public
```

## Documentation

- [Android guide](docs/android.md)
- [PojavControl layout schema](docs/pojav-control-schema.md)
- [Android feature support](docs/android-features.md)
- [Android add-on files](docs/android-content.md)
- [Accounts, skins and capes](docs/android-appearance.md)
- [Contributing](CONTRIBUTING.md)
- [Third-party notices](THIRD_PARTY_NOTICES.md)

## Attribution and License

Galaxy Launcher is licensed under the [MIT License](LICENSE). It is based on [Horizon Android](https://github.com/GoyDevv/Horizon-Android) by Ludovic Marie and contributors; the upstream copyright notice is retained in [LICENSE](LICENSE) and attribution is recorded in [NOTICE](NOTICE).

Minecraft is a trademark of Mojang Synergies AB and/or Microsoft. Galaxy Launcher is not affiliated with, endorsed by, or associated with Mojang or Microsoft. No Minecraft game assets, JARs, or binary resources are bundled in this repository; the required game resources come from your own Minecraft installation and are downloaded and verified on the device from official sources.
