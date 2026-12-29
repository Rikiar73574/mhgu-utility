#[path="../mod/src/set_sharpness.rs"]mod set_sharpness;
use set_sharpness::*;

#[test]fn converts_kiranico_pixels_to_units_and_selects_effective_handicraft(){
 let rows=[[18,8,4,0,0,0,0],[18,8,9,0,0,0,0],[18,8,14,0,0,0,0]];
 for (points,want) in [(0,20),(9,20),(10,45),(14,45),(15,70)]{
  let g=gauge(0,&rows,points).unwrap();assert_eq!(g.units,[90,40,want,0,0,0,0]);assert_eq!(g.top,2);
 }
}
#[test]fn skips_empty_colors_and_does_not_invent_melee_gauges_for_gunners(){
 let rows=[[1,0,0,0,0,2,0];3];let g=gauge(10,&rows,0).unwrap();assert_eq!(g.top,5);assert_eq!(g.units,[5,0,0,0,0,10,0]);
 for kind in [11,12,13,14]{assert!(gauge(kind,&rows,0).is_none());}assert!(gauge(0,&[[0;7];3],0).is_none());
}
#[test]fn ordinary_contacts_preserve_units_and_distinguish_razor_expectation(){
 assert_eq!(ordinary_contacts(25,0),(25,false));
 assert_eq!(ordinary_contacts(25,10),(50,true));
 assert_eq!(ordinary_contacts(25,-10),(13,false));
 assert_eq!(ordinary_contacts(0,10),(0,true));
}
