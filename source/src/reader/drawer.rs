// Reading controls occupy the bottom of the current page. Navigation is
// provisional until the reader selects the destination explicitly.
use super::*;
use design::{icon,Icon};
const EDGE:i32=651;
const CLEAR_FROM:i32=EDGE-135;
const TRACK:Rect=Rect{x:162,y:988,w:912,h:126};

#[derive(Debug,Clone,Copy,PartialEq)]
pub(super) enum Action{
    Close,Open(usize),Go(usize),Select(usize),Track,Focus,Night
}
type Areas=Vec<(Rect,Action)>;

fn page_at(x:i32,pages:usize)->usize{
    let n=pages.saturating_sub(1);
    let dx=(x-TRACK.x).clamp(0,TRACK.w) as usize;
    (dx*n+TRACK.w as usize/2)/TRACK.w as usize
}

pub(super) fn draw(c:&mut Canvas,f:&Fonts,s:&Reader,selected:usize,quiet:bool,back:bool)->Areas{
    use Action::*;
    let mut areas=vec![(r(0,0,1236,EDGE),Close)];
    let changed=selected!=s.page;
    let face=serif().unwrap_or(&f.bold);
    // Leave the last complete line visible above the sheet, even at large sizes.
    let paper=if s.night{0}else{255};
    let cut=(CLEAR_FROM..=EDGE-17).rev().find(|&y|{
        let i=y as usize*1236;
        c.px[i..i+1236].iter().all(|&pixel|pixel==paper)
    }).unwrap_or(EDGE);
    c.fill(r(0,cut,1236,EDGE-cut),paper);
    c.fill(r(0,EDGE,1236,1648-EDGE),255);
    c.fill(r(0,EDGE,1236,5),10);
    round(c,r(546,EDGE+20,144,8),4,117);
    let a=r(53,687,976,122);
    let name=&s.book.names[s.sec];
    let meta=if changed{"PAGE PREVIEW".to_string()}else{format!("SECTION {} OF {}",s.sec+1,s.book.count())};
    c.text(&f.bold,27.,57,724,63,&meta);
    c.text(face,52.,55,791,0,&ui::fit(face,52.,name,952));
    areas.push((a,Open(66)));
    let close=r(1052,696,132,108);
    design::control(c,f,close,"×",57.,false);
    areas.push((close,Close));
    let range=s.starts[selected]..s.starts.get(selected+1).copied().unwrap_or(s.lines.len());
    let snippet=s.lines[range].iter().take(4).map(|l|l.text.as_str()).collect::<Vec<_>>().join(" ");
    for (i,line) in ui::wrap(face,37.,&snippet,1118,2).iter().enumerate(){
        c.text(face,37.,58,860+48*i as i32,38,line);
    }
    let page=format!("Page {} of {}",selected+1,s.pages());
    center(c,&f.bold,&page,31.,250,983,736,0);
    let x=TRACK.x+TRACK.w*selected as i32/s.pages().saturating_sub(1).max(1) as i32;
    let y=TRACK.y+TRACK.h/2;
    c.fill(r(TRACK.x,y-4,TRACK.w,8),188);
    c.fill(r(TRACK.x,y-4,x-TRACK.x,8),5);
    let current=TRACK.x+TRACK.w*s.page as i32/s.pages().saturating_sub(1).max(1) as i32;
    if changed{c.fill(r(current-3,y-15,6,30),10)}
    round(c,r(x-20,y-20,40,40),20,0);
    round(c,r(x-9,y-9,18,18),9,255);
    areas.push((TRACK,Track));
    for (a,t,dest) in [(r(34,994,110,114),"‹",selected.saturating_sub(1)),(r(1092,994,110,114),"›",(selected+1).min(s.pages()-1))]{
        center(c,&f.bold,t,68.,a.x,a.y+76,a.w,if dest==selected{175}else{0});
        areas.push((a,Select(dest)));
    }
    if changed {
        for (a,t,hit,active) in [
            (r(52,1172,449,129),"Cancel".into(),Select(s.page),false),
            (r(519,1172,665,129),format!("Go to page {}",selected+1),Go(selected),true)
        ]{
            design::control(c,f,a,&t,39.,active);
            areas.push((a,hit));
        }
        center(c,&f.regular,"Your reading position stays on the original page",34.,52,1435,1132,50);
        center(c,&f.regular,"until you confirm the jump.",34.,52,1484,1132,50);
    }else{
        let menu=[
            (Icon::Book,"Contents",Open(66)),(Icon::Queue,"Bookmarks",Open(63)),
            (Icon::Adjust,"Display",Open(82)),(Icon::Page,"Go to",Open(83))
        ];
        for (i,(glyph,title,hit)) in menu.into_iter().enumerate(){
            let a=r(52+i as i32*286,1124,274,151);
            round(c,a,20,235);
            icon(c,glyph,a.x+105,a.y+17,6);
            center(c,&f.bold,title,33.,a.x+4,a.y+128,a.w-8,0);
            areas.push((a,hit));
        }
        for (j,(t,action,on)) in [
            ("Aa   Type",Open(80),false),
            (if s.night{"Day mode"}else{"Night mode"},Night,s.night),
            (if quiet{"Show details"}else{"Focus mode"},Focus,quiet)
        ].into_iter().enumerate(){
            let a=r(52+j as i32*382,1303,368,110);
            design::control(c,f,a,t,35.,on);
            areas.push((a,action));
        }
        let tools=r(52,1443,371,135);
        design::control(c,f,tools,"Companion",35.,true);
        areas.push((tools,Open(84)));
        let a=r(436,1443,360,135);
        design::control(c,f,a,if back{"Previous place"}else{"Page settings"},33.,false);
        areas.push((a,if back{Open(67)}else{Open(81)}));
        let done=r(809,1443,375,135);
        design::control(c,f,done,"Keep reading",35.,false);
        areas.push((done,Close));
    }
    if s.night{for v in &mut c.px[EDGE as usize*1236..]{*v=255-*v}}
    areas
}

