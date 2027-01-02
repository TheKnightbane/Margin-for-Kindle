use super::*;
use std::collections::{BTreeMap,BTreeSet};
fn norm(t:&str)->String{t.to_lowercase().chars().filter(|x|x.is_alphanumeric()).collect()}
fn inspect(db:&Value,books:&[Book])->(Vec<(String,Vec<usize>)>,Rows){
 let mut titles=BTreeMap::<_,Vec<_>>::new();let mut groups=BTreeMap::<String,(String,BTreeSet<u32>)>::new();
 for(i,b)in books.iter().enumerate(){
 let k=key(b);let info=&db["series"][k];
 let title=norm(strv(info,"work"));let title=if title.is_empty(){norm(&b.title)}else{title};
 let author=norm(strv(info,"by"));let author=if author.is_empty(){norm(&b.author)}else{author};
 if !title.is_empty(){titles.entry((title,author)).or_default().push(i)}
 let name=strv(info,"name");
 if let Some(v)=series::order(db,k).filter(|v|v.fract()==0.&&*v>=1.&&*v<=10_000.){
 if !name.is_empty(){groups.entry(name.to_lowercase()).or_insert_with(||(name.into(),BTreeSet::new())).1.insert(v as u32);}
 }
 }
 let duplicates=titles.into_values().filter(|v|v.len()>1).map(|ids|(books[ids[0]].title.clone(),ids)).collect();
 let mut gaps=vec![];
 for(name,set)in groups.into_values(){
 let mut from=1;let mut skipped=vec![];
 for n in set{
 if n>from{skipped.push(if n==from+1{from.to_string()}else{format!("{from}–{}",n-1)})}
 from=n+1;
 }
 if !skipped.is_empty(){gaps.push((name,format!("Check volumes {}",skipped.join(", "))))}
 }
 (duplicates,gaps)
}
pub fn show(d:&Display,f:&Fonts,dark:bool,books:&[Book])->Res<Option<usize>>{
 let mut db=read()?;series::index(d,f,dark,&mut db,books)?;
 let (duplicates,gaps)=inspect(&db,books);
 let rows=vec![("Series".into(),"Open your grouped books in reading order".into()),
 ("Possible duplicates".into(),format!("{} groups with matching titles and authors",duplicates.len())),
 ("Missing volumes".into(),format!("{} series with possible gaps",gaps.len()))];
 loop{match choose(d,f,dark,"Library check","Suggestions only. Your books stay in place.",&rows,"")?{
 10=>return series::shelves(d,f,dark,books),
 11=>{
 let groups=duplicates.iter().map(|(title,ids)|(title.clone(),format!("{} copies   ·   {}",ids.len(),books[ids[0]].author))).collect();
 let n=choose(d,f,dark,"Similar books","Different editions may have the same title.",&groups,"")?;
 if n<10{continue}
 let ids=&duplicates[n-10].1;
 let editions=ids.iter().map(|&i|{let b=&books[i];let size=fs::metadata(&b.path).map_or(0,|m|m.len()/1024);
 (format!("{:.0}% read   ·   {size} KB",100.*b.progress.unwrap_or(0.)),key(b).into())}).collect();
 let n=choose(d,f,dark,"Compare","Choose a copy to see its book details",&editions,"")?;
 if n>=10{return Ok(Some(ids[n-10]))}
 },
 12=>{let n=choose(d,f,dark,"Series gaps","Whole volumes only, up to the highest number you have",&gaps,"")?;
 if n>=10{let (name,detail)=&gaps[n-10];message(d,f,dark,name,&format!("{detail}. Check the series numbers in Book tools. Optional novellas are never flagged."),"Done")?;}},
 _=>return Ok(None)
 }}
}
#[test]fn suggestions(){
 let mut b:Vec<_>=["A","B","C","D","E"].iter().map(|s|shelf::book(s.into())).collect();
 let mut db=json!({});
 for(i,n)in ["1","1.5","3","3","6"].iter().enumerate(){
 b[i].author="Amy".into();
 db["series"][key(&b[i])]=json!({"name":"North","number":n});
 }
 b[2].title="High Tide".into();b[3].title="High tide!".into();
 let (dups,gaps)=inspect(&db,&b);assert_eq!(dups[0].1,[2,3]);assert_eq!(gaps[0].1,"Check volumes 2, 4–5");
 b[3].author="Different".into();assert!(inspect(&db,&b).0.is_empty());
}
