use forge::{imgui,sys::imgui::ImVec2};
#[unsafe(no_mangle)]
pub extern "C" fn compendium_sprite_preview(id:u32,x:f32,y:f32,w:f32,h:f32){
 let Some(&source)=super::ui_pixels::SOURCE.get(id as usize)else{return;};
 let Some(&tint)=super::ui_pixels::TINT.get(id as usize)else{return;};
 #[cfg(target_arch="arm")]
 if atlas::draw(source as usize,tint,[x,y,w,h]){return;}
 let Some(sprite) = super::ui_pixels::SPRITES.get(source as usize) else { return };
 let draw = imgui::DrawList::foreground();
 let scale_x = w / sprite.size;
 let scale_y = h / sprite.size;
 for &(px, py, width, color) in sprite.runs {
  let left = ImVec2 { x: x + f32::from(px) * scale_x, y: y + f32::from(py) * scale_y };
  let right = ImVec2 {
   x: x + f32::from(px + width) * scale_x,
   y: y + f32::from(py + 1) * scale_y,
  };
  draw.add_rect_filled(left, right, tint_run(color, tint), 0.0);
 }
}

fn tint_run(color: u32, tint: u32) -> u32 {
 if tint == 0x00ff_ffff { return color & 0xfff8_fcf8; }
 let channel = |shift: u32, mask: u32| {
  let product: u32 = ((color >> shift) & 255) * ((tint >> shift) & 255);
  // Round division by 255 exactly for two 8-bit channels without an ARM division call.
  let rounded = product + 128;
  (((rounded + (rounded >> 8)) >> 8) & mask) << shift
 };
 (color & 0xff00_0000) | channel(0, 248) | channel(8, 252) | channel(16, 248)
}

// Utility draws from the ImGui thread only. Keep registered textures alive for
// the context. Recolored items share source pixels, including across screens.
#[cfg(target_arch="arm")]
mod atlas {
    use forge::{imgui,sys::imgui::{self as sys,ImVec2,ImTextureRef_c}};
    use crate::ui_pixels::SPRITES;

    const PER_PAGE: usize = 32;
    const PAGES: usize = 8;
    static mut CACHE: [Option<ImTextureRef_c>; PAGES] = [None; PAGES];
    static mut FAILED: [bool; PAGES] = [false; PAGES];

    pub fn reset() {
        unsafe { CACHE = [None; PAGES]; FAILED = [false; PAGES]; }
    }

    pub fn draw(id: usize, tint: u32, [x,y,w,h]: [f32;4]) -> bool {
        let Some(sprite) = SPRITES.get(id) else {return false};
        // Only cache small icons. The large illustrations use the original path.
        let page = id / PER_PAGE;
        if page >= PAGES || sprite.size > 64.0 {return false}
        let tex = unsafe {
            if FAILED[page] {return false}
            if CACHE[page].is_none() {
                CACHE[page] = upload(page);
            }
            let Some(tex) = CACHE[page] else {FAILED[page] = true;return false};
            tex
        };
        let (u,v) = origin(id);
        let uv = |n:f32| ImVec2{x:(u as f32+n)/WIDTH as f32,y:(v as f32+n)/HEIGHT as f32};
        imgui::DrawList::foreground().add_image(tex,ImVec2{x,y},ImVec2{x:x+w,y:y+h},
            uv(0.0),uv(sprite.size),tint | 0xff000000);
        true
    }

    // One transparent pixel of padding prevents neighboring icons bleeding in.
    const WIDTH: usize = 8*66;
    const HEIGHT: usize = 4*66;
    fn origin(id:usize)->(usize,usize){(id%8*66+1,id%PER_PAGE/8*66+1)}

    fn upload(page:usize)->Option<ImTextureRef_c>{
        unsafe {
            let tex = sys::ImTextureData_ImTextureData();
            if tex.is_null(){return None}
            sys::ImTextureData_Create(tex,sys::ImTextureFormat::RGBA32,WIDTH as i32,HEIGHT as i32);
            let pixels = sys::ImTextureData_GetPixels(tex).cast::<u32>();
            if pixels.is_null(){sys::ImTextureData_destroy(tex);return None}
            let pixels = core::slice::from_raw_parts_mut(pixels,WIDTH*HEIGHT);
            pixels.fill(0);
            for (id,sprite) in SPRITES.iter().enumerate().skip(page*PER_PAGE).take(PER_PAGE){
                if sprite.size > 64.0 {continue}
                let (x,y) = origin(id);
                for &(px,py,len,color) in sprite.runs {
                    let start = (y+py as usize)*WIDTH+x+px as usize;
                    pixels[start..start+len as usize].fill(color);
                }
            }
            sys::igRegisterUserTexture(tex);
            Some(sys::ImTextureData_GetTexRef(tex))
        }
    }
}
#[cfg(target_arch="arm")]
pub use atlas::reset as reset_atlas;
