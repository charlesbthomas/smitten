//! Packaging for Android: the game built as a library for each ABI beside
//! SDL's (`libmain.so` and `libSDL3.so`), and an APK around them made by
//! Gradle from SDL's Java side and a small Activity of Smitten's that copies
//! the game's assets out on first launch.
//!
//! The Gradle project is written fresh into the target folder on every
//! run from the templates in `android/`, so a game keeps no Android
//! project of its own: what it can change is in
//! `[package.metadata.smitten.android]`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;

/// The Android API level the APK is built against and targets.
pub const COMPILE_SDK: u32 = 35;

/// The oldest Android the APK installs on unless the game says otherwise:
/// 8.0, the first with Vulkan on every device, which SDL's GPU API draws
/// with.
pub const DEFAULT_MIN_SDK: u32 = 26;

/// A processor family an APK carries the game's code for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Abi {
    /// 64-bit ARM: nearly every phone and tablet.
    Arm64,
    /// 32-bit ARM: old phones.
    Arm32,
    /// 64-bit x86: the emulator on a PC.
    X86_64,
    /// 32-bit x86: old emulators.
    X86,
}

impl Abi {
    /// Android's name for it, as `jniLibs` folders and cargo-ndk use.
    pub fn name(self) -> &'static str {
        match self {
            Abi::Arm64 => "arm64-v8a",
            Abi::Arm32 => "armeabi-v7a",
            Abi::X86_64 => "x86_64",
            Abi::X86 => "x86",
        }
    }

    /// Rust's target triple for it.
    pub fn rust_target(self) -> &'static str {
        match self {
            Abi::Arm64 => "aarch64-linux-android",
            Abi::Arm32 => "armv7-linux-androideabi",
            Abi::X86_64 => "x86_64-linux-android",
            Abi::X86 => "i686-linux-android",
        }
    }
}

impl FromStr for Abi {
    type Err = String;

    fn from_str(name: &str) -> Result<Abi, String> {
        [Abi::Arm64, Abi::Arm32, Abi::X86_64, Abi::X86]
            .into_iter()
            .find(|abi| abi.name() == name)
            .ok_or_else(|| {
                format!("`{name}` is not an Android ABI (arm64-v8a, armeabi-v7a, x86_64 or x86)")
            })
    }
}

/// Which ways up the game can be held.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Orientation {
    /// Landscape, either way up: most games.
    #[default]
    Landscape,
    /// Portrait, either way up.
    Portrait,
    /// Any way the player turns it.
    Any,
}

impl Orientation {
    /// The manifest's `android:screenOrientation` for it.
    fn manifest_value(self) -> &'static str {
        match self {
            Orientation::Landscape => "sensorLandscape",
            Orientation::Portrait => "sensorPortrait",
            Orientation::Any => "unspecified",
        }
    }
}

impl FromStr for Orientation {
    type Err = String;

    fn from_str(name: &str) -> Result<Orientation, String> {
        match name {
            "landscape" => Ok(Orientation::Landscape),
            "portrait" => Ok(Orientation::Portrait),
            "any" => Ok(Orientation::Any),
            _ => Err(format!(
                "`orientation` must be \"landscape\", \"portrait\" or \"any\", not `{name}`"
            )),
        }
    }
}

/// What the app says about itself.
#[derive(Debug, Clone, PartialEq)]
pub struct AppInfo {
    /// The name under the app's icon.
    pub name: String,
    /// The application id Android tells apps apart by, such as
    /// `com.example.pong`.
    pub identifier: String,
    /// The version players see, such as `0.4.0`.
    pub version_name: String,
    /// The number that orders versions: an update must not be lower.
    pub version_code: u32,
    pub min_sdk: u32,
    pub orientation: Orientation,
}

/// The settings in `[package.metadata.smitten.android]`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub orientation: Orientation,
    pub min_sdk: Option<u32>,
    pub version_code: Option<u32>,
    /// The game's own features to build with. Its default features are
    /// left off, since they may link SDL into the game, which Android's
    /// SDL cannot work with.
    pub features: Vec<String>,
}

