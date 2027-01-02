use super::*;
pub fn center_width(p:&Value)->i32{[254,412,570][p["tap_width"].as_u64().unwrap_or(1).min(2) as usize]}
pub fn zone(p:&Value,x:i32)->i32{
 let dx=x-618;let n=center_width(p)/2;
 if dx< -n{-1}else if dx>=n{1}else{0}
}
pub fn forward(p:&Value,dx:i32)->Option<bool>{
 match num(p,"swipe_mode"){1=>Some(dx<0),2=>Some(dx>0),3=>None,_=>Some((dx<0)!=(p["left"]==true))}
}
pub fn vertical(p:&Value,x:i32,dy:i32)->Option<(usize,i32)>{
 let side=if x<152{"glide_left"}else if x>=1084{"glide_right"}else{return None};
 if dy.abs()<115{return None}
 let k=num(p,side);if !(1..=2).contains(&k){return None}
 Some((k-1,(-dy/110).clamp(-12,12)))
}
fn rows(p:&Value)->Rows{
 let choice=|k:&str,options:&[&str]|options[p[k].as_u64().unwrap_or(u64::from(k=="tap_width")).min(options.len()as u64-1)as usize].to_string();
 let light=["Off","Brightness","Warmth"];
 vec![
 ("Advance by tapping".into(),if p["left"]==true{"Left side"}else{"Right side"}.into()),
 ("Center tap area".into(),choice("tap_width",&["Narrow","Balanced","Wide"])),
 ("Swipe to advance".into(),choice("swipe_mode",&["Follow tap direction","Swipe left","Swipe right","Disable horizontal swipes"])),
 ("Slide along left edge".into(),choice("glide_left",&light)),
 ("Slide along right edge".into(),choice("glide_right",&light)),
 ("Top-center shortcut".into(),choice("shortcut",&["Contents","Bookmarks","Companion","Night mode","Focus mode","Catch me up"])),
 ("Restore touch defaults".into(),"Keep type, display settings and saved places".into())]
}
pub fn show(d:&Display,f:&Fonts,p:&mut Value)->Res<()>{
 loop{
 let id=choose(d,f,p["invert"]==true,"Touch controls","Tap to change. Slide up to increase light, down to dim.",&rows(p),"")?;
 match id{
 10=>p["left"]=json!(p["left"]!=true),
 11..=15=>{let (k,n)=[("tap_width",3),("swipe_mode",4),("glide_left",3),("glide_right",3),("shortcut",6)][id-11];p[k]=json!((p[k].as_u64().unwrap_or(u64::from(k=="tap_width"))%n+1)%n);},
 16=>{for k in ["left","tap_width","swipe_mode","glide_left","glide_right","shortcut"]{p.as_object_mut().unwrap().remove(k);}},
 _=>return Ok(())
 }save(p)?;
 }
}
#[test]fn touch(){
 let mut p=json!({});assert_eq!(zone(&p,618),0);assert_eq!(zone(&p,400),-1);
 assert_eq!(vertical(&p,21,180),None);p["glide_left"]=json!(1);assert_eq!(vertical(&p,21,-244),Some((0,2)));
 assert_eq!(vertical(&p,660,-244),None);p["swipe_mode"]=json!(3);assert!(forward(&p,210).is_none());
 p["tap_width"]=json!(2);assert_eq!(zone(&p,400),0);
 let f=load_fonts().unwrap();let s=menu(&f,"Touch controls","Tap to change. Slide up to increase light, down to dim.",&rows(&p),0,"");super::tests::snapshot("Touch",&s.c.px);
}
