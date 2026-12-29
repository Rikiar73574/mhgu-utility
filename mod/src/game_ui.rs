// Native MHGU frame artwork and locally prepared proportional glyph outlines.
use forge::{imgui,sys::imgui::{self as sys,ImVec2}};
use super::game_ui_data as data;
static RANGES:&[u16]=&[32,383,0x2014,0x2015,0x2019,0x2019,0x2026,0x2026,0x2190,0x2192,0x2605,0x2605,0];
static CJK_RANGES:&[u16]=&[0x20,0x024f,0x2000,0x206f,0x3000,0x30ff,0x31f0,0x31ff,0x3400,0x9fff,0xac00,0xd7a3,0xff00,0xffef,0];
static SYMBOLS:&[u16]=&[0x2190,0x2192,0x25b6,0x25b6,0x2605,0x2605,0];
static HEADING_RANGES:&[u16]=&[32,126,0];
static mut HEADING_FONT:*mut sys::ImFont=core::ptr::null_mut();
static mut FONT:*mut sys::ImFont=core::ptr::null_mut();

#[unsafe(no_mangle)]pub extern "C" fn forge_onImGuiInit(_: *mut core::ffi::c_void,_: *mut core::ffi::c_void,_: *mut core::ffi::c_void){unsafe{
 FONT=core::ptr::null_mut();
 HEADING_FONT=core::ptr::null_mut();
 super::language::init();
 let atlas=imgui::get_io().Fonts;if atlas.is_null(){return;}
 let cfg=sys::ImFontConfig_ImFontConfig();if cfg.is_null(){return;}
 (*cfg).FontDataOwnedByAtlas=false;(*cfg).PixelSnapH=false;
 let cjk=super::language::font_data(false);
 // Keep the large CJK fallback at the existing atlas raster size.
 let raster_size=if cjk.is_some(){24.0}else{64.0};
 FONT=sys::ImFontAtlas_AddFontFromMemoryTTF(atlas,crate::ui_font::FONT.as_ptr()as *mut _,crate::ui_font::FONT.len()as i32,raster_size,cfg,RANGES.as_ptr());
 (*cfg).MergeMode=true;
 let _=sys::ImFontAtlas_AddFontFromMemoryTTF(atlas,crate::ui_font::symbols::FONT.as_ptr()as *mut _,crate::ui_font::symbols::FONT.len()as i32,raster_size,cfg,SYMBOLS.as_ptr());
 (*cfg).MergeMode=false;
 HEADING_FONT=sys::ImFontAtlas_AddFontFromMemoryTTF(atlas,crate::ui_font::heading::FONT.as_ptr()as *mut _,crate::ui_font::heading::FONT.len()as i32,64.0,cfg,HEADING_RANGES.as_ptr());

 (*cfg).MergeMode=true;
 if let Some((bytes,len))=super::language::font_data(true){
  sys::ImFontAtlas_AddFontFromMemoryTTF(atlas,bytes.cast(),len as i32,raster_size,cfg,RANGES.as_ptr());
 }
 if let Some((bytes,len))=cjk{
  sys::ImFontAtlas_AddFontFromMemoryTTF(atlas,bytes.cast(),len as i32,raster_size,cfg,CJK_RANGES.as_ptr());
 }
 sys::ImFontConfig_destroy(cfg);
}}
pub fn font()->*mut sys::ImFont{unsafe{if FONT.is_null(){imgui::ImFont::current().raw()}else{FONT}}}
fn draw_text(d:&imgui::DrawList,font:*mut sys::ImFont,size:f32,pos:ImVec2,color:u32,text:&str){
 let snap=|v:f32|((v+if v<0.0{-0.5}else{0.5})as i32)as f32;
 let pos=ImVec2{x:snap(pos.x),y:snap(pos.y-size*crate::ui_font::TOP)};
 unsafe{sys::ImDrawList_AddText_FontPtr(d.raw(),font,size*crate::ui_font::SCALE,pos,color,text.as_ptr(),text.as_ptr().add(text.len()),0.0,core::ptr::null());}
}
pub fn text(d:&imgui::DrawList,font:*mut sys::ImFont,size:f32,pos:ImVec2,color:u32,text:&str){
 super::language::translated(text,|text|draw_text(d,font,size,pos,color,text));
}
fn heading_text(d:&imgui::DrawList,size:f32,pos:ImVec2,text:&str){
 super::language::translated(text,|text|unsafe{
  if HEADING_FONT.is_null()||!text.is_ascii(){draw_text(d,font(),size,pos,0xff8fc8e3,text);return;}
  let snap=|v:f32|((v+if v<0.0{-0.5}else{0.5})as i32)as f32;
  let pos=ImVec2{x:snap(pos.x),y:snap(pos.y-size*crate::ui_font::heading::TOP)};
  sys::ImDrawList_AddText_FontPtr(d.raw(),HEADING_FONT,size*crate::ui_font::heading::SCALE,pos,0xff8fc8e3,text.as_ptr(),text.as_ptr().add(text.len()),0.0,core::ptr::null());
 });
}
fn localized_width(size:f32,text:&str)->f32{
 if text.is_ascii(){return english_width(size,text);}
 let font=font();
 if font.is_null(){return english_width(size,text);}
 unsafe{sys::ImFont_CalcTextSizeA(font,size*crate::ui_font::SCALE,f32::MAX,0.0,text.as_ptr(),text.as_ptr().add(text.len()),core::ptr::null_mut()).x}
}
pub fn width(size:f32,text:&str)->f32{super::language::translated(text,|text|localized_width(size,text))}
pub fn heading_width(size:f32,text:&str)->f32{
 super::language::translated(text,|text|if text.is_ascii(){english_heading_width(size,text)}else{localized_width(size,text)})
}
fn tint(color:u32,mul:u32)->u32{
 let channel=|shift:u32|(((color>>shift)&255)*((mul>>shift)&255)/255)<<shift;
 channel(0)|channel(8)|channel(16)|channel(24)
}
fn part(d:&imgui::DrawList,id:usize,source:[f32;4],target:[f32;4],color:u32){
 let sprite=&data::SPRITES[id];let [sx,sy,sw,sh]=source;let [x,y,w,h]=target;if sw<=0.0||sh<=0.0||w<=0.0||h<=0.0{return;}
 for &(px,py,pw,ph,c) in sprite.runs{
  let left=(px as f32).max(sx);let top=(py as f32).max(sy);let right=((px+pw)as f32).min(sx+sw);let bottom=((py+ph)as f32).min(sy+sh);
  if right<=left||bottom<=top{continue;}
  d.add_rect_filled(ImVec2{x:x+(left-sx)*w/sw,y:y+(top-sy)*h/sh},ImVec2{x:x+(right-sx)*w/sw,y:y+(bottom-sy)*h/sh},tint(c,color),0.0);
 }
}
pub fn frame(d:&imgui::DrawList,id:usize,rect:[f32;4],color:u32,scale:f32){
 let p=&data::SPRITES[id];let [x,y,w,h]=rect;let edge=(8.0*scale).min(w/3.0).min(h/3.0);
 let xs=[0.0,12.0,p.w as f32-12.0,p.w as f32];let ys=[0.0,12.0,p.h as f32-12.0,p.h as f32];
 let dx=[x,x+edge,x+w-edge,x+w];let dy=[y,y+edge,y+h-edge,y+h];
 for row in 0..3{for col in 0..3{if row==1&&col==1{continue;}part(d,id,[xs[col],ys[row],xs[col+1]-xs[col],ys[row+1]-ys[row]],[dx[col],dy[row],dx[col+1]-dx[col],dy[row+1]-dy[row]],color);}}
}
/// Slim dark header shared by Utility and Set Builder. The caller places the label and controls.
pub fn title(d:&imgui::DrawList,rect:[f32;4]){
 let[x,y,w,h]=rect;if w<=0.0||h<=0.0{return;}
 let scale=h/39.0;
 d.add_rect_filled(ImVec2{x,y},ImVec2{x:x+w,y:y+h},0xff181614,0.0);
 d.add_rect_filled(ImVec2{x,y:y+h-scale},ImVec2{x:x+w,y:y+h},0xff64869d,0.0);
 d.add_rect_filled(ImVec2{x:x+10.0*scale,y:y+10.0*scale},ImVec2{x:x+12.0*scale,y:y+h-10.0*scale},0xff8fc8e3,0.0);
}
/// `size` is the visible serif cap height; `pos` is its top-left, in screen pixels.
pub fn heading(d:&imgui::DrawList,size:f32,pos:ImVec2,text:&str){heading_text(d,size,pos,text);}
fn english_heading_width(size:f32,text:&str)->f32{text.chars().map(|ch|crate::ui_font::heading::WIDTHS.binary_search_by_key(&(ch as u32),|v|v.0).ok().map_or(size*0.5,|i|crate::ui_font::heading::WIDTHS[i].1 as f32/1024.0*size*crate::ui_font::heading::SCALE)).sum()}
// Vector silhouettes and native-font labels avoid magnifying a 24px button bitmap.
fn circle_prompt(d:&imgui::DrawList,rect:[f32;4],label:&str){let[x,y,w,h]=rect;let center=ImVec2{x:x+w/2.0,y:y+h/2.0};let r=w.min(h)/2.0;d.add_circle_filled(center,r,0xffeeeeee,40);d.add_circle_filled(center,(r-w*0.075).max(0.0),0xff1a1714,40);let size=h*0.60;let width=width(size,label);text(d,font(),size,ImVec2{x:x+(w-width)/2.0,y:y+h*0.16},0xffeeeeee,label);}
pub fn button(d:&imgui::DrawList,index:usize,rect:[f32;4]){circle_prompt(d,rect,["Y","X","A","B"][index.min(3)]);}