pub(super) fn show(d:&Display,f:&Fonts,s:&Reader,page:&Canvas,quiet:bool,back:bool)->Res<Action>{
    let mut selected=s.page;
    let mut c=Canvas::new(1236,1648);
    c.px.copy_from_slice(&page.px);
    loop{
        let areas=draw(&mut c,f,s,selected,quiet,back);
        d.show(&c,&[r(0,CLEAR_FROM,1236,1648-CLEAR_FROM)])?;
        let mut on_track=false;
        let hit=loop{
            match d.wait_for_event()?{
                Event::ButtonPress(e)=>on_track=TRACK.contains(e.event_x.into(),e.event_y.into()),
                Event::ButtonRelease(e)=>{
                    let (x,y)=(i32::from(e.event_x),i32::from(e.event_y));
                    if on_track {break Action::Select(page_at(x,s.pages()))}
                    if let Some((_,hit))=areas.iter().find(|(a,_)|a.contains(x,y)){
                        if *hit==Action::Track{break Action::Select(page_at(x,s.pages()))}
                        break *hit
                    }
                },
                Event::Expose(e) if e.count==0=>d.show_all(&c)?,
                Event::DestroyNotify(_)=>return Err("Closed".into()),
                _=>{}
            }
        };
        match hit{Action::Select(p)=>selected=p,other=>return Ok(other)}
    }
}

#[test]
fn page_selection(){
    for pages in [1,2,17,900,12000]{
        assert_eq!(page_at(-100,pages),0);
        assert_eq!(page_at(1236,pages),pages-1);
        for x in 1..1236 {
            assert!(page_at(x,pages)<pages);
            assert!(page_at(x-1,pages)<=page_at(x,pages));
        }
    }
}
