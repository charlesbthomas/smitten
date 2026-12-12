//! The boundary between Smitten's public API and a platform.
//!
//! Everything a game sees is written once against [`Backend`]. Each platform
//! family provides one implementation in its own crate: `smitten-sdl` covers
//! desktop, mobile and consoles, and a web backend can be added later
//! without touching the public modules. No type from a platform library may
//! cross this boundary.
//!
//! Games never use this module. It is public only so backend crates can
//! implement it.

use std::path::PathBuf;

use crate::{
    BlendAlphaMode, BlendMode, Color, CompareMode, Cursor, DepthMode, DisplayOrientation, Filter,
    FullscreenType, GamepadAxis, GamepadButton, GamepadSensor, JoystickHat, JoystickId,
    JoystickInfo, Key, MessageBoxKind, MouseButton, PixelFormat, PowerInfo, StencilMode, TouchId,
    VertexWinding, WindowState, Wrap,
};

/// What [`Backend::create_render_target_with`] makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderTargetDesc {
    pub width: u32,
    pub height: u32,
    /// A format that [`Backend::supports_pixel_format`] allows for render
    /// targets. A depth format makes a depth target, which is named as a
    /// [`Pass::depth_target`] rather than a [`Pass::target`]; it must be
    /// flat and have no mipmaps.
    pub format: PixelFormat,
    /// `None` for no mipmaps. With `Some(true)` they are made again
    /// whenever a frame has drawn to the target, and with `Some(false)`
    /// only by [`Backend::generate_mipmaps`]. They start out blended as
    /// those of `create_mipmapped_texture` do.
    pub mipmaps: Option<bool>,
    /// Above 1, it is multisampled with as many samples per pixel as the
    /// GPU allows up to this. Only a [`TextureKind::Flat`] target can be.
    pub samples: u32,
    /// What shape of texture it is.
    pub kind: TextureKind,
    /// How many layers an array target has, or how deep a volume target
    /// is. A cube has 6, and a flat target 1.
    pub layers: u32,
    /// Whether shaders can sample it as well as draw to it. Only depth
    /// targets can be made unreadable, which some GPUs need for some depth
    /// formats; a multisampled depth target must be. Color targets are
    /// always readable.
    pub readable: bool,
}

impl RenderTargetDesc {
    /// An RGBA8 target with no mipmaps or multisampling.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            format: PixelFormat::Rgba8,
            mipmaps: None,
            samples: 1,
            kind: TextureKind::Flat,
            layers: 1,
            readable: true,
        }
    }
}

/// Which part of a render target a pass draws to: one layer of an array
/// target, one face of a cube (in the order +x, -x, +y, -y, +z, -z), or
/// one slice of a volume, at one mipmap level. Zero for both is the whole
/// of a flat target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TargetSlice {
    pub layer: u32,
    pub mipmap: u32,
}

/// Something that happened on the platform since the last poll.
#[derive(Debug, Clone, PartialEq)]
pub enum BackendEvent {
    /// The user or the system asked the game to close.
    Quit,
    /// The drawable size changed, in pixels.
    Resized {
        width: u32,
        height: u32,
    },
    KeyDown {
        key: Key,
        is_repeat: bool,
    },
    KeyUp {
        key: Key,
    },
    /// Text the user typed, after keyboard layout and input methods.
    TextInput(String),
    /// Text an input method is still composing, before it is typed.
    /// `start` and `length` select the part being edited, in characters.
    TextEdited {
        text: String,
        start: usize,
        length: usize,
    },
    /// The pointer moved to `(x, y)` in pixels, by `(dx, dy)`.
    MouseMoved {
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
    },
    /// `presses` is 1 for a single click, 2 for a double click, and so on.
    MousePressed {
        x: f32,
        y: f32,
        button: MouseButton,
        presses: u32,
    },
    MouseReleased {
        x: f32,
        y: f32,
        button: MouseButton,
        presses: u32,
    },
    /// The wheel moved. Positive `dy` is away from the user.
    WheelMoved {
        dx: f32,
        dy: f32,
    },
    /// A finger touched the screen at `(x, y)` in pixels. `pressure` runs
    /// from 0.0 to 1.0, and is 1.0 on screens that cannot measure it.
    TouchPressed {
        id: TouchId,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
    },
    /// A finger on the screen moved to `(x, y)` in pixels, by `(dx, dy)`.
    TouchMoved {
        id: TouchId,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
    },
    /// A finger left the screen, or the system took the touch away.
    TouchReleased {
        id: TouchId,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
    },
    /// Any joystick, gamepad or not, was connected.
    JoystickAdded {
        id: JoystickId,
        info: JoystickInfo,
    },
    JoystickRemoved {
        id: JoystickId,
    },
    GamepadPressed {
        id: JoystickId,
        button: GamepadButton,
    },
    GamepadReleased {
        id: JoystickId,
        button: GamepadButton,
    },
    GamepadAxis {
        id: JoystickId,
        axis: GamepadAxis,
        value: f32,
    },
    /// A raw joystick button went down. Buttons count from 0.
    JoystickPressed {
        id: JoystickId,
        button: usize,
    },
    JoystickReleased {
        id: JoystickId,
        button: usize,
    },
    /// A raw joystick axis moved, to a value from -1.0 to 1.0.
    JoystickAxis {
        id: JoystickId,
        axis: usize,
        value: f32,
    },
    /// A joystick hat changed direction.
    JoystickHat {
        id: JoystickId,
        hat: usize,
        direction: JoystickHat,
    },
    /// The window started or stopped receiving the keyboard.
    Focus(bool),
    /// The pointer entered or left the window.
    MouseFocus(bool),
    /// The window was shown, or was hidden or minimized.
    Visible(bool),
    /// A file was dropped on the window at `(x, y)` in pixels. `path` is
    /// absolute.
    FileDropped {
        path: PathBuf,
        x: f32,
        y: f32,
    },
    /// A directory was dropped on the window at `(x, y)` in pixels.
    /// `path` is absolute.
    DirectoryDropped {
        path: PathBuf,
        x: f32,
        y: f32,
    },
    /// The system is running out of memory and the game should free what
    /// it can, or it may be closed.
    LowMemory,
    /// The display the window is on turned to a new orientation.
    DisplayRotated(DisplayOrientation),
}

/// A corner of a triangle, in pixels from the top-left of the drawable.
///
/// The layout is part of the contract: backends upload slices of this type
/// to the GPU unchanged.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub position: [f32; 2],
    /// Texture coordinate from 0.0 to 1.0.
    pub uv: [f32; 2],
    /// Multiplied with the texture color. Alpha is not premultiplied.
    pub color: [f32; 4],
}

