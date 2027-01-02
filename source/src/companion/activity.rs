use super::*;
use std::time::{SystemTime,UNIX_EPOCH};
pub fn now()->u64{SystemTime::now().duration_since(UNIX_EPOCH).map_or(0,|v|v.as_secs())}
pub fn day()->i64{
 static OFFSET:std::sync::OnceLock<i64>=std::sync::OnceLock::new();
 let offset=OFFSET.get_or_init(||{
 let z=Command::new("date").arg("+%z").output().ok().and_then(|o|String::from_utf8(o.stdout).ok()).and_then(|s|s.trim().parse::<i64>().ok()).unwrap_or(0).clamp(-1400,1400);
 (z/100*60+z%100)*60
 });
 (now()as i64+offset).div_euclid(86400)
}
fn leap(y:i64)->bool{y%4==0&&(y%100!=0||y%400==0)}
fn months(y:i64)->[i64;12]{[31,28+i64::from(leap(y)),31,30,31,30,31,31,30,31,30,31]}
pub(super) fn ymd(mut day:i64)->(i64,usize,i64){
 let mut y=1970;day=day.clamp(0,365241);
 while day>=365+i64::from(leap(y)){day-=365+i64::from(leap(y));y+=1}
 for (i,n)in months(y).iter().enumerate(){if day<*n{return(y,i,day+1)}day-=n}
 (y,0,1)
}
fn entry(p:&Value,day:i64)->&Value{&p["activity"][day.to_string()]}
fn seconds(p:&Value,day:i64)->usize{num(entry(p,day),"seconds")}
pub fn rate(p:&Value)->usize{p["pace"].as_u64().unwrap_or(210).clamp(60,750)as usize}
pub fn log(p:&mut Value,today:i64,elapsed:u64,words:usize,forward:bool){
 if !(3..=180).contains(&elapsed){return}
 let v=&mut p["activity"][today.to_string()];
 v["seconds"]=json!(num(v,"seconds").saturating_add(elapsed as usize));
 if !forward{return}
 v["pages"]=json!(num(v,"pages").saturating_add(1));
 let wpm=words*60/elapsed as usize;
 if words>=20&&(60..=750).contains(&wpm){
 let weight=num(p,"samples").min(12);
 p["pace"]=json!((rate(p)*weight+wpm)/(weight+1));
 p["samples"]=json!(weight+1);
 }
}
fn streak(p:&Value,today:i64)->usize{
 let end=today-i64::from(seconds(p,today)==0);
 (0..=36524).take_while(|n|seconds(p,end-n)>0).count()
}
pub fn eta(words:usize,pace:usize)->String{
 let mins=words.div_ceil(pace.max(1));
 if mins<60{format!("{} min",mins.max(1))}else{format!("{}h {:02}m",mins/60,mins%60)}
}
fn render<'a>(f:&'a Fonts,p:&Value,today:i64,month:i64)->Sheet<'a>{
 let mut s=Sheet::new(f,"Activity");
 let goal=val_goal(p);let sec=seconds(p,today);
 let face=reader::serif().unwrap_or(&f.regular);
 let (y,m,_)=ymd(month);
 let first=month-ymd(month).2+1;
 let span=months(y);
 let jan=first-span[..m].iter().sum::<i64>();
 let total=(jan..jan+span.iter().sum::<i64>()).map(|x|seconds(p,x)).sum::<usize>();
 let pages=(jan..jan+span.iter().sum::<i64>()).map(|x|num(entry(p,x),"pages")).sum::<usize>();
 round(&mut s.c,r(52,224,1132,252),28,14);
 s.c.text(&f.bold,29.,100,294,230,"TODAY");
 s.c.text(face,68.,95,384,255,&format!("{} / {goal} min",sec/60));
 center(&mut s.c,&f.bold,&format!("{} day streak",streak(p,today)),37.,740,365,397,251);
 s.c.fill(r(100,423,1034,10),100);s.c.fill(r(100,423,(1034*sec.min(goal*60)/(goal*60))as i32,10),255);
 let names=["January","February","March","April","May","June","July","August","September","October","November","December"];
 center(&mut s.c,face,&format!("{} {y}",names[m]),50.,240,590,756,0);
 if first>0{s.btn(r(55,508,162,110),"‹",1,false)}
 if first+span[m]<=today{s.btn(r(1019,508,162,110),"›",2,false)}
 for(i,t)in ["Mon","Tue","Wed","Thu","Fri","Sat","Sun"].iter().enumerate(){center(&mut s.c,&f.bold,t,30.,59+i as i32*160,682,150,55)}
 for j in 0..span[m]{
 let d=first+j;let i=((first+3).rem_euclid(7)+j)as i32;
 let x=61+i%7*160;let y=709+i/7*87;
 let sec=seconds(p,d);let shade=if sec>=goal*60{10}else if sec>0{164}else{243};
 round(&mut s.c,r(x,y,144,77),12,shade);
 center(&mut s.c,&f.bold,&(j+1).to_string(),33.,x,y+50,144,if shade==10{255}else{18});
 if d==today{s.c.fill(r(x+32,y+65,80,5),if shade==10{255}else{0})}
 s.h.push((r(x,y,144,77),Hit::Row(20+j as usize)));
 }
 design::divider(&mut s.c,1260);
 s.label(&format!("{y}   ·   {}h {}m   ·   {pages} forward page turns",total/3600,total/60%60),1333);
 s.label(if num(p,"samples")==0{"Pace estimate starts at 210 words per minute"}else{"Pace adapts as you turn pages"},1398);
 s.btn(r(52,1451,545,120),&format!("Daily goal   ·   {goal} min"),3,true);
 s.btn(r(623,1451,561,120),&format!("Pace   ·   {} wpm",rate(p)),4,false);
 s
}
fn val_goal(p:&Value)->usize{p["daily_goal"].as_u64().unwrap_or(20).clamp(1,600)as usize}
pub fn show(d:&Display,f:&Fonts,p:&mut Value)->Res<()>{
 let today=day();let mut anchor=today;
 let dark=p["invert"]==true;
 loop{
 let(y,m,n)=ymd(anchor);let first=anchor-n+1;
 match render(f,p,today,anchor).pick(d,dark)?{
 0=>return Ok(()),1=>anchor=first-1,2=>anchor=first+months(y)[m],
 3=>{let goals=[5,10,15,20,30,45,60];let rows=goals.iter().map(|v|(format!("{v} minutes"),if *v==val_goal(p){"Current goal".into()}else{"Daily reading time".into()})).collect();
 let i=choose(d,f,dark,"Daily goal","Dark days on your calendar met the current goal.",&rows,"")?;
 if i>=10{p["daily_goal"]=json!(goals[i-10]);save(p)?}},
 4=>{if message(d,f,dark,"Reading pace","Estimates use the words on pages you turn forward. Very short or idle intervals are ignored. Reset pace to 210 words per minute and start learning again?","Reset pace")?{p["samples"]=json!(0);p["pace"]=json!(210);save(p)?}},
 i if i>=20=>{let date=first+i as i64-20;let sec=seconds(p,date);message(d,f,dark,&format!("{y}-{:02}-{:02}",m+1,i-19),&format!("{} min {} sec of activity. {} forward page turns.",sec/60,sec%60,num(entry(p,date),"pages")),"Done")?;},_=>{}
 }
 }
}
#[test]fn tracking(){
 assert_eq!(ymd(0),(1970,0,1));assert_eq!(ymd(19782),(2024,1,29));assert_eq!(ymd(20819),(2027,0,1));
 let mut p=json!({});log(&mut p,20819,301,200,true);assert_eq!(seconds(&p,20819),0);
 log(&mut p,20819,30,130,true);assert_eq!(rate(&p),260);assert_eq!(eta(520,260),"2 min");
 log(&mut p,20818,16,90,false);assert_eq!(streak(&p,20819),2);assert_eq!(streak(&p,20820),2);assert_eq!(streak(&p,20821),0);
 let f=load_fonts().unwrap();for j in [1,2,4,6,7,9,10,11,12,15,16,17,19,21]{for _ in 0..12{log(&mut p,20819+j,if j%3==0{45}else{106},240,true)}}
 let s=render(&f,&p,20840,20840);super::tests::snapshot("Activity",&s.c.px);
}
