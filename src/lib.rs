
//! Detect meaningful page changes.
pub fn normalize(s:&str)->String{s.split_whitespace().collect::<Vec<_>>().join(" ")}
pub fn changed(old:&str,new:&str)->bool{normalize(old)!=normalize(new)}
pub fn similarity(old:&str,new:&str)->f64{let a:Vec<&str>=old.split_whitespace().collect();let b:Vec<&str>=new.split_whitespace().collect();
 if a.is_empty()&&b.is_empty(){return 1.0} let common=a.iter().filter(|w|b.contains(w)).count();
 common as f64 / a.len().max(b.len()) as f64}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ws(){assert!(!changed("a  b","a b"))}
 #[test] fn diff(){assert!(changed("price 10","price 12"))}
 #[test] fn sim(){assert!(similarity("a b","a b")>0.99)}}
