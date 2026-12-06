//! Offline UI adapter: never invent native recipe, event, or quest unlocks.
//! Full skill arithmetic, search and UI still use the production modules.
use core::sync::atomic::{AtomicU8,Ordering};
static HUB:AtomicU8=AtomicU8::new(255);
pub fn begin()->bool{HUB.store(255,Ordering::Relaxed);true}
pub fn begin_plan(_village:u8,hub:u8)->bool{HUB.store(hub,Ordering::Relaxed);true}
pub fn ready()->bool{true}
pub fn tick()->bool{true}
pub fn planning()->bool{true}
pub fn tier(_hub:&str,_stars:u8)->Option<bool>{None}
pub fn decoration(_native:u16)->Option<bool>{None}
pub fn armor(a:&crate::armor_data::Armor)->Option<bool>{
 if super::armor_rank_allowed(a.rarity,crate::set_player::snapshot().hr,HUB.load(Ordering::Relaxed)){None}else{Some(false)}
}