impl Settings {
    /// Reads `[package.metadata.smitten.android]`, or null.
    pub fn from_metadata(table: &serde_json::Value) -> Result<Settings, String> {
        let bad = |key: &str, what: &str| {
            format!("`{key}` in [package.metadata.smitten.android] must be {what}")
        };
        let number = |key: &str| -> Result<Option<u32>, String> {
            match &table[key] {
                serde_json::Value::Null => Ok(None),
                value => value
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .map(Some)
                    .ok_or_else(|| bad(key, "a whole number")),
            }
        };
        if !(table.is_object() || table.is_null()) {
            return Err("[package.metadata.smitten.android] must be a table".to_string());
        }
        let orientation = match &table["orientation"] {
            serde_json::Value::Null => Orientation::default(),
            serde_json::Value::String(name) => name.parse()?,
            _ => return Err(bad("orientation", "a string")),
        };
        let features = match &table["features"] {
            serde_json::Value::Null => Vec::new(),
            serde_json::Value::Array(list) => list
                .iter()
                .map(|feature| {
                    feature
                        .as_str()
                        .map(str::to_string)
                        .ok_or_else(|| bad("features", "a list of feature names"))
                })
                .collect::<Result<_, _>>()?,
            _ => return Err(bad("features", "a list of feature names")),
        };
        Ok(Settings {
            orientation,
            min_sdk: number("min-sdk")?,
            version_code: number("version-code")?,
            features,
        })
    }
}

/// A version code from a version: `1.2.3` is 1002003, so each release
/// counts higher than the last. A pre-release counts as its release.
pub fn version_code(version: &str) -> u32 {
    let mut parts = version
        .split(['-', '+'])
        .next()
        .unwrap_or_default()
        .split('.')
        .map(|part| part.parse::<u32>().unwrap_or(0));
    let mut next = || parts.next().unwrap_or(0).min(999);
    let (major, minor, patch) = (next(), next(), next());
    (major * 1_000_000 + minor * 1_000 + patch).max(1)
}

/// How the APK is signed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Signing {
    /// The keystore holding the release key. Its passwords and the key's
    /// name come from `SMITTEN_ANDROID_KEYSTORE_PASSWORD`,
    /// `SMITTEN_ANDROID_KEY_ALIAS` and `SMITTEN_ANDROID_KEY_PASSWORD`
    /// (the keystore's password if unset), read by Gradle as it signs.
    /// Without one the APK is signed with the debug key: it installs, but
    /// a later build signed another way will not install over it.
    pub keystore: Option<PathBuf>,
}

/// The fixed files of the Gradle project: each one's path in the project
/// and its text.
const FIXED_FILES: [(&str, &str); 5] = [
    (
        "settings.gradle",
        include_str!("../android/settings.gradle"),
    ),
    ("build.gradle", include_str!("../android/build.gradle")),
    (
        "gradle.properties",
        include_str!("../android/gradle.properties"),
    ),
    (
        "app/src/main/res/values/styles.xml",
        include_str!("../android/styles.xml"),
    ),
    (
        "app/src/main/java/org/smitten/app/SmittenActivity.java",
        include_str!("../android/SmittenActivity.java"),
    ),
];

/// The launcher icon's size in pixels at each screen density.
const ICON_SIZES: [(&str, u32); 5] = [
    ("mdpi", 48),
    ("hdpi", 72),
    ("xhdpi", 96),
    ("xxhdpi", 144),
    ("xxxhdpi", 192),
];

/// Puts `values` into `template` in place of each `{{key}}`.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    values
        .iter()
        .fold(template.to_string(), |text, (key, value)| {
            text.replace(&format!("{{{{{key}}}}}"), value)
        })
}

/// Text made safe to sit inside an XML element or a quoted attribute.
fn xml_escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "\\'")
}

/// Text made safe to sit inside a Groovy string in single quotes.
fn groovy_escaped(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\'', "\\'")
}

/// The app's `AndroidManifest.xml`.
pub fn manifest(info: &AppInfo) -> String {
    fill(
        include_str!("../android/AndroidManifest.xml"),
        &[("orientation", info.orientation.manifest_value())],
    )
}

/// The app's `strings.xml`, which names it.
pub fn strings(info: &AppInfo) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    \
         <string name=\"app_name\">{}</string>\n</resources>\n",
        xml_escaped(&info.name)
    )
}

