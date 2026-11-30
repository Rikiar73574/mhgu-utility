#[path="../mod/src/charm_rng.rs"]mod charm_rng;
#[path="../mod/src/charm_targets.rs"]mod charm_targets;
use charm_rng::Charm;use charm_targets::*;
fn charm()->Charm{Charm{item:354,trees:[85,18],points:[4,7],slots:2,kind:4}}
#[test]fn all_defaults_are_jointly_attainable(){let p=Preferences::defaults();assert!(p.len>=20);for r in &p.rules[..p.len]{assert!(r.valid()&&r.attainable(),"{r:?}");}}
#[test]fn matching_uses_minimums_and_both_skills_on_same_charm(){let r=Rule{item:354,trees:[18,85],points:[7,4],slots:2,enabled:true};assert!(r.matches(charm()));let mut c=charm();c.points[0]=3;assert!(!r.matches(c));c=charm();c.item=355;assert!(!r.matches(c));let mut r=r;r.enabled=false;assert!(!r.matches(charm()));}
#[test]fn better_charms_match_and_absent_second_skill_is_allowed(){let r=Rule{item:355,trees:[18,0],points:[7,0],slots:2,enabled:true};let c=Charm{item:355,trees:[71,18],points:[5,10],slots:3,kind:7};assert!(r.matches(c));}
#[test]fn serialization_and_edits_roundtrip(){let mut p=Preferences::defaults();p.rules[3].enabled=false;p.rules[4].points[0]=5;let mut text=String::new();p.write(&mut text).unwrap();assert_eq!(Preferences::parse(&text).unwrap(),p);assert!(Preferences::parse("utility-charm-targets=1\ndefaults\nend\n").is_ok());}
#[test]fn corrupt_and_impossible_rules_are_rejected(){let invalid=Rule{item:354,trees:[18,0],points:[9,0],slots:3,enabled:true};assert!(!invalid.attainable());for text in ["", "utility-charm-targets=2\nend\n","utility-charm-targets=1\n354,18,7,0,0,4,1\nend\n","utility-charm-targets=1\n354,18,7,0,0,2,1\n"]{assert!(Preferences::parse(text).is_err(),"{text}");}}
#[test]fn capacity_and_tier_reset_preserve_other_tiers(){let mut p=Preferences::defaults();let keep=p.rules[0];p.rules[3].points[0]=1;p.reset_tier(354);assert_eq!(p.rules[0],keep);assert!(p.rules[..p.len].iter().any(|r|r.item==354&&r.trees[0]==18&&r.points[0]==7));}

#[test]fn lead_defaults_and_legacy_files_start_at_zero(){assert_eq!(Preferences::defaults().input_lead_ms,0);assert_eq!(Preferences::parse("utility-charm-targets=1\ndefaults\nend\n").unwrap().input_lead_ms,0);let mut p=Preferences::defaults();p.input_lead_ms=175;let mut text=String::new();p.write(&mut text).unwrap();assert_eq!(Preferences::parse(&text).unwrap(),p);assert!(Preferences::parse("utility-charm-targets=1\ninput-lead-ms=501\nend\n").is_err());}
