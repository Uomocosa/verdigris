/// Dark ink for names, type lines and printed rules text.
pub const INK: &str = "#1a1616";

/// Colour of gained text and raised numbers.
pub const GAINED_TEXT: &str = "#1450c4";

/// Colour of lost text and lowered numbers.
pub const LOST_TEXT: &str = "#b3261e";

/// Border colour of the card's outer edge.
pub const OUTER_BORDER: &str = "#15130f";

/// Smallest and largest entries kept by the picture cache. Pictures this crate returns
/// hold premultiplied-alpha pixels, exactly as `tiny-skia` writes them: a half-transparent
/// pixel's colour channels are already scaled by its alpha; callers that need straight
/// alpha must un-premultiply.
pub const MAX_CACHED_PICTURES: usize = 64;

/// Resized art pictures kept (one per art and target size), oldest dropped first.
pub const MAX_SIZED_ART: usize = 64;

/// Smallest side of a noise tile, drawn once per texture and repeated; a low
/// frequency gets a larger tile (see `noise_texture`).
pub const NOISE_TILE_SIZE: u32 = 128;
