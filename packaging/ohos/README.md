# FilmCraft on OpenHarmony

The host follows the OpenHarmony integrations in the sibling PhotoCraft and PdfCraft checkouts.
`apps/filmcraft-ohos` contains only the Ability registration macro; the safe host implementation is
in `apps/filmcraft/src/ohos`. The desktop entry point and desktop platform modules are independent.

Prerequisites: stable Rust with `aarch64-unknown-linux-ohos` installed, DevEco Studio, and the same
`../openharmony-ability` ArkTS checkout used by PhotoCraft and PdfCraft. Set
`OPENHARMONY_ABILITY_DIR` to use another checkout and `DEVECO_HOME` for another Studio installation.
The Rust Ability, derive, and N-API dependencies come from crates.io. The egui and winit forks are
pinned in the workspace manifest and lockfile.

```sh
OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony \
  ./packaging/ohos/build-rust.sh --features ohos-control
./packaging/ohos/build-hap.sh --features ohos-control
```

The unsigned HAP is written to
`target/filmcraft-hap/entry/build/default/outputs/default/entry-default-unsigned.hap`.
All generated ArkTS projects, copied plugins, icons, and native libraries stay under `target/`.
The icon is the existing attributed FilmCraft icon; no new artwork or fonts are bundled.
The scripts only build; they do not connect to, install on, or launch a device.

The Ability preference directory contains `preferences.json`, workspace settings, `Recovery/`,
`file-grants.json`, and `Logs/filmcraft.log`. Logs also go to HiLog. File and media pickers preserve
URI permissions across launches; saving and exporting ask for the containing folder when needed
so FilmCraft can create temporary siblings and replace files atomically. Canceling that picker
leaves the destination untouched. Want URIs use the usual UI commands, including unsaved-work
confirmation when opening a project. Floating panels stay embedded in the Ability window.
GLES is the default wgpu backend unless `WGPU_BACKEND` is set. The host registers `/system/fonts`
with the font catalog and text engine; the UI loads HarmonyOS Sans SC and TC when available.
Desktop self-update and cpal audio integrations are excluded on OpenHarmony. This host currently
has no audio playback or microphone backend.

`ohos-control` is opt-in. `build-rust.sh` creates a private, 64-hex-character credential in
`target/ohos-validation/control.token` and embeds it through
`FILMCRAFT_OHOS_CONTROL_TOKEN_FILE`. The listener binds only `127.0.0.1:7878`; every request requires
the credential. Once the editor is ready it writes a private `control.json` containing the port
and token in the Ability preference directory. Standard builds have no control listener.

Host verification:

```sh
RUSTUP_TOOLCHAIN=stable cargo fmt --all -- --check
RUSTUP_TOOLCHAIN=stable cargo xtask layers
RUSTUP_TOOLCHAIN=stable cargo clippy --workspace --all-targets -- -D warnings
```

Compilation and HAP assembly do not establish device runtime correctness. Device installation
and runtime validation are separate work.

## Embedding in another application

In the eframe app creator, call `filmcraft_ui_egui::framework::install(&cc.egui_ctx, app_id)`
with the host application ID before installing the IME reset callbacks. Propagate any startup error.

A host may set `HostHooks::branding` to `filmcraft_ui_egui::Branding { name, icon_png,
attribution }`. The Home and About marks use its icon, About keeps upstream contributor/model
credits, and the community badge opens the host's About window. The About menu item and
recovery/error/update dialogs also use the host identity. With `None`, upstream behavior is preserved. Independent applications should depend on `filmcraft-ui-egui` with
`default-features = false` to exclude the `upstream-branding` ArtCraft trademark image bytes.