/// A handle to a texture owned by a backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);

/// A handle to a GPU buffer owned by a backend, holding vertices or
/// indices that stay on the GPU between frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BufferId(pub u32);

/// What a GPU buffer holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BufferUsage {
    /// Vertices laid out as a [`VertexLayout`] says.
    Vertex,
    /// Indices into vertex buffers, as [`IndexDataType`] says.
    Index,
}

/// How the indices in an index buffer are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IndexDataType {
    /// Two bytes each, for up to 65,536 vertices.
    U16,
    /// Four bytes each.
    #[default]
    U32,
}

impl IndexDataType {
    /// How many bytes one index takes.
    pub fn size(self) -> u32 {
        match self {
            IndexDataType::U16 => 2,
            IndexDataType::U32 => 4,
        }
    }
}

/// How the values of a vertex attribute are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VertexDataType {
    /// 32-bit floats.
    Float,
    /// Bytes standing for 0.0 to 1.0. Good for colors.
    UNorm8,
    /// 16-bit numbers standing for 0.0 to 1.0.
    UNorm16,
}

impl VertexDataType {
    /// How many bytes an attribute of this type with `components` values
    /// takes in a vertex. Bytes and 16-bit numbers are padded to a whole
    /// number of four bytes, as the GPU reads them in twos or fours.
    pub fn size(self, components: u8) -> u32 {
        let components = u32::from(components);
        match self {
            VertexDataType::Float => 4 * components,
            VertexDataType::UNorm8 => 4,
            VertexDataType::UNorm16 if components <= 2 => 4,
            VertexDataType::UNorm16 => 8,
        }
    }
}

/// Whether a vertex buffer advances once a vertex or once an instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum VertexStep {
    #[default]
    PerVertex,
    PerInstance,
}

/// The most vertex buffers one draw can read from.
pub const MAX_VERTEX_BUFFERS: usize = 8;

/// The most attributes a [`VertexLayout`] can have.
pub const MAX_VERTEX_ATTRIBUTES: usize = 16;

/// The attribute names the built-in mesh vertex shader reads.
pub const VERTEX_POSITION: &str = "VertexPosition";
pub const VERTEX_TEX_COORD: &str = "VertexTexCoord";
pub const VERTEX_COLOR: &str = "VertexColor";

/// How a draw's vertex buffers are laid out.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VertexLayout {
    /// One entry for each vertex buffer, in slot order.
    pub buffers: Vec<VertexBufferLayout>,
    pub attributes: Vec<VertexLayoutAttribute>,
}

/// How one vertex buffer of a [`VertexLayout`] is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VertexBufferLayout {
    /// How many bytes apart its vertices start, a multiple of four.
    pub stride: u32,
    pub step: VertexStep,
}

/// One named value of each vertex in a [`VertexLayout`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VertexLayoutAttribute {
    /// Shaders find the attribute by this name. [`VERTEX_POSITION`],
    /// [`VERTEX_TEX_COORD`] and [`VERTEX_COLOR`] are read by the built-in
    /// shader; missing ones read as (0, 0, 0, 1), (0, 0) and white.
    pub name: String,
    /// Which of the layout's buffers it is in.
    pub buffer: u32,
    /// Where it starts in each vertex, in bytes.
    pub offset: u32,
    pub data_type: VertexDataType,
    /// How many values it has, 1 to 4.
    pub components: u8,
}

/// A handle to a [`VertexLayout`] a backend knows, from
/// [`Backend::create_vertex_layout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VertexLayoutId(pub u32);

/// A draw of geometry kept in GPU buffers, which the GPU places itself
/// rather than taking it in pixels from [`Frame::vertices`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshDraw {
    pub layout: VertexLayoutId,
    /// The buffer for each of the layout's vertex buffers, by slot. Slots
    /// past the layout's buffers are `None`.
    pub buffers: [Option<BufferId>; MAX_VERTEX_BUFFERS],
    /// How many vertices the indices may reach, which every per-vertex
    /// buffer must hold.
    pub vertex_count: u32,
    /// Indices into the vertices, three to a triangle.
    pub indices: BufferId,
    pub index_type: IndexDataType,
    /// The first index to draw.
    pub first_index: u32,
    /// How many indices to draw, a multiple of three.
    pub index_count: u32,
    /// How many copies of the geometry to draw, at least 1. Each
    /// per-instance buffer must hold this many instances.
    pub instance_count: u32,
    /// Places the mesh's coordinates in pixels of the target, as a 4 by 4
    /// matrix in column-major order.
    pub transform: [f32; 16],
    /// Multiplied with every vertex color.
    pub tint: [f32; 4],
}

/// A handle to a cursor made from an image, owned by a backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CursorId(pub u32);

/// A handle to a custom shader owned by a backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShaderId(pub u32);

/// The type of a value a game can send to a shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UniformKind {
    /// `f32`
    Float,
    /// `i32`
    Int,
    /// `u32`
    Uint,
    /// `vec2<f32>`
    Vec2,
    /// `vec3<f32>`
    Vec3,
    /// `vec4<f32>`
    Vec4,
    /// `vec2<i32>`
    IVec2,
    /// `vec3<i32>`
    IVec3,
    /// `vec4<i32>`
    IVec4,
    /// `vec2<u32>`
    UVec2,
    /// `vec3<u32>`
    UVec3,
    /// `vec4<u32>`
    UVec4,
    /// `mat2x2<f32>`: two columns of `vec2<f32>`, 8 bytes apart.
    Mat2,
    /// `mat3x3<f32>`: three columns of `vec3<f32>`, 16 bytes apart.
    Mat3,
    /// `mat4x4<f32>`: four columns of `vec4<f32>`, 16 bytes apart.
    Mat4,
}

impl UniformKind {
    /// How many bytes a value of this type occupies, padding between
    /// matrix columns included.
    pub fn size(self) -> usize {
        match self {
            UniformKind::Float | UniformKind::Int | UniformKind::Uint => 4,
            UniformKind::Vec2 | UniformKind::IVec2 | UniformKind::UVec2 => 8,
            UniformKind::Vec3 | UniformKind::IVec3 | UniformKind::UVec3 => 12,
            UniformKind::Vec4 | UniformKind::IVec4 | UniformKind::UVec4 => 16,
            UniformKind::Mat2 => 16,
            UniformKind::Mat3 => 48,
            UniformKind::Mat4 => 64,
        }
    }

    /// The largest [`UniformKind::size`].
    pub const MAX_SIZE: usize = 64;
}

