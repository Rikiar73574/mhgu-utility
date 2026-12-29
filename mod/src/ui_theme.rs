//! Shared native menu geometry; independent of game state and input.
pub const BG:u32=0xff0e1217;
pub const PANEL:u32=0xdc0e1217;
pub const EDGE:u32=0xff405d75;
pub const CYAN:u32=0xffdc9938;
pub const TEXT:u32=0xffe1ecee;
pub const MUTED:u32=0xff9bb9c6;
pub const GOLD:u32=0xff43cbf0;
pub const SELECTED:u32=0xff182738;
pub fn center(rect:[f32;4],width:f32,height:f32)->[f32;2]{
 let[x,y,w,h]=rect;[x+(w-width)*0.5,y+(h-height)*0.5]
}
pub fn tab(x:f32,text_width:f32)->[f32;4]{[x,9.0,text_width+24.0,32.0]}
/// Sample one continuous native panel, including around the armor-model cutout.
pub fn texture(rect:[f32;4],bounds:[f32;2])->[f32;4]{
 let[x,y,w,h]=rect;let[bw,bh]=bounds;
 [12.0+x/bw*72.0,12.0+y/bh*70.0,w/bw*72.0,h/bh*70.0]
}
