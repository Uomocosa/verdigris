pub fn noise_texture(
    _width: f32,
    _height: f32,
    frequency_x: f32,
    frequency_y: f32,
    seed: u32,
    _opacity: f32,
) -> String {
    format!(
        "<filter id=\"card-noise\" x=\"0\" y=\"0\" width=\"100%\" height=\"100%\" \
         color-interpolation-filters=\"sRGB\">\
         <feTurbulence type=\"turbulence\" baseFrequency=\"{frequency_x} {frequency_y}\" \
         numOctaves=\"3\" seed=\"{seed}\"/>\
         <feColorMatrix values=\"0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 2.6 0 0 0 -.62\"/></filter>"
    )
}