/// One named value in a shader's `Params` struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniformField {
    pub name: String,
    /// Where the value starts in the shader's uniform bytes.
    pub offset: u32,
    /// `None` for a type that cannot be sent, such as a nested struct. For
    /// an array, the type of each element.
    pub kind: Option<UniformKind>,
    /// Set when the member is a fixed-size array of `kind`.
    pub array: Option<UniformArray>,
}

/// The shape of an array member of a shader's `Params` struct.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UniformArray {
    /// How many elements it holds.
    pub count: u32,
    /// How many bytes apart the elements start.
    pub stride: u32,
}

impl UniformField {
    /// How many bytes the whole member spans.
    pub fn span(&self) -> usize {
        let Some(kind) = self.kind else { return 0 };
        match self.array {
            Some(array) if array.count > 0 => {
                (array.count as usize - 1) * array.stride as usize + kind.size()
            }
            Some(_) => 0,
            None => kind.size(),
        }
    }
}

/// What is doing the drawing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RendererInfo {
    /// The graphics API, such as `"Vulkan"`.
    pub name: String,
    /// The driver's version, in whatever form the driver gives it. Empty
    /// if it does not say.
    pub version: String,
    /// The driver's name, which usually names the GPU's maker. Empty if
    /// it does not say.
    pub vendor: String,
    /// The GPU's name. Empty if it does not say.
    pub device: String,
}

/// The shape of a texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TextureKind {
    /// An ordinary picture.
    #[default]
    Flat,
    /// Several pictures of one size, picked by index.
    Array,
    /// Six square pictures that make the inside of a cube, picked by
    /// direction.
    Cube,
    /// A block of pixels with a depth as well as a width and height,
    /// built from slices of one size and sampled in three dimensions.
    Volume,
}

/// A way of storing pixels compressed in blocks, which the GPU reads
/// without unpacking first.
///
/// The BC formats, also called DXT or S3TC, are what desktop GPUs read,
/// in blocks of 4 by 4. The ASTC formats come in many block sizes, all
/// 16 bytes a block, so larger blocks compress more; most phones and
/// some desktop GPUs read them. [`Backend::supports_compressed_format`]
/// says which this GPU reads. ETC and PVRTC have no equivalent in the
/// GPU API Smitten uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompressedFormat {
    /// Color with on-or-off alpha, 8 bytes a block. Also called DXT1.
    Bc1,
    /// Color with sharp alpha, 16 bytes a block. Also called DXT3.
    Bc2,
    /// Color with smooth alpha, 16 bytes a block. Also called DXT5.
    Bc3,
    /// One channel, red, 8 bytes a block.
    Bc4,
    /// Two channels, red and green, 16 bytes a block.
    Bc5,
    /// Unsigned floating-point color, for HDR images, 16 bytes a block.
    Bc6h,
    /// Signed floating-point color, 16 bytes a block.
    Bc6hSigned,
    /// High quality color and alpha, 16 bytes a block.
    Bc7,
    /// ASTC in blocks of 4 by 4 pixels, 16 bytes a block.
    Astc4x4,
    /// ASTC in blocks of 5 by 4 pixels, 16 bytes a block.
    Astc5x4,
    /// ASTC in blocks of 5 by 5 pixels, 16 bytes a block.
    Astc5x5,
    /// ASTC in blocks of 6 by 5 pixels, 16 bytes a block.
    Astc6x5,
    /// ASTC in blocks of 6 by 6 pixels, 16 bytes a block.
    Astc6x6,
    /// ASTC in blocks of 8 by 5 pixels, 16 bytes a block.
    Astc8x5,
    /// ASTC in blocks of 8 by 6 pixels, 16 bytes a block.
    Astc8x6,
    /// ASTC in blocks of 8 by 8 pixels, 16 bytes a block.
    Astc8x8,
    /// ASTC in blocks of 10 by 5 pixels, 16 bytes a block.
    Astc10x5,
    /// ASTC in blocks of 10 by 6 pixels, 16 bytes a block.
    Astc10x6,
    /// ASTC in blocks of 10 by 8 pixels, 16 bytes a block.
    Astc10x8,
    /// ASTC in blocks of 10 by 10 pixels, 16 bytes a block.
    Astc10x10,
    /// ASTC in blocks of 12 by 10 pixels, 16 bytes a block.
    Astc12x10,
    /// ASTC in blocks of 12 by 12 pixels, 16 bytes a block.
    Astc12x12,
}

impl CompressedFormat {
    /// Every format, in declaration order.
    pub const ALL: [CompressedFormat; 22] = [
        CompressedFormat::Bc1,
        CompressedFormat::Bc2,
        CompressedFormat::Bc3,
        CompressedFormat::Bc4,
        CompressedFormat::Bc5,
        CompressedFormat::Bc6h,
        CompressedFormat::Bc6hSigned,
        CompressedFormat::Bc7,
        CompressedFormat::Astc4x4,
        CompressedFormat::Astc5x4,
        CompressedFormat::Astc5x5,
        CompressedFormat::Astc6x5,
        CompressedFormat::Astc6x6,
        CompressedFormat::Astc8x5,
        CompressedFormat::Astc8x6,
        CompressedFormat::Astc8x8,
        CompressedFormat::Astc10x5,
        CompressedFormat::Astc10x6,
        CompressedFormat::Astc10x8,
        CompressedFormat::Astc10x10,
        CompressedFormat::Astc12x10,
        CompressedFormat::Astc12x12,
    ];

    /// How many bytes one block takes.
    pub fn block_size(self) -> usize {
        match self {
            CompressedFormat::Bc1 | CompressedFormat::Bc4 => 8,
            _ => 16,
        }
    }

    /// How many pixels across and down one block covers.
    pub fn block_dimensions(self) -> (u32, u32) {
        match self {
            CompressedFormat::Bc1
            | CompressedFormat::Bc2
            | CompressedFormat::Bc3
            | CompressedFormat::Bc4
            | CompressedFormat::Bc5
            | CompressedFormat::Bc6h
            | CompressedFormat::Bc6hSigned
            | CompressedFormat::Bc7 => (4, 4),
            CompressedFormat::Astc4x4 => (4, 4),
            CompressedFormat::Astc5x4 => (5, 4),
            CompressedFormat::Astc5x5 => (5, 5),
            CompressedFormat::Astc6x5 => (6, 5),
            CompressedFormat::Astc6x6 => (6, 6),
            CompressedFormat::Astc8x5 => (8, 5),
            CompressedFormat::Astc8x6 => (8, 6),
            CompressedFormat::Astc8x8 => (8, 8),
            CompressedFormat::Astc10x5 => (10, 5),
            CompressedFormat::Astc10x6 => (10, 6),
            CompressedFormat::Astc10x8 => (10, 8),
            CompressedFormat::Astc10x10 => (10, 10),
            CompressedFormat::Astc12x10 => (12, 10),
            CompressedFormat::Astc12x12 => (12, 12),
        }
    }

