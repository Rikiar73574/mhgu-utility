#[path="../mod/src/hint_tokens.rs"]mod hint_tokens;
use hint_tokens::{visit,Piece::*};
#[test]fn all_controls_share_glyphs(){let mut p=Vec::new();visit("Up / Down: select   B: edit   LT / RT: tier   A: back",|v|p.push(v));assert_eq!(p,vec![Glyph(11),Text(": select   "),Glyph(3),Text(": edit   "),Glyph(6),Text(" / "),Glyph(7),Text(": tier   "),Glyph(2),Text(": back")]);}
#[test]fn names_keyboard_chords_and_unicode_remain_literal(){let mut p=Vec::new();visit("Attack +4  Ctrl+A: all  日本語",|v|p.push(v));assert_eq!(p,vec![Text("Attack +4  Ctrl+A: all  日本語")]);}
