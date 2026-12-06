#[path="../mod/src/set_workbench.rs"]mod set_workbench;
use set_workbench::*;
#[test]fn back_unwinds_subviews_then_returns_to_original_utility_section(){
 let mut n=Navigation::new();n.return_tab=4;n.screen=Screen::Settings;n.group=Some(2);n.renaming=true;
 assert_eq!(n.back(),Back::Stay);assert!(!n.renaming);assert_eq!(n.group,Some(2));
 assert_eq!(n.back(),Back::Stay);assert_eq!(n.group,None);
 assert_eq!(n.back(),Back::Stay);assert_eq!(n.screen,Screen::Search);
 assert_eq!(n.back(),Back::General(4));
 n.screen=Screen::SavedDetail;assert_eq!(n.back(),Back::Stay);assert_eq!(n.screen,Screen::Saved);
 assert_eq!(n.back(),Back::Stay);assert_eq!(n.screen,Screen::Search);
}
#[test]fn back_closes_dropdown_then_skill_list_then_priorities_then_settings(){
 let mut n=Navigation::new();n.screen=Screen::Settings;n.priorities=true;n.group=Some(0);n.dropdown=Some(4);
 assert_eq!(n.back(),Back::Stay);assert_eq!(n.dropdown,None);assert_eq!(n.group,Some(0));
 assert_eq!(n.back(),Back::Stay);assert!(n.priorities);assert_eq!(n.group,None);
 assert_eq!(n.back(),Back::Stay);assert!(!n.priorities);assert_eq!(n.screen,Screen::Settings);
 assert_eq!(n.back(),Back::Stay);assert_eq!(n.screen,Screen::Search);
}

#[test]fn picker_categories_describe_purpose_without_changing_recommendations(){
 assert_eq!(skill_category(18),SkillCategory::Offense);
 assert_eq!(skill_category(71),SkillCategory::Offense);
 assert_eq!(skill_category(2),SkillCategory::Survival);
 assert_eq!(skill_category(102),SkillCategory::Survival);
 assert_eq!(skill_category(119),SkillCategory::Utility);
 assert!(SkillCategory::Recommended.matches(2,true,false));
 assert!(!SkillCategory::Recommended.matches(71,false,false));
 assert!(SkillCategory::Offense.matches(144,false,true));
 assert!(!SkillCategory::Utility.matches(144,false,true));
 assert!(SkillCategory::All.matches(144,false,false));
}

#[test]fn weapon_target_options_keep_native_ids_and_distinguish_auto_from_raw(){
 assert_eq!(WEAPON_TARGETS.len(),11);assert_eq!(WEAPON_TARGETS[0],(0,"Auto"));assert_eq!(WEAPON_TARGETS[1],(255,"Raw"));assert_eq!(weapon_target_name(27),"Fire");assert_eq!(weapon_target_name(2),"Paralysis");assert_eq!(weapon_target_name(92),"Blast");
 for (i,&(target,_)) in WEAPON_TARGETS.iter().enumerate(){assert!(!WEAPON_TARGETS[..i].iter().any(|&(other,_)|other==target));}
}
