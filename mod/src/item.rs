use super::{Ui,item_data};
pub fn active(u:&Ui)->bool{u.detail<item_data::ITEMS.len()}
// Item pages keep their rank filter in the detail recipe slot; detail history
// already preserves it along with group and row focus.
pub fn visible(u:&Ui,row:&item_data::Row)->bool{super::item_layout::matches(u.recipe,row.text()[2])}
pub fn kind(group:&item_data::Group)->usize{if group.loc>=0{0}else if super::quest_data::MONSTERS.contains(&group.name){1}else if group.name=="Quest rewards"{2}else{3}}
pub const SECTIONS:[&str;4]=["Gathering","Monster drops","Quest rewards","Other sources"];
pub enum Block{Section(usize,f32,usize),Group(usize,[f32;4])}
pub fn blocks(u:&Ui,mut emit:impl FnMut(Block))->f32{
 let groups=item_data::ITEMS[u.detail].groups;let mut y=0.0;
 for section in 0..4{let count=groups.iter().filter(|g|kind(g)==section).map(|g|g.rows.iter().filter(|r|visible(u,r)).count()).sum::<usize>();if count==0{continue;}
  emit(Block::Section(section,y,count));let mut columns=super::item_layout::Columns::new(y+35.0,section<2);
  for(i,g)in groups.iter().enumerate(){if kind(g)!=section{continue;}let rows=g.rows.iter().filter(|r|visible(u,r)).count();if rows>0{emit(Block::Group(i,if section==2{columns.table(rows,24.0)}else{columns.add(rows)}));}}
  y=columns.bottom()+6.0;
 }y
}
pub fn group(u:&mut Ui,index:usize){let groups=item_data::ITEMS[u.detail].groups;if let Some((i,_))=groups.get(index).and_then(|g|g.rows.iter().enumerate().find(|(_,r)|visible(u,r))){u.link=index;u.scroll=i;}}
pub fn rank(u:&mut Ui,index:usize){u.recipe=index.min(3);if let Some(row)=item_data::ITEMS[u.detail].groups.get(u.link).and_then(|g|g.rows.iter().enumerate().find(|(_,r)|visible(u,r))).map(|(i,_)|i){u.scroll=row;}else if let Some(i)=item_data::ITEMS[u.detail].groups.iter().position(|g|g.rows.iter().any(|r|visible(u,r))){group(u,i);}else{u.link=0;u.scroll=0;}}
fn adjacent(u:&mut Ui,down:bool){let mut previous=None;let mut found=false;let mut next=None;blocks(u,|block|{if let Block::Group(g,_) =block{for(r,row)in item_data::ITEMS[u.detail].groups[g].rows.iter().enumerate(){if !visible(u,row){continue;}if g==u.link&&r==u.scroll{found=true;if !down{next=previous;}}else if !found{previous=Some((g,r));}else if down&&next.is_none(){next=Some((g,r));}}}});if let Some((g,r))=next{u.link=g;u.scroll=r;}}
pub fn scroll(u:&mut Ui,down:bool,step:usize){for _ in 0..step{adjacent(u,down);}}
fn next_group(u:&mut Ui,down:bool){let mut previous=None;let mut found=false;let mut next=None;blocks(u,|b|if let Block::Group(i,_) = b{if i==u.link{found=true;if !down{next=previous;}}else if !found{previous=Some(i);}else if down&&next.is_none(){next=Some(i);}});if let Some(i)=next{group(u,i);}}
pub fn open_source(u:&mut Ui,index:usize){
 let Some(row)=item_data::ITEMS.get(u.detail).and_then(|item|item.groups.get(u.link)).and_then(|g|g.rows.get(index))else{return;};
 let Some(target)=row.link().filter(|&id|id<super::catalog::ENTRIES.len())else{return;};
 let fields=row.text();let level=fields[0].rsplit_once(" LV").and_then(|(_,v)|v.parse::<u8>().ok());u.scroll=index;super::enter(u,target);
 if target>=item_data::ITEMS.len(){if let Some(id)=level.and_then(|level|super::world::TREE.iter().position(|n|n.entry as usize==target&&n.level==level)){super::weapon::select(u,id);if fields[1]=="Upgrade"{if let Some(recipe)=super::weapon_data::WEAPONS[id].recipes.iter().position(|r|r.label=="Upgrade"){u.recipe=recipe;}}}}
}
pub fn input(u:&mut Ui,p:u32){if p&(1<<9)!=0{rank(u,(u.recipe+1)%4);}if p&(1<<8)!=0{rank(u,(u.recipe+3)%4);}if p&(1<<14)!=0{next_group(u,true);}if p&(1<<12)!=0{next_group(u,false);}if p&(1<<15)!=0{scroll(u,true,1);}if p&(1<<13)!=0{scroll(u,false,1);}if p&1!=0{open_source(u,u.scroll);}}
