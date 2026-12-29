//! Shared controller-token parsing for Utility legends; ordinary text stays literal.
#[derive(Debug,PartialEq,Eq)]pub enum Piece<'a>{Text(&'a str),Glyph(usize)}
pub fn visit<'a>(text:&'a str,mut emit:impl FnMut(Piece<'a>)){
 let tokens=[("Left / Right",12),("Up / Down",11),("Right stick",16),("right stick",16),("left stick",15),("D-pad",10),("Start",17),("Right",19),("Left",18),("Down",14),("Up",13),("LB",4),("RB",5),("LT",6),("RT",7),("L3",8),("R3",9),("Y",0),("X",1),("A",2),("B",3)];
 let(mut at,mut literal)=(0,0);
 while at<text.len(){let rest=&text[at..];let boundary=at==0||text.as_bytes()[at-1].is_ascii_whitespace();let found=if boundary{tokens.iter().find(|(token,_)|rest.starts_with(token)&&rest.as_bytes().get(token.len()).is_none_or(|b|b.is_ascii_whitespace()||*b==b':'))}else{None};
  if let Some((token,key))=found{if literal<at{emit(Piece::Text(&text[literal..at]));}emit(Piece::Glyph(*key));at+=token.len();literal=at;}else{at+=rest.chars().next().unwrap().len_utf8();}
 }
 if literal<text.len(){emit(Piece::Text(&text[literal..]));}
}