/// The app's `build.gradle`.
pub fn app_gradle(info: &AppInfo, signing: &Signing) -> String {
    let (configs, config) = match &signing.keystore {
        Some(keystore) => (
            format!(
                "    signingConfigs {{\n        release {{\n            \
                 storeFile file('{}')\n            \
                 storePassword System.getenv('SMITTEN_ANDROID_KEYSTORE_PASSWORD')\n            \
                 keyAlias System.getenv('SMITTEN_ANDROID_KEY_ALIAS')\n            \
                 keyPassword System.getenv('SMITTEN_ANDROID_KEY_PASSWORD') ?: \
                 System.getenv('SMITTEN_ANDROID_KEYSTORE_PASSWORD')\n        }}\n    }}\n",
                groovy_escaped(&keystore.to_string_lossy())
            ),
            "release",
        ),
        None => (String::new(), "debug"),
    };
    fill(
        include_str!("../android/app.build.gradle"),
        &[
            ("identifier", &groovy_escaped(&info.identifier)),
            ("compile_sdk", &COMPILE_SDK.to_string()),
            ("min_sdk", &info.min_sdk.to_string()),
            ("version_code", &info.version_code.to_string()),
            ("version_name", &groovy_escaped(&info.version_name)),
            ("signing_configs", &configs),
            ("signing_config", config),
        ],
    )
}

