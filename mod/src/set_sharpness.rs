//! Display-only sharpness; does not participate in EFR or search ranking.
//! world::Node stores Kiranico pixels: 1 px = 5 sharpness units. Verified
//! against all 26,163 nonempty generated rows and the 164 cumulative threshold
//! rows in nativeNX/table/kireajiData.kad, capped to each gauge's length.
pub struct Gauge{pub units:[u16;7],pub top:usize}
pub fn gauge(kind:u8,rows:&[[u8;7];3],handicraft:i16)->Option<Gauge>{
 if kind>=11{return None;}
 let row=if handicraft>=15{2}else if handicraft>=10{1}else{0};
 let units=rows[row].map(|pixels|u16::from(pixels)*5);
 let top=units.iter().rposition(|&n|n>0)?;Some(Gauge{units,top})
}
/// Contacts costing exactly one unit before skills, starting at full sharpness.
/// Razor Sharp's 50% free consumption gives an expectation, never a guarantee.
/// Blunt Edge doubles cost, so the final contact can cross the color boundary.
pub fn ordinary_contacts(units:u16,sharpness:i16)->(u16,bool){
 if sharpness>=10{(units*2,true)}else if sharpness<=-10{(units.div_ceil(2),false)}else{(units,false)}
}
