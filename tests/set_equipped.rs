#![allow(dead_code)]
#[path="../mod/src/set_equipped.rs"]mod set_equipped;
#[path="../mod/src/set_skills.rs"]mod set_skills;
#[path="../build/generated/armor_data.rs"]mod armor_data;
#[path="../build/generated/set_data.rs"]mod set_data;
#[test]fn equipped_points_include_chest_jewels_torso_copy_and_charm(){
 let mut r=[[0u8;44];7];r[0][4]=7;r[0][6]=1;
 for (slot,name)in [(1,"Hayabusa Feather"),(2,"Rathalos Mail S"),(3,"Ceanataur Braces S"),(4,"Vaik Faulds S"),(5,"Black Belt Greaves")]{let a=armor_data::ARMOR.iter().find(|a|a.name==name&&a.slot as usize==slot-1&&(a.hunter==0||a.hunter==2)).unwrap();r[slot][4]=slot as u8;r[slot][6..8].copy_from_slice(&a.native.to_le_bytes());}
 let d=set_data::DECO.iter().find(|d|{let p=&set_data::POINTS[d.skill as usize..d.skill as usize+d.skill_count as usize];d.slots==1&&p.contains(&(18,1))}).unwrap();r[2][10..12].copy_from_slice(&d.native.to_le_bytes());
 r[6][4]=6;r[6][6]=1;r[6][16]=18;r[6][18]=4;
 let totals=set_equipped::points(&r,0).unwrap();
 let mut without=r;without[2][10..12].fill(0);let plain=set_equipped::points(&without,0).unwrap();assert_eq!(totals[18]-plain[18],2,"chest jewel must be copied by Torso Up");
 without[6].fill(0);let no_charm=set_equipped::points(&without,0).unwrap();assert_eq!(plain[18]-no_charm[18],4);
 assert_eq!(totals[203],1);
}
#[test]fn empty_slots_are_valid_but_unknown_equipment_and_gems_are_not(){
 let mut r=[[0u8;44];7];r[0][4]=7;r[0][6]=1;assert_eq!(set_equipped::points(&r,0),Some([0;206]));
 r[1][4]=1;r[1][6..8].copy_from_slice(&65535u16.to_le_bytes());assert!(set_equipped::points(&r,0).is_none());r[1].fill(0);
 r[0][10..12].copy_from_slice(&65535u16.to_le_bytes());assert!(set_equipped::points(&r,0).is_none());
}
