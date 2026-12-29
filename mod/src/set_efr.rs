//! Expected raw index, not damage per hit or DPS. No food, items, arts, or
//! conditional skills except the separately labelled Weakness Exploit case.
//! Native raw sharpness table at main+0x1624b4c: .5,.75,1,1.05,1.2,1.32,1.39.
pub struct Estimate{pub raw:f32,pub affinity:i16,pub weak_affinity:i16,pub efr:f32,pub weak_efr:f32}
pub fn best_sharpness(gauges:&[[u8;7];3],handicraft:i16)->Option<u8>{
 let row=if handicraft>=15{2}else if handicraft>=10{1}else{0};gauges[row].iter().rposition(|&n|n>0).map(|i|i as u8)
}
/// Compound/deviant effects need their own expansion; never display a partial
/// raw estimate as though their additional passive bonuses were accounted for.
pub fn supported(p:&[i16;206])->bool{!p[144..203].iter().any(|&v|v>=10)}
pub fn estimate(base:u16,affinity:i16,color:Option<u8>,p:&[i16;206])->Estimate{
 let attack=match p[18]{20.. =>20,15.. =>15,10.. =>10,..=-20=>-15,..=-15=>-10,..=-10=>-5,_=>0};
 let expert=match p[70]{20.. =>30,15.. =>20,10.. =>10,..=-20=>-15,..=-15=>-10,..=-10=>-5,_=>0};
 let blunt=if p[39]>=10{match color{Some(3)=>1.10,Some(2)=>1.15,Some(0|1)=>1.20,_=>1.0}}else{1.0};
 let raw=(((i32::from(base)+attack).max(0)as f32)*blunt)as u32 as f32;
 let uncapped=affinity+expert;let affinity=uncapped.clamp(-100,100);let weak_affinity=(uncapped+if p[71]>=10{50}else{0}).clamp(-100,100);
 let sharp=color.map_or(1.0,|c|[0.5,0.75,1.0,1.05,1.2,1.32,1.39][usize::from(c)]);
 let crit=|a:i16|if a>=0{1.0+a as f32/100.0*if p[75]>=10{0.4}else{0.25}}else if p[76]>=10{1.0-a as f32/100.0*0.0625}else{1.0+a as f32/100.0*0.25};
 Estimate{raw,affinity,weak_affinity,efr:raw*sharp*crit(affinity),weak_efr:raw*sharp*crit(weak_affinity)}
}

/// Separate elemental index before attack/charge/phial and monster hitzone
/// modifiers. Negative affinity never penalizes element. Critical Boost is raw.
pub struct ElementEstimate{pub value:f32,pub effective:f32,pub weak_effective:f32}
pub fn element(base:u16,tree:u8,weapon:u8,color:Option<u8>,affinity:i16,weak_affinity:i16,p:&[i16;206])->ElementEstimate{
 let specific=p[usize::from(tree)];
 let (percent,flat)=if specific>=15{(110,6)}else if specific>=10{(105,4)}else if specific<=-10{(75,0)}else{(100,0)};
 let general=if p[32]>=10{110}else if p[32]<=-10{90}else{100};
 let value=(u32::from(base)*(percent*general).min(12000)/10000+flat)as f32;
 let sharp=color.map_or(1.0,|c|[0.25,0.5,0.75,1.0,1.0625,1.125,1.2][usize::from(c)]);
 let bonus=if p[74]<10{0.0}else{match weapon{0=>0.20,2|3|13=>0.35,11|12=>0.30,_=>0.25}};
 let expected=|a:i16|value*sharp*(1.0+f32::from(a.clamp(0,100))/100.0*bonus);
 ElementEstimate{value,effective:expected(affinity),weak_effective:expected(weak_affinity)}
}