    /// Whether it is one of the ASTC formats.
    pub fn is_astc(self) -> bool {
        !matches!(
            self,
            CompressedFormat::Bc1
                | CompressedFormat::Bc2
                | CompressedFormat::Bc3
                | CompressedFormat::Bc4
                | CompressedFormat::Bc5
                | CompressedFormat::Bc6h
                | CompressedFormat::Bc6hSigned
                | CompressedFormat::Bc7
        )
    }

    /// The format's name, such as `"DXT5"` or `"ASTC8x8"`.
    pub fn name(self) -> &'static str {
        match self {
            CompressedFormat::Bc1 => "DXT1",
            CompressedFormat::Bc2 => "DXT3",
            CompressedFormat::Bc3 => "DXT5",
            CompressedFormat::Bc4 => "BC4",
            CompressedFormat::Bc5 => "BC5",
            CompressedFormat::Bc6h => "BC6h",
            CompressedFormat::Bc6hSigned => "BC6hs",
            CompressedFormat::Bc7 => "BC7",
            CompressedFormat::Astc4x4 => "ASTC4x4",
            CompressedFormat::Astc5x4 => "ASTC5x4",
            CompressedFormat::Astc5x5 => "ASTC5x5",
            CompressedFormat::Astc6x5 => "ASTC6x5",
            CompressedFormat::Astc6x6 => "ASTC6x6",
            CompressedFormat::Astc8x5 => "ASTC8x5",
            CompressedFormat::Astc8x6 => "ASTC8x6",
            CompressedFormat::Astc8x8 => "ASTC8x8",
            CompressedFormat::Astc10x5 => "ASTC10x5",
            CompressedFormat::Astc10x6 => "ASTC10x6",
            CompressedFormat::Astc10x8 => "ASTC10x8",
            CompressedFormat::Astc10x10 => "ASTC10x10",
            CompressedFormat::Astc12x10 => "ASTC12x10",
            CompressedFormat::Astc12x12 => "ASTC12x12",
        }
    }

    /// How many bytes a `width` by `height` picture takes. A partial block
    /// at an edge takes a whole one.
    pub fn data_size(self, width: u32, height: u32) -> usize {
        let (block_width, block_height) = self.block_dimensions();
        let blocks = |pixels: u32, block: u32| pixels.div_ceil(block).max(1) as usize;
        blocks(width, block_width) * blocks(height, block_height) * self.block_size()
    }
}

impl std::fmt::Display for CompressedFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::str::FromStr for CompressedFormat {
    type Err = crate::ParseNameError;

    /// Reads a format's name, such as `"DXT5"`.
    fn from_str(name: &str) -> Result<CompressedFormat, Self::Err> {
        CompressedFormat::ALL
            .into_iter()
            .find(|format| format.name() == name)
            .ok_or_else(|| crate::ParseNameError::new("compressed format", name))
    }
}

/// A texture a custom shader declares besides `image`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderTexture {
    pub name: String,
    pub kind: TextureKind,
    /// Whether the shader declares it as a depth texture, sampled by
    /// comparing against the depth it holds. Only a depth target with a
    /// compare mode set by [`Backend::set_texture_depth_compare`] can be
    /// bound to it.
    pub comparison: bool,
}

/// What a backend reports about a shader it compiled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderInfo {
    pub id: ShaderId,
    /// The size in bytes of the shader's uniform data, or 0 if it has none.
    /// Every [`DrawCall`] using the shader must supply exactly this many.
    pub uniform_size: u32,
    pub fields: Vec<UniformField>,
    /// The textures the shader declares, in order. Every [`DrawCall`]
    /// using the shader binds this many from [`Frame::textures`].
    pub textures: Vec<ShaderTexture>,
}

/// A rectangle of pixels on a render target, measured from its top-left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Scissor {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Which color channels drawing may change. The rest keep what the
/// target already holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColorMask {
    pub r: bool,
    pub g: bool,
    pub b: bool,
    pub a: bool,
}

impl ColorMask {
    /// Every channel may change, as drawing starts out.
    pub const ALL: ColorMask = ColorMask {
        r: true,
        g: true,
        b: true,
        a: true,
    };
}

impl Default for ColorMask {
    fn default() -> Self {
        Self::ALL
    }
}

/// A texture sent to a custom shader, and how to sample it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BoundTexture {
    pub texture: TextureId,
    pub filter: Filter,
}

/// A run of triangles that share a texture and drawing state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawCall {
    /// The texture to sample, or `None` for plain vertex colors. Only an
    /// array texture with the built-in shader, or a flat one, can be drawn
    /// this way.
    pub texture: Option<TextureId>,
    /// Which picture of an array texture to draw. Ignored for others.
    pub layer: u32,
    pub filter: Filter,
    pub blend: BlendMode,
    /// Whether the colors drawn are already multiplied by their alpha.
    /// Ignored for the modes that are always premultiplied.
    pub blend_alpha: BlendAlphaMode,
    /// Pixels outside this rectangle are left untouched. `None` draws
    /// anywhere on the target.
    pub scissor: Option<Scissor>,
    pub stencil: StencilMode,
    /// The value written by [`StencilMode::Write`] with a replace action,
    /// or compared against by [`StencilMode::Test`].
    pub stencil_value: u8,
    /// The color channels the draw may change.
    pub color_mask: ColorMask,
    /// How the draw tests and writes depth.
    pub depth: DepthMode,
    /// Whether to draw only the edges of the triangles, one pixel wide,
    /// for debugging.
    pub wireframe: bool,
    /// Triangles whose corners go this way round on the target are left
    /// out. `None` draws them all.
    pub cull: Option<VertexWinding>,
    /// The custom shader to draw with, or `None` for the built-in one.
    pub shader: Option<ShaderId>,
    /// Where the shader's uniform data starts in [`Frame::uniforms`]. Its
    /// length is the shader's [`ShaderInfo::uniform_size`].
    pub uniform_offset: u32,
    /// Where the textures for the custom shader's own declarations start
    /// in [`Frame::textures`]. There are as many as
    /// [`ShaderInfo::textures`] lists.
    pub texture_offset: u32,
    /// Index into [`Frame::meshes`] of the geometry to draw, in place of
    /// the vertices at `first_vertex`. `vertex_count` is 0 then.
    pub mesh: Option<u32>,
    /// Index into [`Frame::vertices`] of the first vertex. For a mesh
    /// draw, where the next vertex would have gone.
    pub first_vertex: u32,
    /// A multiple of three, since every three vertices form a triangle.
    pub vertex_count: u32,
}

