+++
title = "Hot reload and releasing"
description = "Reloading assets while the game runs, and packaging a game for players."
weight = 12
+++

## Hot reload

Under `cargo run`, an image, shader, font or sound loaded from a file is
loaded again when that file is saved, so edits show up in the running game
without restarting it. A file with a mistake in it prints the error, and the
game keeps using the last version that worked. A sound that is playing
starts over with the new version.

Hot reload is on in debug builds and off in release builds. Set
`Config::hot_reload` to choose for yourself.

## Packaging a game

`cargo smitten package` builds a game in release mode and gathers what a
player needs: the executable, with SDL linked into it, and the game's
`assets` folder. It writes a folder and a zip of that folder to
`target/package`.

Install the command from a clone of the Smitten repository, then run it in
your game's folder:

```sh
cargo install --path crates/cargo-smitten
cd my-game
cargo smitten package
```

| Option | What it does |
|---|---|
| `-p`, `--package <name>` | The package to build, if not the one in this folder. |
| `--bin <name>` | The binary to package, if the package has several. |
| `--example <name>` | Package an example instead of a binary. |
| `--out <folder>` | Where to put the result. The default is `target/package`. |
| `--assets <folder>` | The folder of assets to ship. The default is `assets`. |
| `--include <pattern>` | Ship only the asset files that match. Repeatable. |
| `--exclude <pattern>` | Leave out the asset files that match. Repeatable. |
| `--embed-assets` | Build the assets into the executable. |
| `--extra <path>` | A file or folder to ship beside the assets. Repeatable. |

To try it on one of Smitten's examples without installing it, run this from
the Smitten repository:

```sh
cargo run -p cargo-smitten -- package -p smitten-examples --example pong
```

A package is for the platform it was built on, so build on Windows for
Windows players, on Linux for Linux players and on a Mac for Mac players.

### Choosing the assets

By default every file in the `assets` folder next to `Cargo.toml` is
shipped, apart from hidden files such as `.DS_Store` and `.gitkeep`,
`Thumbs.db`, `desktop.ini` and editor backups ending in `~` or `.swp`.
The game's `Cargo.toml` can change that:

```toml
[package.metadata.smitten]
assets = "art"                    # the folder to ship, relative to Cargo.toml
include = ["*.png", "music/**"]   # ship only these; leave out to ship everything
exclude = ["*.psd", "raw"]        # then leave these out
embed-assets = true               # build the assets into the executable
```

A pattern without a slash matches a file or folder of that name anywhere,
so `*.psd` leaves out every Photoshop file and `raw` every folder named
`raw`, with what is in it. A pattern with a slash, such as `music/*.ogg`,
matches from the top of the asset folder. `*` matches within a name, `**`
across folders, `?` one character and `[a-z]` one of a set. An `include`
pattern can name a hidden file to ship it anyway, and `include = []` ships
no assets at all. The summary says how many files were left out, and
warns about a pattern that matched nothing, which is usually a typo.

Under `cargo run` the game reads its assets from the folder `assets` names,
so renaming the folder works in development too. Excluded files are still
there while developing, so a game can use a file that will not ship: run
the package once to see.

When one package holds several games, each can have its own settings,
which replace the package's for that executable:

```toml
[package.metadata.smitten.example.shardfall]
include = ["shardfall-*"]

[package.metadata.smitten.bin.editor]
assets = "editor-assets"
```

`--assets`, `--include` and `--exclude` do the same from the command line.
`--include` replaces the patterns in `Cargo.toml`, and `--exclude` adds to
them.

### Shipping other files and folders

Some games load files that are not assets, such as a folder of game
data or a file written just before packaging. `extra` lists paths,
relative to `Cargo.toml`, to ship beside the `assets` folder:

```toml
[package.metadata.smitten]
extra = ["data", "build.txt"]
```

A folder is shipped whole, apart from the hidden files and other clutter
left out of assets; a file is shipped as it is. They keep their paths, so
`data` sits next to `assets` beside the executable, or in
`Contents/Resources` in a Mac app. A path that does not exist stops the
package with its name. `--extra <path>` adds one more from the command
line under its own name, for a file only some builds ship:

```sh
cargo smitten package --extra demo.txt
```

The game reads extras with the same calls as assets:
`filesystem::read_string("build.txt")` or `filesystem::directory_items("data")`.
They are looked up after the asset directory, so an asset of the same
path wins. Under `cargo run` they are read from next to `Cargo.toml`, and
only the paths `extra` lists are reachable that way, so a read cannot
wander into the rest of the project. A per-executable table can set its
own `extra`, as it can `assets`.

### Building the assets in

With `embed-assets = true`, or `--embed-assets`, the chosen files and
the extras are zipped and built into the executable, and the package has
no `assets` folder: on Windows and Linux it is the executable alone, and on a Mac an
app with nothing in `Contents/Resources` but its icon. The game reads the
built-in files first, then the save directory and the asset directory as
usual, so `filesystem::read`, image and sound loading and the rest work
the same. `filesystem::has_embedded_assets()` says whether a game was
built this way.

