// Shared ink controls for the 1236 x 1648 Paperwhite display.
use super::*;

pub fn control(c:&mut Canvas, f:&Fonts, a:Rect, t:&str, size:f32, active:bool) {
    let radius = if a.w<=160 { 17 } else { 23 };
    round(c,a,radius,if active {12} else {152});
    if !active {
        round(c,r(a.x+3,a.y+3,a.w-6,a.h-6),radius-3,249);
    }
    center(c,&f.bold,t,size,a.x+8,a.y+a.h/2+(size*0.35) as i32,a.w-16,if active {255} else {12});
}

pub fn tab(c:&mut Canvas,f:&Fonts,a:Rect,t:&str,active:bool) {
    center(c,&f.bold,t,35.,a.x+4,a.y+a.h/2+10,a.w-8,if active {0} else {64});
    c.fill(r(a.x,a.y+a.h-3,a.w,3),180);
    if active { round(c,r(a.x+4,a.y+a.h-11,a.w-8,11),5,0); }
}

pub fn meter(c:&mut Canvas,a:Rect,p:f32) {
    let w=(a.w as f32*p.clamp(0.,1.)).round() as i32;
    round(c,a,a.h/2,205);
    if w>0 {round(c,r(a.x,a.y,w,a.h),(a.h/2).min(w/2),6)}
}

pub fn divider(c:&mut Canvas,y:i32){
    c.fill(r(52,y,1132,2),130);
    c.fill(r(52,y-2,76,6),10);
}

// Icon coordinates use a 64px square. No glyph or font dependency.
#[derive(Clone,Copy)]
pub enum Icon { Book, Shelf, Cloud, Search, Adjust, Queue, Heart, Page, Stats, Refresh, Power, Exit }
pub fn icon(c:&mut Canvas,i:Icon,x:i32,y:i32,v:u8){
    let path=|c:&mut Canvas,pts:&[(i32,i32)]|{
        for p in pts.windows(2){
            let (a,b)=p[0];
            let (dx,dy)=(p[1].0-a,p[1].1-b);
            let n=dx.abs().max(dy.abs()).max(1);
            for j in 0..=n {
                c.fill(r(x+a+dx*j/n-2,y+b+dy*j/n-2,5,5),v);
            }
        }
    };
    let ring=|c:&mut Canvas,u:i32,w:i32,rad:i32|{
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                if ((rad-5).pow(2)..=rad.pow(2)).contains(&(dx*dx+dy*dy)){
                    c.fill(r(x+u+dx,y+w+dy,1,1),v)
                }
            }
        }
    };
    use Icon::*;
    match i {
        Book=>{
            path(c,&[(3,11),(16,11),(25,14),(32,19),(39,14),(48,11),(61,11),(61,50),(47,50),(39,52),(32,57),(25,52),(17,50),(3,50),(3,11)]);
            path(c,&[(32,19),(32,56)]);
        },
        Shelf=>{
            for u in [4,23]{c.frame(r(x+u,y+7,15,51),4,v);c.fill(r(x+u,y+40,15,4),v)}
            path(c,&[(43,12),(52,9),(62,54),(52,56),(43,12)]);
        },
        Cloud=>{
            path(c,&[(18,48),(11,47),(5,41),(3,34),(5,27),(10,22),(16,21),(20,12),(28,7),(38,7),(46,13),(50,22),(56,24),(61,31),(61,39),(55,46),(47,48)]);
            path(c,&[(32,27),(32,58)]);path(c,&[(21,47),(32,58),(43,47)]);
        },
        Search=>{ring(c,26,26,23);path(c,&[(41,41),(60,60)])},
        Adjust=>for (u,w) in [(21,12),(45,32),(25,52)]{
            c.fill(r(x+3,y+w-2,u-11,5),v);c.fill(r(x+u+8,y+w-2,53-u,5),v);
            ring(c,u,w,10);
        },
        Queue=>path(c,&[(13,59),(13,6),(51,6),(51,59),(32,45),(13,59)]),
        Heart=>path(c,&[(32,57),(7,32),(4,24),(6,16),(12,10),(21,9),(27,12),(32,18),(37,12),(43,9),(52,10),(58,16),(60,24),(57,32),(32,57)]),
        Page=>{c.frame(r(x+8,y+5,45,54),5,v);path(c,&[(29,32),(60,32)]);path(c,&[(42,20),(55,32),(42,44)])},
        Stats=>for (u,h) in [(6,23),(26,50),(46,36)] {c.fill(r(x+u,y+57-h,12,h),v)},
        Refresh=>{ring(c,32,32,24);path(c,&[(18,3),(29,8),(23,19)]);path(c,&[(48,61),(36,56),(43,45)])},
        Power=>{ring(c,32,35,25);c.fill(r(x+22,y+6,20,15),249);c.fill(r(x+29,y+2,6,31),v)},
        Exit=>{path(c,&[(32,7),(8,7),(8,57),(32,57)]);path(c,&[(22,32),(60,32)]);path(c,&[(47,19),(60,32),(47,45)])}
    }
}