/// Whether `identifier` can be an Android application id: two or more
/// parts split by dots, each a letter followed by letters, digits or `_`.
pub fn valid_identifier(identifier: &str) -> bool {
    let parts: Vec<&str> = identifier.split('.').collect();
    parts.len() >= 2
        && parts.iter().all(|part| {
            let mut chars = part.chars();
            chars.next().is_some_and(|c| c.is_ascii_alphabetic())
                && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}

/// The launcher icons, each one's path in the project and its PNG.
pub fn icons(png: &[u8]) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let image = image::load_from_memory(png)
        .map_err(|error| format!("could not read the icon: {error}"))?;
    ICON_SIZES
        .iter()
        .map(|(density, size)| {
            let mut out = std::io::Cursor::new(Vec::new());
            image
                .resize_exact(*size, *size, image::imageops::FilterType::Lanczos3)
                .write_to(&mut out, image::ImageFormat::Png)
                .map_err(|error| format!("could not make the icon: {error}"))?;
            let path = PathBuf::from(format!("app/src/main/res/mipmap-{density}/ic_launcher.png"));
            Ok((path, out.into_inner()))
        })
        .collect()
}

/// The tools a build needs, found on this machine.
#[derive(Debug)]
pub struct Toolchain {
    /// The Android SDK.
    pub sdk: PathBuf,
    /// The NDK in it that builds the game.
    pub ndk: PathBuf,
}

impl Toolchain {
    /// Finds the SDK from `ANDROID_HOME` (or `ANDROID_SDK_ROOT`) and the
    /// NDK from `ANDROID_NDK_HOME`, else the newest in the SDK, and checks
    /// for cargo-ndk and Gradle.
    pub fn find(var: impl Fn(&str) -> Option<String>) -> Result<Toolchain, String> {
        let sdk = var("ANDROID_HOME")
            .or_else(|| var("ANDROID_SDK_ROOT"))
            .map(PathBuf::from)
            .ok_or("set ANDROID_HOME to the Android SDK (with platform 35 and its build tools)")?;
        let ndk = match var("ANDROID_NDK_HOME") {
            Some(ndk) => PathBuf::from(ndk),
            None => newest_ndk(&sdk.join("ndk")).ok_or_else(|| {
                format!(
                    "no NDK in {}; install one with sdkmanager, or set ANDROID_NDK_HOME",
                    sdk.join("ndk").display()
                )
            })?,
        };
        let runs = |program: &str, arg: &str| {
            Command::new(program)
                .arg(arg)
                .output()
                .is_ok_and(|output| output.status.success())
        };
        if !runs("cargo-ndk", "--version") {
            return Err(
                "cargo-ndk was not found; install it with `cargo install cargo-ndk`".into(),
            );
        }
        if !runs("gradle", "--version") {
            return Err("Gradle was not found; install Gradle 8.9 or newer".into());
        }
        Ok(Toolchain { sdk, ndk })
    }

    /// The NDK's `llvm-strip`, which takes the symbols out of the
    /// libraries.
    fn strip(&self) -> Result<PathBuf, String> {
        let prebuilt = self.ndk.join("toolchains/llvm/prebuilt");
        fs::read_dir(&prebuilt)
            .map_err(|error| format!("could not read {}: {error}", prebuilt.display()))?
            .filter_map(Result::ok)
            .map(|host| host.path().join("bin/llvm-strip"))
            .find(|strip| strip.exists() || strip.with_extension("exe").exists())
            .ok_or_else(|| format!("no llvm-strip in {}", prebuilt.display()))
    }
}

/// The newest NDK in `folder`, by its version-numbered name.
fn newest_ndk(folder: &Path) -> Option<PathBuf> {
    let version = |path: &PathBuf| -> Vec<u32> {
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    fs::read_dir(folder)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .max_by_key(version)
}

/// What to build and where.
pub struct Build<'a> {
    pub package: &'a str,
    /// The package's library, which calls `smitten::android_main!`.
    pub library: &'a str,
    pub target_directory: &'a Path,
    pub settings: &'a Settings,
    pub abis: &'a [Abi],
    pub toolchain: &'a Toolchain,
}

impl Build<'_> {
    /// Builds the game and SDL for each ABI into `jni_libs`, as
    /// `<abi>/libmain.so` and `<abi>/libSDL3.so`, without their symbols.
    pub fn libraries(&self, jni_libs: &Path) -> Result<(), String> {
        let strip = self.toolchain.strip()?;
        if jni_libs.exists() {
            fs::remove_dir_all(jni_libs)
                .map_err(|error| format!("could not clear {}: {error}", jni_libs.display()))?;
        }
        let min_sdk = self.settings.min_sdk.unwrap_or(DEFAULT_MIN_SDK);
        let mut features = vec!["smitten/sdl-from-source".to_string()];
        features.extend(self.settings.features.iter().cloned());
        for abi in self.abis {
            let mut cargo = super::package::cargo();
            cargo.args(["ndk", "-t", abi.name(), "-P", &min_sdk.to_string()]);
            cargo.args(["rustc", "--release", "-p", self.package, "--lib"]);
            cargo.args(["--crate-type", "cdylib", "--no-default-features"]);
            cargo.args(["--features", &features.join(",")]);
            // SDL is built with CMake, by the NDK's toolchain file.
            cargo.env(
                "CMAKE_TOOLCHAIN_FILE",
                self.toolchain
                    .ndk
                    .join("build/cmake/android.toolchain.cmake"),
            );
            cargo.env("CMAKE_GENERATOR", "Ninja");
            cargo.env("ANDROID_NDK_HOME", &self.toolchain.ndk);
            cargo.env("ANDROID_HOME", &self.toolchain.sdk);
            let status = cargo
                .status()
                .map_err(|error| format!("could not run cargo ndk: {error}"))?;
            if !status.success() {
                return Err(format!(
                    "the build for {} failed (it needs CMake and Ninja, and `rustup target add {}`)",
                    abi.name(),
                    abi.rust_target()
                ));
            }

            let release = self
                .target_directory
                .join(abi.rust_target())
                .join("release");
            let game = release.join(format!("lib{}.so", self.library.replace('-', "_")));
            check_entry(&game)?;
            let folder = jni_libs.join(abi.name());
            fs::create_dir_all(&folder)
                .map_err(|error| format!("could not create {}: {error}", folder.display()))?;
            for (from, name) in [
                (game, "libmain.so"),
                (release.join("libSDL3.so"), "libSDL3.so"),
            ] {
                let to = folder.join(name);
                fs::copy(&from, &to)
                    .map_err(|error| format!("could not copy {}: {error}", from.display()))?;
                // without their symbols the libraries are a third the size
                let stripped = Command::new(&strip)
                    .arg("--strip-unneeded")
                    .arg(&to)
                    .status()
                    .is_ok_and(|status| status.success());
                if !stripped {
                    return Err(format!("could not strip {}", to.display()));
                }
            }
        }
        Ok(())
    }
}

