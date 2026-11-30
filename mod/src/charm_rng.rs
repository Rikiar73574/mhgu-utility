//! Pure MHGU 1.4 charm prediction. Never calls or changes the game's RNG.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Rng(pub [u32;4]);
impl Rng{pub fn step(&mut self)->u32{let[x,y,z,w]=self.0;let t=x^(x<<15);let next=w^(w>>21)^t^(t>>4);self.0=[y,z,w,next];next}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]pub struct Charm{pub item:u16,pub trees:[u8;2],pub points:[i8;2],pub slots:u8,pub kind:u8}
pub struct Table{pub first:&'static[(u8,u8,u8)],pub second:&'static[(u8,u8,u8)],pub single_threshold:u32,pub slots:&'static[(u8,u8,u8)]}
#[path="charm_tables.rs"]mod tables;
pub fn generate(rng:&mut Rng,item:u16,appraisal:bool)->Option<Charm>{
 if appraisal&&matches!(item,357|358){rng.step();return Some(Charm{item,..Charm::default()});}
 let table=match item{353=>&tables::T0,354=>&tables::T1,355=>&tables::T2,356=>&tables::T3,_=>return None};
 let mut state=*rng;let mut r=[0;7];let mut states=[*rng;7];for i in 0..7{r[i]=state.step();states[i]=state;}
 let (first,lo,hi)=table.first[r[0]as usize%table.first.len()];let(second,neg,max)=table.second[r[3]as usize%table.second.len()];
 let p1=(r[1]%(hi-lo+1)as u32)as i8+lo as i8;
 let two=r[2]%100>=table.single_threshold;
 let(p2,slotroll,used)=if !two{(0,r[3],4)}else if appraisal{(if r[4]%2==0{(r[5]%(neg as u32+1))as i8-neg as i8}else{(r[5]%max as u32+1)as i8},r[6],7)}else{((r[4]%max as u32+1)as i8,r[5],6)};
 // Negative secondary points remain on the charm but do not improve slot quality.
 let quality2=if first==second||p2<0{0}else{p2 as u32};let fill=((p1 as u32*max as u32+quality2*hi as u32)*10/(hi as u32*max as u32))as usize;
 let(a,b,c)=table.slots[fill.clamp(1,20)];let roll=(slotroll%100)as u8;let slots=if roll>=c{3}else if roll>=b{2}else if roll>=a{1}else{0};
 let score=slots as usize*2+fill;let kind=match item{353=>if score>=8{2}else{1},354=>if score>=8{4}else{3},355=>if score>=13{7}else if score>=8{6}else{5},_=>if score>=13{10}else if score>=8{9}else{8}};
 let mut trees=[first,if two{second}else{0}];let mut points=[p1,p2];if trees[1]==trees[0]||points[1]==0{trees[1]=0;points[1]=0;}if points[0]==0{trees=[trees[1],0];points=[points[1],0];}
 *rng=states[used-1];Some(Charm{item,trees,points,slots,kind})
}
pub const MAX_CHARMS:usize=150;
#[derive(Clone,Copy)]pub struct Batch{pub charms:[Charm;MAX_CHARMS],pub len:usize,pub after:Rng}
impl Batch{pub const fn empty()->Self{Self{charms:[Charm{item:0,trees:[0;2],points:[0;2],slots:0,kind:0};MAX_CHARMS],len:0,after:Rng([0;4])}}}
pub fn appraise(before:Rng,items:&[u16])->Option<Batch>{if items.is_empty()||items.len()>MAX_CHARMS||items.iter().any(|v|!(353..=358).contains(v)){return None;}let mut result=Batch::empty();let mut rng=before;for &item in items{result.charms[result.len]=generate(&mut rng,item,true)?;result.len+=1;}result.after=rng;Some(result)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Status{Upcoming(u32),Now,Missed,Lost}
#[derive(Clone,Copy)]pub struct Target{pub state:Rng,last:Rng,pub remaining:u32,pub status:Status}
impl Target{
 pub fn new(last:Rng,state:Rng,remaining:u32)->Self{Self{last,state,remaining,status:if remaining==0{Status::Now}else{Status::Upcoming(remaining)}}}
 pub fn update(&mut self,now:Rng)->Status{if matches!(self.status,Status::Lost|Status::Missed){return self.status;}let mut r=self.last;let mut found=None;for d in 0..=8192{if r==now{found=Some(d);break;}r.step();}self.last=now;self.status=match found{None=>Status::Lost,Some(n)if n>self.remaining=>Status::Missed,Some(n)=>{self.remaining-=n;if now==self.state{Status::Now}else{Status::Upcoming(self.remaining)}}};self.status}
}
/// Conservative deadline using observed RNG rate and one second confirmation margin.
pub fn reachable(distance:u32,rate:f32,seconds:f32)->bool{rate.is_finite()&&rate>0.0&&seconds.is_finite()&&seconds>1.0&&(distance as f32)<rate*(seconds-1.0)}
/// Check a positive target jointly with slot probabilities, not independent maxima.
pub fn attainable(item:u16,trees:[u8;2],points:[i8;2],slots:u8)->bool{
 let table=match item{353=>&tables::T0,354=>&tables::T1,355=>&tables::T2,356=>&tables::T3,_=>return false};if slots>3{return false;}
 let matches=|t:[u8;2],p:[i8;2]|(0..2).all(|i|trees[i]==0||(0..2).any(|j|t[j]==trees[i]&&p[j]>=points[i]));
 for &(a,lo,hi)in table.first{for &(b,_,max)in table.second{
  if trees.iter().any(|t|*t!=0&&*t!=a&&*t!=b){continue;}
  for p in lo..=hi{for q in 0..=max{if a==b&&q!=0{continue;}let t=[a,if q==0{0}else{b}];if !matches(t,[p as i8,q as i8]){continue;}
   let fill=((p as u32*max as u32+q as u32*hi as u32)*10/(hi as u32*max as u32))as usize;let(x,y,z)=table.slots[fill.clamp(1,20)];let threshold=match slots{0=>0,1=>x,2=>y,_=>z};if threshold<100{return true;}
  }}
 }}false
}

pub fn skill_allowed(item:u16,tree:u8)->bool{let table=match item{353=>&tables::T0,354=>&tables::T1,355=>&tables::T2,356=>&tables::T3,_=>return false};table.first.iter().chain(table.second.iter()).any(|r|r.0==tree)}
