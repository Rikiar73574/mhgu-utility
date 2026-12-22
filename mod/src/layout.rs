use super::{Ui,world};
pub fn category(site:&str)->usize{match site{"Mine"=>0,"Bug"=>1,"Gather"=>3,_=>2}}
pub const CATEGORIES:[&str;4]=["Mining","Bugs","Fishing","Gathering"];
pub fn root(mut id:usize)->usize{while world::TREE[id].parent>=0{id=world::TREE[id].parent as usize;}id}
pub fn family(u:&mut Ui,down:bool,steps:usize){if u.count==0{return;}for _ in 0..steps{let current=root(u.results[u.selected]as usize);let mut previous=None;let mut next=None;let mut last=usize::MAX;for(i,&id)in u.results[..u.count].iter().enumerate(){let r=root(id as usize);if r==last{continue;}last=r;if r<current{previous=Some(i);}else if r>current{next=Some(i);break;}}if let Some(i)=if down{next}else{previous}{u.selected=i;}else{break;}}}
pub fn navigate(u:&mut Ui,p:u32){if u.count==0{return;}super::tree_outline::prepare(u);let id=u.results[u.selected]as usize;let n=&world::TREE[id];
 if p&((1<<8)|(1<<9))!=0{family(u,p&(1<<9)!=0,1);super::tree_outline::prepare(u);return;}
 if p&(1<<2)!=0{super::tree_outline::toggle_all(u);return;}
 if p&(1<<12)!=0{if super::tree_outline::has_children(u,id)&&super::tree_outline::is_open(id){super::tree_outline::toggle(u,id);}else if n.parent>=0{if let Some(i)=u.results[..u.count].iter().position(|&i|i as i32==n.parent){u.selected=i;}}return;}
 if p&(1<<14)!=0{if super::tree_outline::has_children(u,id)&&!super::tree_outline::is_open(id){super::tree_outline::toggle(u,id);}else if let Some(i)=u.results[..u.count].iter().position(|&i|world::TREE[i as usize].parent==id as i32){u.selected=i;}return;}
 if p&(1<<15)!=0{super::tree_outline::move_rows(u,true,1);}if p&(1<<13)!=0{super::tree_outline::move_rows(u,false,1);}
}
