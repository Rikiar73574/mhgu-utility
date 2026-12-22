//! Shared branch lanes within a connected weapon family.
pub const CARD_W:f32=188.0;pub const CARD_H:f32=54.0;pub const X_STEP:f32=204.0;pub const Y_STEP:f32=62.0;
pub struct Lanes{rows:[u16;512],pub count:usize}
impl Lanes{pub fn row(&self,row:u16)->usize{self.rows.get(row as usize).map_or(row as usize,|&v|(v&0x7fff)as usize)}}
pub fn lanes(nodes:impl IntoIterator<Item=(u8,u16)>,depth:u8)->Lanes{
 let mut rows=[0;512];for(d,r)in nodes{if (depth..=depth.saturating_add(4)).contains(&d){if let Some(v)=rows.get_mut(r as usize){*v=1;}}}
 let mut count=0;for v in &mut rows{let occupied=*v;*v=count;count+=occupied;}Lanes{rows,count:count as usize}
}
pub fn split(s:&str,width:f32,measure:impl Fn(&str)->f32)->usize{
 if measure(s)<=width{return 0;}
 s.char_indices().filter(|(_,ch)|ch.is_whitespace()).min_by(|(a,_),(b,_)|{
  let a=measure(&s[..*a]).max(measure(s[*a..].trim_start()));let b=measure(&s[..*b]).max(measure(s[*b..].trim_start()));a.partial_cmp(&b).unwrap_or(core::cmp::Ordering::Equal)
 }).map_or(0,|(i,_)|i)
}