/// Shoulder and clicked-stick glyphs from the native button atlas.
pub fn control(d:&imgui::DrawList,index:usize,rect:[f32;4]){
 if index<4{let[x,y,w,h]=rect;d.add_rect_filled(ImVec2{x,y:y+h*0.10},ImVec2{x:x+w,y:y+h*0.90},0xffeeeeee,w*0.13);d.add_rect_filled(ImVec2{x:x+w*0.07,y:y+h*0.17},ImVec2{x:x+w*0.93,y:y+h*0.83},0xffeeeeee,w*0.08);}
 else if index<6{circle_prompt(d,rect,if index==4{"L"}else{"R"});}
 else{part(d,9+index,[0.0,0.0,24.0,24.0],rect,u32::MAX);}
}

fn english_width(size:f32,text:&str)->f32{text.chars().map(|ch|crate::ui_font::WIDTHS.binary_search_by_key(&(ch as u32),|v|v.0).ok().map(|i|crate::ui_font::WIDTHS[i].1 as f32/1024.0*size*crate::ui_font::SCALE).unwrap_or_else(||data::WIDTHS.binary_search_by_key(&(ch as u32),|v|v.0).ok().map_or(size*0.5,|i|data::WIDTHS[i].1 as f32/1024.0*size*crate::ui_font::SCALE))).sum()}