Building in keeps players from browsing or replacing the game's files
casually. It is not protection: the zip is inside the executable as it is,
and anything a game draws or plays can be captured. Packaging rebuilds
Smitten with the zip in it, which takes a little longer than a plain
release build; a game with hundreds of megabytes of assets makes a very
large executable and a slow build, and is better off shipping them beside
it.

## macOS: the app bundle

On a Mac, `cargo smitten package` makes an app instead of a folder:
`target/package/Name.app`, with the executable, an icon and the game's
assets inside, and a zip of it to share. The assets go in the app's
`Contents/Resources`, unless they are built in, and Smitten finds them
there.

The app is named after the executable and gets Smitten's heart icon unless
the game says otherwise in its `Cargo.toml`:

```toml
[package.metadata.smitten]
name = "Pong"                    # the name Finder and the Dock show
identifier = "com.yourname.pong" # how macOS tells apps apart
icon = "art/icon.png"            # a square PNG, ideally 1024x1024
minimum-macos = "11.0"           # the oldest macOS it runs on, the default
```

Set `identifier` before sharing the game; without it the app gets a
placeholder, `com.example.<executable>`. `--name`, `--identifier` and
`--icon` do the same from the command line. A small pixel-art icon is
scaled up with hard edges, so it stays crisp.

### Signing and notarizing

Without a paid Apple Developer account the app is signed ad hoc, which is
enough for it to run, including on Apple Silicon. macOS still warns the
first time a downloaded copy is opened, because Apple has not checked it:
players open it with right-click, Open, or with Open Anyway in System
Settings, Privacy & Security.

With a Developer ID certificate in your keychain, sign it properly and
have Apple notarize it, so it opens like any other app:

```sh
# Once: store the notary service's credentials in the keychain.
xcrun notarytool store-credentials notary --apple-id you@example.com --team-id TEAMID1234

cargo smitten package --sign "Developer ID Application: Your Name (TEAMID1234)" --notarize notary
```

`--sign` signs with the hardened runtime and the microphone entitlement,
for games that record sound; `--entitlements <file>` replaces those.
`--notarize` uploads the zip, waits for Apple's answer, staples the ticket
to the app and zips it again. In CI, `SMITTEN_SIGN_IDENTITY` and
`SMITTEN_NOTARY_PROFILE` stand in for the two options.

## Windows: no console window

On Windows, add this to the top of the game's `main.rs` so it doesn't open
a console window alongside the game:

```rust
#![windows_subsystem = "windows"]
```

A game built this way has nowhere to print. Set `Config::console` to `true`
to open a console for its output anyway, which helps while testing a
release build.

## Android: the APK

`cargo smitten package --android` builds the game for Android and makes an
APK, `target/package/<name>-android.apk`, with the game's assets inside.
SDL's Java side loads the game as a library, so the game's code goes in
the package's library (`src/lib.rs`), with a function that runs it, and
names that function with `smitten::android_main!`:

```rust
// src/lib.rs
pub fn run() {
    smitten::run::<Pong>(Config::default());
}

smitten::android_main!(run);
```

```rust
// src/main.rs: the desktop program
fn main() {
    pong::run();
}
```

On the first launch of each install the app copies the assets out of the
APK into its own storage and runs the game from there, so the game reads
its files as it does on the desktop. Saves go to the app's storage. A
panic is written to Android's log: read it with `adb logcat -s <package>`.

The build needs the Android SDK (`ANDROID_HOME`, with platform 35), an
NDK (`ANDROID_NDK_HOME`, or the newest in the SDK),
[cargo-ndk](https://github.com/bbqsrc/cargo-ndk), Gradle 8.9 or newer,
CMake, Ninja, a JDK 17 or newer and the Rust target
(`rustup target add aarch64-linux-android`). Each run writes a fresh
Gradle project to `target/smitten-android/`; there is no Android project
to keep in the game.

The app uses the same `name`, `identifier` and `icon` as the macOS app,
and the package's version. The rest is set here:

```toml
[package.metadata.smitten.android]
orientation = "landscape" # or "portrait" or "any"; landscape is the default
min-sdk = 26              # the oldest Android it installs on, the default
version-code = 7          # orders updates; made from the version if unset
features = ["touch"]      # the game's features to build with
```

The game is built without its default features, since they may link SDL
into the game, which Android's SDL cannot work with; list the ones it needs
in `features`. `--abi x86_64` builds for the emulator instead of phones
(repeat it for both).

Without a keystore the APK is signed with the debug key: it installs, but
a later build signed with another key will not install over it. Sign
releases with your own key:

```sh
keytool -genkeypair -keystore game.jks -alias game -keyalg RSA -validity 10000
SMITTEN_ANDROID_KEYSTORE_PASSWORD=... SMITTEN_ANDROID_KEY_ALIAS=game \
  cargo smitten package --android --keystore game.jks
```

`SMITTEN_ANDROID_KEY_PASSWORD` is the key's password, when it differs from
the keystore's, and `SMITTEN_ANDROID_KEYSTORE` stands in for `--keystore`
in CI.