/// Checks the built library has `SDL_main`, which SDL's Java side calls:
/// a game without `smitten::android_main!` builds fine but cannot start.
fn check_entry(library: &Path) -> Result<(), String> {
    let bytes = fs::read(library)
        .map_err(|error| format!("could not read {}: {error}", library.display()))?;
    let wanted = b"SDL_main\0";
    if bytes.windows(wanted.len()).any(|window| window == wanted) {
        Ok(())
    } else {
        Err(format!(
            "{} has no SDL_main for Android to start the game with. Add \
             `smitten::android_main!(run);` to the game's library, naming \
             the function that runs it.",
            library.display()
        ))
    }
}

/// The folder of SDL's Java side (`org/libsdl/app`) in the SDL source the
/// game builds, so it always matches the SDL in `libSDL3.so`: found
/// through `cargo metadata` as the `sdl3-src` package.
pub fn sdl_java(metadata: &serde_json::Value) -> Result<PathBuf, String> {
    let packages = metadata["packages"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let manifest = packages
        .iter()
        .find(|package| package["name"] == "sdl3-src")
        .and_then(|package| package["manifest_path"].as_str())
        .ok_or("the game does not build SDL from source (no sdl3-src package was found)")?;
    let java = Path::new(manifest)
        .parent()
        .unwrap_or(Path::new("."))
        .join("SDL/android-project/app/src/main/java/org/libsdl/app");
    if java.is_dir() {
        Ok(java)
    } else {
        Err(format!("SDL's Java side is not at {}", java.display()))
    }
}

/// Writes the Gradle project into `project`: the templates, the icons,
/// SDL's Java side from `sdl_java`, and the files to ship (each its path on
/// disk and its path in the game's folder). The libraries go in
/// `project/jniLibs` (see [`Build::libraries`]); Gradle finds the SDK by
/// `ANDROID_HOME`.
pub fn write_project(
    project: &Path,
    info: &AppInfo,
    signing: &Signing,
    icon_png: &[u8],
    sdl_java: &Path,
    files: &[(PathBuf, PathBuf)],
) -> Result<(), String> {
    let describe = |action: &str, path: &Path, error: std::io::Error| {
        format!("could not {action} {}: {error}", path.display())
    };
    let main = project.join("app/src/main");
    // what a game no longer ships must not linger from an earlier build
    for stale in [main.join("assets"), main.join("java"), main.join("res")] {
        if stale.exists() {
            fs::remove_dir_all(&stale).map_err(|error| describe("clear", &stale, error))?;
        }
    }
    let mut written: Vec<(PathBuf, Vec<u8>)> = FIXED_FILES
        .iter()
        .map(|(path, text)| (PathBuf::from(path), text.as_bytes().to_vec()))
        .collect();
    written.push((
        "app/build.gradle".into(),
        app_gradle(info, signing).into_bytes(),
    ));
    written.push((
        "app/src/main/AndroidManifest.xml".into(),
        manifest(info).into_bytes(),
    ));
    written.push((
        "app/src/main/res/values/strings.xml".into(),
        strings(info).into_bytes(),
    ));
    written.extend(icons(icon_png)?);
    for (path, bytes) in written {
        let path = project.join(path);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(|error| describe("create", folder, error))?;
        }
        fs::write(&path, bytes).map_err(|error| describe("write", &path, error))?;
    }

    let java = main.join("java/org/libsdl/app");
    fs::create_dir_all(&java).map_err(|error| describe("create", &java, error))?;
    for entry in fs::read_dir(sdl_java).map_err(|error| describe("read", sdl_java, error))? {
        let from = entry
            .map_err(|error| describe("read", sdl_java, error))?
            .path();
        if from
            .extension()
            .is_some_and(|extension| extension == "java")
        {
            let to = java.join(from.file_name().unwrap_or_default());
            fs::copy(&from, &to).map_err(|error| describe("copy", &from, error))?;
        }
    }

    // The Activity copies the APK's game/ folder out and runs the game
    // from it.
    let game = main.join("assets/game");
    crate::assets::copy_entries(files, &game)
        .map_err(|error| describe("copy files into", &game, error))?;

    Ok(())
}

