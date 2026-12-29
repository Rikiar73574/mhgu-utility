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
 #[cfg(target_arch="arm")]crate::ui_art::reset_atlas();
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
 (*cfg).MergeMode=true;
 if let Some((bytes,len))=super::language::font_data(true){
  sys::ImFontAtlas_AddFontFromMemoryTTF(atlas,bytes.cast(),len as i32,raster_size,cfg,RANGES.as_ptr());
 }
 if let Some((bytes,len))=cjk{
  sys::ImFontAtlas_AddFontFromMemoryTTF(atlas,bytes.cast(),len as i32,raster_size,cfg,CJK_RANGES.as_ptr());
 }
 (*cfg).MergeMode=false;
 HEADING_FONT=sys::ImFontAtlas_AddFontFromMemoryTTF(atlas,data::FONT.as_ptr()as *mut _,data::FONT.len()as i32,64.0,cfg,HEADING_RANGES.as_ptr());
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
  if HEADING_FONT.is_null()||!text.is_ascii(){draw_text(d,font(),size,pos,crate::ui_theme::GOLD,text);return;}
  let snap=|v:f32|((v+if v<0.0{-0.5}else{0.5})as i32)as f32;
  let pos=ImVec2{x:snap(pos.x),y:snap(pos.y-size*0.1875)};
  sys::ImDrawList_AddText_FontPtr(d.raw(),HEADING_FONT,size*1.5,pos,crate::ui_theme::GOLD,text.as_ptr(),text.as_ptr().add(text.len()),0.0,core::ptr::null());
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
 // Each sprite run crosses the plugin boundary. Keep recurring frames constant-cost.
 let [x,y,w,h]=rect;
 let ink=if id==0{crate::ui_theme::EDGE}else{color};
 d.add_rect(ImVec2{x,y},ImVec2{x:x+w,y:y+h},ink,0.0,scale.max(1.0),sys::ImDrawFlags::None);
 let edge=(3.0*scale).min(w/3.0).min(h/3.0);
 for x in [x,x+w-edge]{for y in [y,y+h-edge]{
  d.add_rect_filled(ImVec2{x,y},ImVec2{x:x+edge,y:y+edge},ink,0.0);
 }}
}
/// Sample the same vertical gradient on both sides of the model cutout.
pub fn background(d:&imgui::DrawList,rect:[f32;4],source:[f32;4]){
 let[x,y,w,h]=rect;
 let[_,sy,_,sh]=source;
 let top=panel_color(48.0,sy);
 let bottom=panel_color(48.0,sy+sh);
 let a=ImVec2{x,y};let b=ImVec2{x:x+w,y:y+h};
 d.add_rect_filled(a,b,crate::ui_theme::BG,0.0);
 d.add_rect_filled_multicolor(a,b,top,top,bottom,bottom);
 d.add_rect_filled(a,b,0x9c000000,0.0);
}
fn panel_color(x:f32,y:f32)->u32{
 let gx=((x-12.0)/4.5).clamp(0.0,16.0);let gy=((y-12.0)*12.0/70.0).clamp(0.0,12.0);
 let col=(gx as usize).min(15);let row=(gy as usize).min(11);let fx=gx-col as f32;let fy=gy-row as f32;
 let colors=[data::PANEL_GRID[row*17+col],data::PANEL_GRID[row*17+col+1],data::PANEL_GRID[(row+1)*17+col],data::PANEL_GRID[(row+1)*17+col+1]];
 let channel=|shift:u32|{let v=colors.map(|c|((c>>shift)&255)as f32);((v[0]*(1.0-fx)*(1.0-fy)+v[1]*fx*(1.0-fy)+v[2]*(1.0-fx)*fy+v[3]*fx*fy)as u32)<<shift};
 channel(0)|channel(8)|channel(16)|channel(24)
}
pub fn title(d:&imgui::DrawList,rect:[f32;4]){
 let[x,y,w,h]=rect;if w<=0.0||h<=0.0{return;}
 d.add_rect_filled(ImVec2{x,y},ImVec2{x:x+w,y:y+h},0xff0f1214,0.0);
 d.add_rect_filled(ImVec2{x,y:y+h-1.0},ImVec2{x:x+w,y:y+h},crate::ui_theme::EDGE,0.0);
}
pub fn book(d:&imgui::DrawList,rect:[f32;4]){
 let [x,y,w,h]=rect;
 let ink=0xffffe0b0;
 for left in [x,x+w*0.5]{
  d.add_rect(ImVec2{x:left,y:y+h*0.15},ImVec2{x:left+w*0.5,y:y+h*0.85},ink,0.0,(w*0.05).max(1.0),sys::ImDrawFlags::None);
  for line in [0.35,0.52]{
   d.add_rect_filled(ImVec2{x:left+w*0.12,y:y+h*line},ImVec2{x:left+w*0.38,y:y+h*(line+0.06)},ink,0.0);
  }
 }
}
/// `size` is the visible native cap height; `pos` is its top-left in pixels.
pub fn heading(d:&imgui::DrawList,size:f32,pos:ImVec2,text:&str){heading_text(d,size,pos,text);}
fn english_heading_width(size:f32,text:&str)->f32{text.chars().map(|ch|data::WIDTHS.binary_search_by_key(&(ch as u32),|v|v.0).ok().map_or(size*0.5,|i|data::WIDTHS[i].1 as f32/1024.0*size*1.5)).sum()}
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
