use std::path::PathBuf;

use crate::FullscreenType;

/// Startup settings: the window, the save directory and the screen.
///
/// Modules are switched on and off with Cargo features of the `smitten`
/// crate: turn off `physics` or `video` to leave those modules out of the
/// build. The other modules are small enough to always include.
#[derive(Debug, Clone)]
pub struct Config {
    /// Window title.
    pub title: String,
    /// Window width in units. See [`Config::dpi_scaling`].
    pub width: u32,
    /// Window height in units.
    pub height: u32,
    /// Whether sizes and positions are measured in units that look the same
    /// size on every display. On an ordinary display a unit is one pixel.
    /// On a high-DPI display it is more, so an 800 by 600 game still looks
    /// 800 by 600 and is simply drawn sharper.
    ///
    /// Turn it off to work in raw pixels instead.
    pub dpi_scaling: bool,
    /// A fixed size the game is designed for, as `(width, height)`. The
    /// game then always draws in a space of exactly that size, and Smitten
    /// scales the picture to the window and adds black bars where the
    /// shapes differ. The mouse position is reported in the same space.
    pub design_size: Option<(u32, u32)>,
    /// How the picture is scaled to the window when [`Config::design_size`]
    /// is set.
    pub design_scaling: Scaling,
    /// Whether the user can resize the window.
    pub resizable: bool,
    /// Whether the game starts filling the whole screen. It can be changed
    /// while the game runs.
    pub fullscreen: bool,
    /// How the game fills the screen when [`Config::fullscreen`] is on.
    pub fullscreen_type: FullscreenType,
    /// Whether the window has no title bar or frame.
    pub borderless: bool,
    /// The smallest width in units the user can shrink a resizable window
    /// to. The default is 1.
    pub min_width: u32,
    /// The smallest height in units.
    pub min_height: u32,
    /// Which display the window opens on, counted from 0 in the order the
    /// system lists them. A display that is not connected falls back to the
    /// first.
    pub display: u32,
    /// Where the window's top-left corner goes, in desktop coordinates from
    /// the top-left of [`Config::display`]. When `None`,
    /// [`Config::centered`] decides.
    pub position: Option<(i32, i32)>,
    /// Whether the window opens in the middle of its display when no
    /// [`Config::position`] is given.
    pub centered: bool,
    /// An image file to use as the window's icon, looked up like any other
    /// asset. When `None`, the platform's default icon is used.
    pub icon: Option<PathBuf>,
    /// Names the game's save directory. When `None`, the executable's name
    /// is used.
    pub identity: Option<String>,
    /// Whether the asset directory is searched before the save directory,
    /// Off by default, so a file the game saved overrides a shipped file
    /// with the same name.
    pub append_identity: bool,
    /// Whether to open a console window for the game's printed output on
    /// Windows. It matters for a game built with `#![windows_subsystem =
    /// "windows"]`, which otherwise has nowhere to print. When the game was
    /// started from a console, that console is used instead of a new one.
    /// Other platforms ignore it.
    pub console: bool,
    /// Whether presentation waits for the display's vertical sync.
    pub vsync: bool,
    /// How many samples each pixel of the screen holds, to smooth the edges
    /// of shapes and images. 0 or 1 is none; 2, 4 and 8 are common. The GPU
    /// may give fewer than asked for.
    pub msaa: u32,
    /// How many bits the screen's depth buffer has: 16, 24 or 32, the last
    /// floating-point. `None` gives the smallest the GPU allows. The
    /// default is `Some(24)`, so 3D meshes drawn with depth testing work
    /// out of the box. Canvases have depth buffers of their own, or a depth
    /// canvas's.
    pub depth: Option<u8>,
    /// Whether the screen has a stencil buffer. On by default. Without one,
    /// stencil drawing and tests on the screen do nothing.
    pub stencil: bool,
    /// Whether colors are blended in linear light. Gradients, blending and
    /// lighting then come out physically right. Images and canvases are
    /// stored sRGB-encoded, and colors from `set_color` and vertex colors
    /// are converted to linear light when they are drawn, so a game looks
    /// the same apart from the blending. Off by default. If the display
    /// cannot do it, the game runs without; `graphics::is_gamma_correct`
    /// says which.
    pub gamma_correct: bool,
    /// Whether images, shaders, fonts and sounds are loaded again when
    /// their files change on disk while the game runs. On by default in debug builds, so
    /// `cargo run` picks up edits, and off in release builds.
    pub hot_reload: bool,
    /// Whether a finger on a touch screen is also reported as the mouse:
    /// the first finger moves the pointer and presses its left button. On
    /// by default, so a game that only needs taps can use the mouse
    /// callbacks alone. Turn it off for a game that reads the touch
    /// callbacks itself, so a finger is not seen twice.
    pub touch_as_mouse: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title: "Untitled".to_string(),
            width: 800,
            height: 600,
            resizable: false,
            dpi_scaling: true,
            design_size: None,
            design_scaling: Scaling::default(),
            fullscreen: false,
            fullscreen_type: FullscreenType::Desktop,
            borderless: false,
            min_width: 1,
            min_height: 1,
            display: 0,
            position: None,
            centered: true,
            icon: None,
            identity: None,
            append_identity: false,
            console: false,
            vsync: true,
            msaa: 0,
            depth: Some(24),
            stencil: true,
            gamma_correct: false,
            hot_reload: cfg!(debug_assertions),
            touch_as_mouse: true,
        }
    }
}

/// How a game with a [`Config::design_size`] is fitted to the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Scaling {
    /// Scale smoothly to the largest size that fits. Everything is drawn
    /// at the window's full resolution, so shapes, text and large images
    /// stay sharp. Good for games with high-resolution art.
    #[default]
    Fit,
    /// Draw at exactly the design size, one pixel per unit, then enlarge
    /// the result by a whole number with hard pixel edges. Good for pixel
    /// art, where every game pixel must stay a perfect square.
    PixelPerfect,
}