/// Runs Gradle on `project`, returning the APK it made.
pub fn assemble(project: &Path, toolchain: &Toolchain) -> Result<PathBuf, String> {
    let status = Command::new("gradle")
        .args(["-q", "-p"])
        .arg(project)
        .arg("assembleRelease")
        .env("ANDROID_HOME", &toolchain.sdk)
        .status()
        .map_err(|error| format!("could not run Gradle: {error}"))?;
    if !status.success() {
        return Err("Gradle could not make the APK".to_string());
    }
    Ok(project.join("app/build/outputs/apk/release/app-release.apk"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> AppInfo {
        AppInfo {
            name: "Ham & Eggs".to_string(),
            identifier: "com.example.ham_eggs".to_string(),
            version_name: "0.4.0".to_string(),
            version_code: 4000,
            min_sdk: 26,
            orientation: Orientation::Landscape,
        }
    }

    #[test]
    fn abis_go_by_androids_names() {
        assert_eq!("arm64-v8a".parse(), Ok(Abi::Arm64));
        assert_eq!(
            "x86_64".parse::<Abi>().unwrap().rust_target(),
            "x86_64-linux-android"
        );
        assert!("arm64".parse::<Abi>().is_err());
    }

    #[test]
    fn settings_are_read_from_the_metadata() {
        let table = serde_json::json!({
            "orientation": "portrait",
            "min-sdk": 28,
            "version-code": 12,
            "features": ["hard-mode"],
        });
        assert_eq!(
            Settings::from_metadata(&table).unwrap(),
            Settings {
                orientation: Orientation::Portrait,
                min_sdk: Some(28),
                version_code: Some(12),
                features: vec!["hard-mode".to_string()],
            }
        );
        assert_eq!(
            Settings::from_metadata(&serde_json::Value::Null).unwrap(),
            Settings::default()
        );
        let bad = serde_json::json!({ "orientation": "sideways" });
        assert!(
            Settings::from_metadata(&bad)
                .unwrap_err()
                .contains("orientation")
        );
        let bad = serde_json::json!({ "min-sdk": "26" });
        assert!(
            Settings::from_metadata(&bad)
                .unwrap_err()
                .contains("min-sdk")
        );
    }

    #[test]
    fn each_release_has_a_higher_version_code() {
        assert_eq!(version_code("0.4.0"), 4000);
        assert_eq!(version_code("1.2.3"), 1_002_003);
        assert_eq!(version_code("0.2.0-alpha.20"), 2000);
        assert!(version_code("0.4.1") > version_code("0.4.0"));
        assert!(version_code("0.0.0") >= 1);
    }

    #[test]
    fn the_manifest_holds_the_orientation() {
        assert!(manifest(&info()).contains("android:screenOrientation=\"sensorLandscape\""));
        let any = AppInfo {
            orientation: Orientation::Any,
            ..info()
        };
        assert!(manifest(&any).contains("android:screenOrientation=\"unspecified\""));
        assert!(!manifest(&info()).contains("{{"));
    }

    #[test]
    fn the_name_is_escaped() {
        assert!(strings(&info()).contains(">Ham &amp; Eggs<"));
    }

    #[test]
    fn the_gradle_build_signs_with_the_debug_key_or_a_keystore() {
        let debug = app_gradle(&info(), &Signing::default());
        assert!(debug.contains("applicationId 'com.example.ham_eggs'"));
        assert!(debug.contains("versionCode 4000"));
        assert!(debug.contains("signingConfig signingConfigs.debug"));
        assert!(!debug.contains("{{"));
        let release = app_gradle(
            &info(),
            &Signing {
                keystore: Some(PathBuf::from("/keys/game.jks")),
            },
        );
        assert!(release.contains("storeFile file('/keys/game.jks')"));
        assert!(release.contains("signingConfig signingConfigs.release"));
        // the passwords stay out of the files
        assert!(release.contains("System.getenv('SMITTEN_ANDROID_KEYSTORE_PASSWORD')"));
    }

    #[test]
    fn application_ids_are_checked() {
        assert!(valid_identifier("com.example.pong"));
        assert!(!valid_identifier("pong"));
        assert!(!valid_identifier("com.example.my-game"));
        assert!(!valid_identifier("com.1example.pong"));
    }

    #[test]
    fn icons_are_made_for_every_density() {
        let icons = icons(crate::macos::DEFAULT_ICON).unwrap();
        assert_eq!(icons.len(), ICON_SIZES.len());
        let (path, png) = &icons[0];
        assert!(path.ends_with("mipmap-mdpi/ic_launcher.png"));
        let image = image::load_from_memory(png).unwrap();
        assert_eq!((image.width(), image.height()), (48, 48));
    }
}