/// The most render targets one pass can draw to at once.
pub const MAX_TARGETS: usize = 4;

/// A run of draw calls that share a render target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pass {
    /// A texture from [`Backend::create_render_target`], or `None` for
    /// the screen.
    pub target: Option<TextureId>,
    /// More render targets drawn to at the same time, from the front,
    /// with `None` for the slots not used. Only a pass with a `target`
    /// has them, and they are all the same size as it and multisampled
    /// alike. A fragment shader writes output `i + 1` to
    /// `extra_targets[i]`; the built-in one, and one with a single
    /// output, writes the same color to all.
    pub extra_targets: [Option<TextureId>; MAX_TARGETS - 1],
    /// The color to fill the target with first. `None` keeps what the
    /// target already holds and draws on top of it.
    pub clear: Option<Color>,
    /// The colors to fill each of `extra_targets` with first, as `clear`
    /// does for `target`.
    pub extra_clears: [Option<Color>; MAX_TARGETS - 1],
    /// The part of `target`, then of each of `extra_targets`, drawn to.
    /// A pass drawn at a mipmap level is that level's size.
    pub slices: [TargetSlice; MAX_TARGETS],
    /// The value to reset the target's stencil values to first, or `None`
    /// to keep them. Each target has its own stencil values, kept until
    /// cleared.
    pub clear_stencil: Option<u8>,
    /// The depth to reset the target's depth values to first, from 0 to
    /// 1, or `None` to keep them. Like stencil values, each target has its
    /// own, kept until cleared.
    pub clear_depth: Option<f32>,
    /// A depth target, from [`Backend::create_render_target_with`] with a
    /// depth format, to test and write depth and stencil values in
    /// instead of `target`'s own. It is the same size as `target` and
    /// multisampled alike, and `clear_stencil` and `clear_depth` clear it.
    /// Without a stencil part, stencil modes are ignored. Only a pass with
    /// a `target` can have one.
    pub depth_target: Option<TextureId>,
    /// Index into [`Frame::calls`] of the first call.
    pub first_call: u32,
    pub call_count: u32,
}

/// Everything needed to draw one frame.
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    /// In pixels of the target they are drawn to.
    pub vertices: &'a [Vertex],
    pub calls: &'a [DrawCall],
    /// Uniform data for the calls that use a custom shader.
    pub uniforms: &'a [u8],
    /// Textures for the calls whose custom shader declares its own. `None`
    /// is one the game has not sent, which reads as white.
    pub textures: &'a [Option<BoundTexture>],
    /// Geometry for the calls that draw from GPU buffers.
    pub meshes: &'a [MeshDraw],
    /// Run in order. A later pass may sample a target drawn by an
    /// earlier one.
    pub passes: &'a [Pass],
}

/// The sample rate Smitten mixes audio at. Backends convert from this to
/// whatever the output device wants.
pub const AUDIO_SAMPLE_RATE: u32 = 48_000;

/// Fills a buffer with the next audio to play: interleaved stereo samples
/// (left, right, left, right...) from -1.0 to 1.0 at [`AUDIO_SAMPLE_RATE`].
///
/// Backends call this from an audio thread, so it must not block for long.
pub type AudioFill = Box<dyn FnMut(&mut [f32]) + Send>;

/// Takes audio a recording device has captured: interleaved samples from
/// -1.0 to 1.0, at the rate and channel count asked for in
/// [`Backend::start_recording`].
///
/// Backends call this from an audio thread, so it must not block for long.
pub type RecordingSink = Box<dyn FnMut(&[f32]) + Send>;

/// Names a microphone or other recording device. Stays the same while
/// the device is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecordingDeviceId(pub u32);

/// What a platform must provide for Smitten to run on it.
pub trait Backend {
    /// Returns the next pending event, if any, without blocking.
    fn poll_event(&mut self) -> Option<BackendEvent>;

    /// Waits for the next event and returns it. `timeout_ms` limits the
    /// wait, and `None` waits as long as it takes. Returns `None` if the
    /// time ran out first.
    fn wait_event(&mut self, timeout_ms: Option<u32>) -> Option<BackendEvent>;

    /// Uploads an image and returns a handle to it.
    ///
    /// `rgba` holds `width * height` pixels, four bytes each, in rows from
    /// the top, with alpha not premultiplied.
    fn create_texture(&mut self, width: u32, height: u32, rgba: &[u8])
    -> Result<TextureId, String>;