pub fn detail(app:&App,c:&mut Canvas,f:&Fonts,h:&mut Vec<(Rect,Hit)>){
    let b=&app.books[app.selected];
    let face=reader::serif().unwrap_or(&f.bold);
    let tools=r(918,40,266,100);
    control(c,f,tools,"Book tools",34.,true);h.push((tools,Hit::Row(71)));
    let progress=b.progress.unwrap_or(0.);
    c.fill(r(0,182,1236,517),237);
    c.fill(r(407,236,438,602),155);
    shelf::jacket(c,r(399,225,438,602),b,face,app.prefs["invert"]==true);
    c.frame(r(399,225,438,602),2,30);
    let title=ui::wrap(face,57.,&b.title,1100,2);
    for (j,line) in title.iter().enumerate(){
        center(c,face,line,57.,60,if title.len()==1{951}else{913+67*j as i32},1116,0);
    }
    center(c,&f.regular,&b.author,39.,52,1049,1132,55);
    let status=if progress>=0.99{"Finished".into()}else if progress>0.{format!("{:.0}% read",progress*100.)}else{"Unread".into()};
    c.text(&f.bold,30.,57,1150,40,"EPUB");
    meter(c,r(190,1130,770,14),progress);
    center(c,&f.bold,&status,31.,976,1150,208,0);
    let action=r(52,1210,1132,133);
    control(c,f,action,if progress>0.{"Resume reading   ›"}else{"Start reading   ›"},43.,true);
    h.push((action,Hit::Row(7)));
    for (j,(k,g,label,enabled)) in [("fav",Icon::Heart,"Favorite","Favorited"),("queue",Icon::Queue,"Up next","In Up next")].into_iter().enumerate(){
        let on=app.marked(app.selected,k);
        let a=r(52+j as i32*580,1386,552,151);
        control(c,f,a,"",34.,on);
        let ink=if on{255}else{0};
        icon(c,g,a.x+51,a.y+44,ink);
        center(c,&f.bold,if on{enabled}else{label},39.,a.x+122,a.y+89,379,ink);
        h.push((a,Hit::Row(8+j)));
    }
}

pub fn insights(app:&App,c:&mut Canvas,f:&Fonts,h:&mut Vec<(Rect,Hit)>){
    let n=app.books.len();
    let done=app.books.iter().filter(|b|b.progress.unwrap_or(0.)>=0.99).count();
    let current=app.books.iter().filter(|b|b.progress.is_some_and(|p|p>0.&&p<0.99)).count();
    let face=reader::serif().unwrap_or(&f.bold);
    round(c,r(52,242,1132,330),28,18);
    c.text(&f.bold,31.,109,328,230,"YOUR LIBRARY");
    c.text(face,112.,102,477,255,&format!("{} {}",n,if n==1{"book"}else{"books"}));
    icon(c,Icon::Shelf,1030,301,255);
    for (j,(name,value)) in [("Reading",current),("Finished",done),("Unread",n-current-done)].into_iter().enumerate(){
        let y=683+j as i32*146;
        c.text(&f.bold,40.,58,y,0,name);
        center(c,&f.bold,&value.to_string(),39.,986,y,190,0);
        meter(c,r(58,y+36,1118,13),value as f32/n.max(1) as f32);
    }
    for (j,(k,t,g)) in [("fav","Favorites",Icon::Heart),("queue","Up next",Icon::Queue)].into_iter().enumerate(){
        let x=56+575*j as i32;
        icon(c,g,x+7,1139,0);
        c.text(&f.bold,38.,x+103,1184,0,t);
        center(c,face,&(0..n).filter(|&i|app.marked(i,k)).count().to_string(),56.,x+346,1190,180,0);
    }
    center(c,&f.regular,"Books count as finished at 99% read.",33.,50,1330,1136,55);
    let stats=r(52,1400,552,124);
    control(c,f,stats,"Activity & goals",38.,true);
    h.push((stats,Hit::Row(77)));
    let a=r(630,1400,554,124);
    control(c,f,a,"Browse library   ›",38.,false);
    h.push((a,Hit::Row(1)));
}
