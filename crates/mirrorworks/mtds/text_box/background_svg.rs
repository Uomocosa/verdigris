use crate::text_box;
pub fn background_svg(rectangle: text_box::Rectangle, fill: &str) -> String {
    let left = rectangle.x;
    let top = rectangle.y;
    let right = rectangle.x + rectangle.width;
    let bottom = rectangle.y + rectangle.height;
    format!(
        "<defs>\
         <linearGradient id=\"tb-shadow-top\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\
         <stop offset=\"0\" stop-color=\"#000000\" stop-opacity=\"0.33\"/>\
         <stop offset=\"1\" stop-color=\"#000000\" stop-opacity=\"0\"/></linearGradient>\
         <linearGradient id=\"tb-shadow-left\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\">\
         <stop offset=\"0\" stop-color=\"#000000\" stop-opacity=\"0.13\"/>\
         <stop offset=\"1\" stop-color=\"#000000\" stop-opacity=\"0\"/></linearGradient>\
         <linearGradient id=\"tb-shadow-right\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\">\
         <stop offset=\"0\" stop-color=\"#ffffff\" stop-opacity=\"0.8\"/>\
         <stop offset=\"1\" stop-color=\"#ffffff\" stop-opacity=\"0.8\"/></linearGradient>\
         <linearGradient id=\"tb-shadow-bottom\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\
         <stop offset=\"0\" stop-color=\"#ffffff\" stop-opacity=\"0.8\"/>\
         <stop offset=\"1\" stop-color=\"#ffffff\" stop-opacity=\"0.8\"/></linearGradient>\
         </defs>\
         <g clip-path=\"url(#text-box-clip)\">\
         <rect x=\"{left}\" y=\"{top}\" width=\"{}\" height=\"{}\" fill=\"{fill}\"/>\
         <rect x=\"{left}\" y=\"{top}\" width=\"{}\" height=\"{}\" fill=\"url(#card-noise)\" opacity=\"0.28\"/>\
         <rect x=\"{left}\" y=\"{top}\" width=\"{}\" height=\"6\" fill=\"url(#tb-shadow-top)\"/>\
         <rect x=\"{left}\" y=\"{top}\" width=\"7\" height=\"{}\" fill=\"url(#tb-shadow-left)\"/>\
         <rect x=\"{}\" y=\"{top}\" width=\"4\" height=\"{}\" fill=\"url(#tb-shadow-right)\"/>\
         <rect x=\"{left}\" y=\"{}\" width=\"{}\" height=\"3\" fill=\"url(#tb-shadow-bottom)\"/>\
         </g>",
        rectangle.width,
        rectangle.height,
        rectangle.width,
        rectangle.height,
        rectangle.width,
        rectangle.height,
        bottom - 3.0,
        rectangle.width,
        right - 4.0,
        rectangle.height
    )
}

// no test_usage necessary