    /// As `create_texture`, with a full chain of mipmaps made from the
    /// image: smaller copies the GPU uses when the image is drawn small.
    /// They start out blended with [`Filter::Linear`] and a sharpness of 0,
    /// and `update_texture` makes them again.
    fn create_mipmapped_texture(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<TextureId, String>;

    /// Sets how a texture with mipmaps blends between them, or `None` to
    /// draw only the full-size image. Positive `sharpness` chooses larger
    /// mipmaps than the GPU would, and negative smaller ones. Does nothing
    /// to a texture without mipmaps.
    fn set_texture_mipmap_filter(
        &mut self,
        texture: TextureId,
        filter: Option<Filter>,
        sharpness: f32,
    );

    /// Replaces the `width` by `height` region of a texture whose top-left
    /// corner is at `(x, y)`. `rgba` is laid out as in `create_texture`.
    fn update_texture(
        &mut self,
        texture: TextureId,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String>;

    /// Whether the GPU can read textures stored in `format`.
    fn supports_compressed_format(&self, format: CompressedFormat) -> bool;

    /// Creates a texture from compressed data, with one entry of `levels`
    /// for the full-size picture and one for each mipmap after it, each
    /// half the size of the one before and exactly
    /// [`CompressedFormat::data_size`] long. It cannot be updated. With
    /// more than one level, its mipmaps start out blended as those of
    /// `create_mipmapped_texture` do.
    ///
    /// With `srgb`, the GPU decodes the colors from sRGB when it samples
    /// them, for the formats that have an sRGB version (all but BC4 and
    /// BC5).
    fn create_compressed_texture(
        &mut self,
        format: CompressedFormat,
        srgb: bool,
        width: u32,
        height: u32,
        levels: &[&[u8]],
    ) -> Result<TextureId, String>;

    /// Creates an array or cube texture from `layers`, each laid out as in
    /// `create_texture` and all `width` by `height` pixels. A cube has six
    /// square layers, in the order +x, -x, +y, -y, +z, -z. A
    /// [`TextureKind::Flat`] texture has one layer.
    ///
    /// `format` is [`PixelFormat::Rgba8`] or [`PixelFormat::Srgba8`].
    fn create_layered_texture(
        &mut self,
        kind: TextureKind,
        format: PixelFormat,
        width: u32,
        height: u32,
        layers: &[&[u8]],
    ) -> Result<TextureId, String>;

    /// As `create_texture` or `create_mipmapped_texture`, with `pixels`
    /// in `format`: [`PixelFormat::bytes_per_pixel`] bytes each, with
    /// multi-byte channels little-endian. `format` must be a color format
    /// that [`Backend::supports_pixel_format`] allows for images.
    fn create_texture_in(
        &mut self,
        format: PixelFormat,
        width: u32,
        height: u32,
        pixels: &[u8],
        mipmapped: bool,
    ) -> Result<TextureId, String>;

    /// Whether the GPU can sample textures in `format`, and with
    /// `render_target`, also draw to them. A depth format is never an
    /// image's, so without `render_target` it asks about a readable depth
    /// target.
    fn supports_pixel_format(&self, format: PixelFormat, render_target: bool) -> bool;

    /// Creates a texture that can be drawn to by naming it as a
    /// [`Pass::target`], and sampled like any other, as `desc` describes.
    /// It starts out transparent, and keeps its contents between frames.
    fn create_render_target_with(&mut self, desc: &RenderTargetDesc) -> Result<TextureId, String>;

    /// Creates an RGBA8 render target as
    /// [`Backend::create_render_target_with`] does.
    fn create_render_target(&mut self, width: u32, height: u32) -> Result<TextureId, String> {
        self.create_render_target_with(&RenderTargetDesc::new(width, height))
    }

    /// Creates a render target as [`Backend::create_render_target`] does,
    /// multisampled with as many samples per pixel as the GPU allows up
    /// to `samples`. It is drawn and read like any other.
    fn create_msaa_render_target(
        &mut self,
        width: u32,
        height: u32,
        samples: u32,
    ) -> Result<TextureId, String> {
        self.create_render_target_with(&RenderTargetDesc {
            samples,
            ..RenderTargetDesc::new(width, height)
        })
    }

    /// How many samples each pixel of a render target holds, 1 if it is
    /// not multisampled.
    fn texture_msaa(&self, texture: TextureId) -> u32;

    /// Multisamples the screen with as many samples per pixel as the GPU
    /// allows up to `samples`, or stops multisampling it for 1 or less.
    /// Returns how many samples are used.
    fn set_screen_msaa(&mut self, samples: u32) -> u32;

    /// How many samples each pixel of the screen holds, 1 for none.
    fn screen_msaa(&self) -> u32;

    /// The most samples per pixel a render target of the default format
    /// can have, 1 if multisampling is not available.
    fn max_msaa(&self) -> u32;

    /// As `create_render_target`, with a full chain of mipmaps that start
    /// out blended as those of `create_mipmapped_texture` do. With
    /// `automatic`, the mipmaps are made again whenever a frame has drawn
    /// to the target; otherwise only by `generate_mipmaps`.
    fn create_mipmapped_render_target(
        &mut self,
        width: u32,
        height: u32,
        automatic: bool,
    ) -> Result<TextureId, String> {
        self.create_render_target_with(&RenderTargetDesc {
            mipmaps: Some(automatic),
            ..RenderTargetDesc::new(width, height)
        })
    }

    /// Makes a render target's mipmaps again from what it holds. Draws
    /// still waiting in a frame are not included, so the caller renders
    /// them first.
    fn generate_mipmaps(&mut self, texture: TextureId) -> Result<(), String>;

    /// Sets what a texture shows beyond its edges, along each axis. It
    /// applies to everything drawn with the texture from this frame on.
    fn set_texture_wrap(&mut self, texture: TextureId, horizontal: Wrap, vertical: Wrap);

    /// Sets how a readable depth target is sampled by a shader that
    /// declares a depth texture: each sample compares the depth given with
    /// the one stored with `compare`, giving 1 where it passes and 0 where
    /// it fails. `None` turns comparing off, so the target reads as plain
    /// depth values. Fails for any other texture.
    fn set_texture_depth_compare(
        &mut self,
        texture: TextureId,
        compare: Option<CompareMode>,
    ) -> Result<(), String>;

    /// Frees a texture. Its handle must not be used afterwards.
    fn destroy_texture(&mut self, texture: TextureId);

    /// Roughly how much GPU memory the textures that have not been
    /// destroyed take, in bytes.
    fn texture_memory(&self) -> u64;

    /// Creates a GPU buffer holding `data`, which must not be empty. Its
    /// size stays the size of `data`.
    fn create_buffer(&mut self, usage: BufferUsage, data: &[u8]) -> Result<BufferId, String>;

    /// Replaces the bytes of a buffer from `offset`. Draws already handed
    /// to [`Backend::present`] or [`Backend::render_offscreen`] keep what
    /// it held; draws still waiting in a frame see the new bytes.
    fn update_buffer(&mut self, buffer: BufferId, offset: u32, data: &[u8]) -> Result<(), String>;

    /// Frees a buffer. Its handle must not be used afterwards, and draws
    /// still waiting that use it draw nothing.
    fn destroy_buffer(&mut self, buffer: BufferId);

    /// Gets ready to draw meshes laid out as `layout`, and returns its
    /// handle. The same layout always gets the same handle. Layouts are
    /// few and kept until the backend closes.
    fn create_vertex_layout(&mut self, layout: &VertexLayout) -> Result<VertexLayoutId, String>;

    /// Compiles a custom fragment shader written in WGSL.
    ///
    /// `source` must define
    /// `fn effect(color: vec4<f32>, uv: vec2<f32>, pixel: vec2<f32>) -> vec4<f32>`,
    /// which returns the color of one pixel. It may read the texture being
    /// drawn through `image` and `image_sampler`, and values sent by the
    /// game through `params` if it declares a `struct Params`. In place
    /// of `effect`, it may define `fn effects(...) -> Outputs` with the
    /// same arguments, whose `struct Outputs` holds one `vec4<f32>` for
    /// each of a pass's targets; see [`Pass::extra_targets`].
    ///
    /// The error is a message for the game's author, with line numbers
    /// that refer to `source`.
    fn create_shader(&mut self, source: &str) -> Result<ShaderInfo, String>;

    /// Frees a shader. Its handle must not be used afterwards.
    fn destroy_shader(&mut self, shader: ShaderId);

    /// Checks `source` as [`Backend::create_shader`] would, without
    /// creating anything on the GPU.
    fn validate_shader(&self, source: &str) -> Result<(), String>;

    /// What is doing the drawing.
    fn renderer_info(&self) -> RendererInfo;

    /// Whether the screen is sRGB-encoded and colors are blended in
    /// linear light, because [`Config::gamma_correct`](crate::Config) was
    /// set and the display allows it. Vertex colors and clear colors are
    /// then given in sRGB, as always, and converted by the backend.
    fn is_gamma_correct(&self) -> bool;

    /// Draws `frame` and shows the screen.
    fn present(&mut self, frame: &Frame);

    /// Draws the passes of `frame` that go to render targets, without
    /// showing anything. Passes that go to the screen are left out.
    fn render_offscreen(&mut self, frame: &Frame);

    /// Copies a texture's pixels back from the GPU as
    /// `(width, height, pixels)`, in rows from the top, in the texture's
    /// format: four bytes a pixel for RGBA8, and laid out as
    /// `create_texture_in` takes them otherwise. This waits for the GPU,
    /// so it is slow.
    fn read_texture(&mut self, texture: TextureId) -> Result<(u32, u32, Vec<u8>), String> {
        self.read_texture_slice(texture, TargetSlice::default())
    }

    /// As [`Backend::read_texture`], for one layer, cube face or volume
    /// slice of a texture at one mipmap level, which is that level's size.
    fn read_texture_slice(
        &mut self,
        texture: TextureId,
        slice: TargetSlice,
    ) -> Result<(u32, u32, Vec<u8>), String>;

    /// Monotonic time in nanoseconds.
    fn ticks_ns(&self) -> u64;

    /// Drawable size in pixels.
    fn size_in_pixels(&self) -> (u32, u32);

    /// Opens the default audio output and starts calling `fill` whenever
    /// it needs more audio. Called at most once.
    ///
    /// An error means the game runs without sound, which is not fatal.
    fn start_audio(&mut self, fill: AudioFill) -> Result<(), String>;

    /// The recording devices, such as microphones, with their names, in
    /// the order the system lists them.
    fn recording_devices(&mut self) -> Vec<(RecordingDeviceId, String)>;

    /// Starts recording from `device` at `rate` samples per second with
    /// `channels` channels, 1 or 2, handing what it hears to `sink` as it
    /// arrives. Recording again from a device that is already recording
    /// replaces the earlier recording.
    fn start_recording(
        &mut self,
        device: RecordingDeviceId,
        rate: u32,
        channels: u16,
        sink: RecordingSink,
    ) -> Result<(), String>;

    /// Stops recording from `device`. Once this returns, its sink is no
    /// longer called. Does nothing if it is not recording.
    fn stop_recording(&mut self, device: RecordingDeviceId);

    /// Returns a directory the game may write to, creating it if needed.
    ///
    /// `identity` names the game. The same identity always gives the same
    /// directory on a given machine and user account.
    fn save_directory(&mut self, identity: &str) -> Result<PathBuf, String>;

    /// Shows or hides the mouse cursor while it is over the window.
    fn set_mouse_visible(&mut self, visible: bool);

    /// Chooses the cursor shown while the pointer is over the window.
    fn set_cursor(&mut self, cursor: Cursor) -> Result<(), String>;

    /// Makes a cursor from an image. `rgba` is laid out as in
    /// `create_texture`, and `(hot_x, hot_y)` is the pixel that points,
    /// which must lie inside the image.
    fn create_cursor(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
        hot_x: u32,
        hot_y: u32,
    ) -> Result<CursorId, String>;

    /// Shows a cursor from `create_cursor` while the pointer is over the
    /// window. A later `set_cursor` replaces it.
    fn set_image_cursor(&mut self, cursor: CursorId) -> Result<(), String>;

    /// Frees a cursor from `create_cursor`. It is not in use: the caller
    /// has switched to another cursor first.
    fn destroy_cursor(&mut self, cursor: CursorId);

    /// Hides the cursor and reports motion without limit, for a
    /// first-person camera or similar. The pointer stays in the window.
    fn set_relative_mouse(&mut self, relative: bool) -> Result<(), String>;

    /// Keeps the pointer inside the window while the window has focus.
    fn set_mouse_grabbed(&mut self, grabbed: bool) -> Result<(), String>;

    /// Moves the pointer to `(x, y)` in pixels from the window's top-left
    /// corner.
    fn warp_mouse(&mut self, x: f32, y: f32);

    /// Puts `text` on the system clipboard.
    fn set_clipboard_text(&mut self, text: &str) -> Result<(), String>;

    /// The text on the system clipboard, or an empty string.
    fn clipboard_text(&mut self) -> String;

    /// Opens a web address or file with the program the system uses for
    /// it, usually the web browser.
    fn open_url(&mut self, url: &str) -> Result<(), String>;

    /// The state of the battery, if there is one.
    fn power_info(&mut self) -> PowerInfo;

    /// Which key the user's keyboard layout puts at the position `key`
    /// names, or `None` if Smitten has no name for it.
    fn layout_key(&self, key: Key) -> Option<Key>;

    /// Where the user's keyboard layout puts `key`, named by the key a US
    /// layout has there, or `None` if the layout has no such key.
    fn layout_position(&self, key: Key) -> Option<Key>;

    /// Starts or stops reporting typed text. On a phone, starting shows
    /// the screen keyboard and stopping hides it.
    fn set_text_input(&mut self, enabled: bool) -> Result<(), String>;

    /// Where on the window text is being typed, as `[x, y, width, height]`
    /// in pixels, so an input method can place its window beside it.
    /// `None` forgets the area.
    fn set_text_input_area(&mut self, area: Option<[f32; 4]>) -> Result<(), String>;

    /// Whether typed text is being reported.
    fn text_input_active(&self) -> bool;

    /// Whether the platform has an on-screen keyboard.
    fn has_screen_keyboard(&self) -> bool;

    /// Whether the platform can change the cursor's look.
    fn cursor_supported(&self) -> bool;

    /// Whether the joystick `id` is recognized as a standard gamepad,
    /// which can change when a mapping is added for it.
    fn is_gamepad(&self, id: JoystickId) -> bool;

    /// Adds gamepad mappings, one a line in SDL's
    /// `GUID,name,a:b0,b:b1,...` format, replacing any for the same GUID.
    /// Blank lines, comments starting with `#` and lines for other
    /// platforms are skipped, as are lines that are not valid mappings.
    /// Returns how many mappings were added, or an error if there were
    /// mappings to add and none was valid.
    fn add_gamepad_mappings(&mut self, mappings: &str) -> Result<usize, String>;

    /// The mapping used for joysticks with this GUID, if there is one.
    fn gamepad_mapping(&self, guid: &str) -> Option<String>;

    /// The user's languages, most preferred first, each as a language
    /// code with an optional country code, such as `"en_US"` or `"fr"`.
    /// Empty if the system does not say.
    fn preferred_locales(&mut self) -> Vec<String>;

    /// Vibrates the device itself, such as a phone, for `seconds`.
    /// Returns whether it could.
    fn vibrate(&mut self, seconds: f32) -> bool;

    /// Whether the gamepad `id` has rumble motors.
    fn gamepad_can_rumble(&self, id: JoystickId) -> bool;

    /// Runs the gamepad's low and high frequency motors at strengths from
    /// 0 to 1 for `seconds`, replacing any rumble in progress. Zero
    /// strengths stop it. Returns whether the gamepad took the request.
    fn rumble_gamepad(&mut self, id: JoystickId, low: f32, high: f32, seconds: f32) -> bool;

    /// Whether the gamepad `id` has `sensor`.
    fn gamepad_has_sensor(&self, id: JoystickId, sensor: GamepadSensor) -> bool;

    /// Turns the gamepad's `sensor` on or off. Sensors start off, as they
    /// cost the gamepad battery. Returns whether the gamepad took the
    /// request: `false` for one without that sensor.
    fn set_gamepad_sensor_enabled(
        &mut self,
        id: JoystickId,
        sensor: GamepadSensor,
        enabled: bool,
    ) -> bool;

    /// Whether the gamepad's `sensor` is on.
    fn gamepad_sensor_enabled(&self, id: JoystickId, sensor: GamepadSensor) -> bool;

    /// The latest reading of the gamepad's `sensor`, as x, y and z, or
    /// `None` if it is off or missing.
    fn gamepad_sensor(&self, id: JoystickId, sensor: GamepadSensor) -> Option<[f32; 3]>;

    /// Sets the window title.
    /// The window's title.
    fn title(&self) -> String;

    /// Resizes the window to `width` by `height` units. The backend
    /// applies the display's scale, as it does for the size in
    /// [`Config`](crate::Config).
    fn set_window_size(&mut self, width: u32, height: u32) -> Result<(), String>;

    /// Where the window's top-left corner is on the desktop.
    fn window_position(&self) -> (i32, i32);

    fn set_window_position(&mut self, x: i32, y: i32);

    fn minimize(&mut self);

    fn maximize(&mut self);

    /// Undoes minimizing or maximizing.
    fn restore(&mut self);

    fn window_state(&self) -> WindowState;

    /// Turns waiting for the display's refresh on or off.
    fn set_vsync(&mut self, vsync: bool) -> Result<(), String>;

    fn vsync(&self) -> bool;

    /// The size in units of the desktop the window is on.
    fn desktop_size(&self) -> (u32, u32);

    /// How many displays are connected.
    fn display_count(&self) -> u32;

    /// Shows a message with an OK button and waits for it to be closed.
    fn show_message_box(
        &mut self,
        kind: MessageBoxKind,
        title: &str,
        message: &str,
    ) -> Result<(), String>;

    /// Shows a message with a button for each of `buttons`, in order
    /// from left to right, and waits for one to be chosen. Enter chooses
    /// the first button and Escape the last.
    ///
    /// Returns the index of the chosen button, or `None` if the box was
    /// closed without choosing one. `buttons` is never empty.
    fn show_message_box_with_buttons(
        &mut self,
        kind: MessageBoxKind,
        title: &str,
        message: &str,
        buttons: &[&str],
    ) -> Result<Option<usize>, String>;

    /// Asks for the user's attention, for instance by flashing the
    /// taskbar. `continuous` keeps asking until the window gets focus.
    fn request_attention(&mut self, continuous: bool);

    fn set_title(&mut self, title: &str);

    /// Makes the window fill the whole screen in the way `kind` says, or
    /// puts it back. An exclusive mode takes the resolution closest to the
    /// window's size. A [`BackendEvent::Resized`] follows if the drawable
    /// size changed.
    fn set_fullscreen(&mut self, fullscreen: bool, kind: FullscreenType) -> Result<(), String>;

    /// Whether the window currently fills the whole screen.
    fn is_fullscreen(&self) -> bool;

    /// How the window fills the screen when it is fullscreen.
    fn fullscreen_type(&self) -> FullscreenType;

    /// The exclusive fullscreen sizes `display` offers, in units, largest
    /// first, each listed once. Empty if there is no such display.
    fn fullscreen_modes(&self, display: u32) -> Vec<(u32, u32)>;

    /// Removes the window's title bar and frame, or puts them back.
    fn set_borderless(&mut self, borderless: bool);

    fn is_borderless(&self) -> bool;

    /// Lets the user resize the window, or stops them.
    fn set_resizable(&mut self, resizable: bool);

    fn is_resizable(&self) -> bool;

    /// The smallest size in units the user can shrink the window to.
    fn set_minimum_size(&mut self, width: u32, height: u32);

    fn minimum_size(&self) -> (u32, u32);

    /// The index, counted from 0 in the order the system lists displays,
    /// of the display the window is mostly on.
    fn window_display(&self) -> u32;

    /// The display's name, or `None` if there is no such display.
    fn display_name(&self, display: u32) -> Option<String>;

    /// The display's area in desktop coordinates, as `(x, y, width,
    /// height)`. Desktop coordinates are what window positions use.
    fn display_bounds(&self, display: u32) -> Option<(i32, i32, u32, u32)>;

    /// The size in units of `display`'s desktop.
    fn display_desktop_size(&self, display: u32) -> Option<(u32, u32)>;

    /// What [`Backend::dpi_scale`] would be for a window on `display`.
    fn display_dpi_scale(&self, display: u32) -> Option<f32>;

    /// Moves the window to the middle of `display`.
    fn center_window(&mut self, display: u32);

    /// Shows or hides the window. A hidden window is not presented to.
    fn set_window_shown(&mut self, shown: bool);

    /// Lets the display sleep or start its screen saver while the game
    /// runs, or keeps it awake.
    fn set_display_sleep(&mut self, enabled: bool);

    fn display_sleep_enabled(&self) -> bool;

    /// Sets the window's icon. `rgba` is laid out as in `create_texture`.
    fn set_icon(&mut self, width: u32, height: u32, rgba: &[u8]) -> Result<(), String>;

    /// How much larger than normal the user's display settings ask things
    /// to be drawn: 1.0 on an ordinary display, 2.0 on one with twice the
    /// pixels in each direction.
    fn dpi_scale(&self) -> f32;

    /// The part of the drawable that is not covered by notches, rounded
    /// corners or system bars, as `(x, y, width, height)` in pixels from
    /// its top-left. The whole drawable where nothing covers it.
    fn safe_area(&self) -> (i32, i32, u32, u32);

    /// Which way up the display the window is on is.
    fn display_orientation(&self) -> DisplayOrientation;
}
