//! Compact source-table geometry; coordinates are relative to the source viewport.
pub fn matches(rank:usize,value:&str)->bool{rank==0||value.is_empty()||value==["All","LR","HR","GR"][rank.min(3)]}
pub struct Columns{y:[f32;2],paired:bool}
impl Columns{
 pub fn new(y:f32,paired:bool)->Self{Self{y:[y;2],paired}}
 pub fn add(&mut self,rows:usize)->[f32;4]{self.table(rows,48.0)}
 pub fn table(&mut self,rows:usize,header:f32)->[f32;4]{let col=usize::from(self.paired&&self.y[1]<self.y[0]);let h=header+rows as f32*24.0;let r=[if col==0{0.0}else{526.0},self.y[col],if self.paired{508.0}else{1034.0},h];self.y[col]+=h+16.0;if !self.paired{self.y[1]=self.y[0];}r}
 pub fn bottom(&self)->f32{self.y[0].max(self.y[1])}
}
pub fn offset(y:f32,height:f32,total:f32,viewport:f32)->f32{(y+height-viewport).max(0.0).min((total-viewport).max(0.0))}
