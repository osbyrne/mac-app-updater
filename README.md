# mac-app-updater

A Rust library and bundled command for macOS, extracted from [MacClean](https://github.com/osbyrne/macclean). Use an exact DMG filename pattern for the current architecture. The GitHub repository must publish stable semantic versions with GitHub SHA-256 asset digests and one code-signed app per disk image, and a detached Ed25519 signature alongside each image. Ad hoc macOS code signatures are supported.

Build with `cargo build --release --locked`. Copy the binary into your app’s Contents/MacOS and sign it before signing the outer bundle. Rust apps can use `Updater::check` directly with their own bundle path.

```sh
helper="Example.app/Contents/MacOS/mac-app-updater"
"$helper" owner/example 'Example-{version}-universal.dmg' "$HOME/.config/nix-app-store"
```

The check returns JSON. For channel `github`, present `available` if non-null. After explicit approval, repeat the command with the approved version and running app PID appended as two arguments. Exit the host only on success. The updater rechecks the release, checks SHA-256 and Ed25519 before mounting the image, verifies the bundle identifier, version, next public key and macOS code integrity, then waits up to 30 seconds for exit before swapping and reopening. The enclosing folder must be writable. An immediate launch failure restores the old app.

For channel `nix`, never replace the bundle. A unique matching GitHub root input in the given flake lock is returned as `input`. Store clients can call `open_store_updates()` or run the helper with the single argument `store` to open Updates. Offer this when `managed` is true (a matching input and an active user or system applications link). Other Nix users should update their owning profile or flake. The store itself can apply the input directly.

Run `cargo test --locked` and `cargo clippy --all-targets --locked -- -D warnings`.

## Release signing

Generate a distinct Ed25519 key pair per app. Store the base64-encoded 32-byte private seed in the repository’s `MAC_APP_UPDATE_KEY` Actions secret. Commit only the base64-encoded 32-byte public key as `update-ed25519.pub` and copy it to `Contents/Resources/update-ed25519.pub` before signing the app. A new installation must already contain a trusted key to use this updater.

On a macOS runner, after all packaging and any Apple notarization and stapling, use this repository’s composite action pinned to the same commit as the library. Pass the release directory as `directory` and expose the secret only to that step as `MAC_APP_UPDATE_KEY`. It runs `swift sign.swift <directory>` from the client repo root, checks that the public key matches and signs each final DMG and ZIP. Publish the raw 64-byte signatures alongside the assets as `<filename>.sig`. The signature covers the complete unmodified file. The updater accepts images up to 512 MiB.

Trust comes from the installed bundle. A missing or invalid signature stops installation before mounting. macOS still applies its own security policy when opening apps. Keep independent key backups. For rotation, sign a transition release with the old private key while embedding the new public key in the new bundle. Clients that skip this release will need to reinstall manually.

## Import as a module

Pin this repository by revision in Cargo or Swift Package Manager. Rust clients import `mac_app_updater`. Use `latest_release` for full GitHub metadata and `Updater::install_downloaded` when the host already downloads a DMG with progress and cancellation. The library independently rechecks the approved version, GitHub digest and signature.

Swift clients depend on the `MacAppUpdater` product. Run `./build-library.sh "/path/to/Example.app/Contents/Frameworks/libmac_app_updater.dylib"` from the same checkout using rustup. Sign the universal library before signing the app. The Swift module calls Rust in process through a versioned C interface.

```swift
import MacAppUpdater

let updater = MacAppUpdater(repository: "owner/example", diskImage: "Example-{version}.dmg")
let status = try updater.check()
```

Run checks off the main actor. For `.restart(let version)`, ask the user before calling `try updater.check(approvedVersion: version)`, then terminate on success. For `.updateInput`, use `try MacAppUpdater.openStoreUpdates()` or apply that input directly inside Nix App Store. A nil action means the current version is up to date or the Nix installation is externally managed.
