use super::*;
pub fn open(d:&Display,f:&Fonts,p:&mut Value)->Res<bool>{
 let dark=p["invert"]==true;
 loop{
 let mut rows:Rows=vec![
 ("Reading options".into(),"Chapter initials, illustrations and bedtime".into()),
 ("Back up now".into(),"Progress, profiles, series, notes and highlights".into()),
 ("Restore backup".into(),"Recover from margin-backup.json".into()),
 ("Import from KOReader".into(),"Copy approximate positions and matching quotes".into()),
 ("Device check".into(),"Screen, touch, fonts and storage".into())];
 if !portable::enabled(){rows.push(("Phone transfer".into(),"Open a temporary page on trusted Wi-Fi".into()))}
 let n=choose(d,f,dark,"Tools & backup","Everything stays on this device unless you share it",&rows,"")?;
 match n{
 10=>loop{
 let rows=vec![("Chapter initials".into(),if p["caps"]==true{"Decorative"}else{"Normal"}.into()),
 ("Inline images".into(),if p["inline"]==false{"Gallery only"}else{"Show in the text"}.into()),
 ("Bedtime reminder".into(),format!("{} minutes   ·   0 disables",num(p,"bed_minutes"))),
 ("Bedtime warmth".into(),p["bed_warmth"].as_u64().map(|v|format!("{v} / 24")).unwrap_or("Leave unchanged".into()))];
 match choose(d,f,dark,"Reading options","Tap a row to change it",&rows,"")?{
 10=>p["caps"]=json!(p["caps"]!=true),11=>p["inline"]=json!(p["inline"]==false),
 12=>p["bed_minutes"]=json!(match num(p,"bed_minutes"){0=>15,15=>30,30=>45,45=>60,_=>0}),
 13 if !portable::enabled()=>p["bed_warmth"]=match p["bed_warmth"].as_u64(){None=>json!(12),Some(12)=>json!(18),Some(18)=>json!(24),_=>Value::Null},
 _=>break} save(p)?;
 },
 11=>{vault::backup(p)?;message(d,f,dark,"Backup saved","Copy extensions/margin/margin-backup.json to a private folder over USB. It contains reading data in plain text. Back up your books and artwork separately.","Done")?;},
 12=>if message(d,f,dark,"Restore backup","Replace current reading data? The current version will be saved as before-restore.json.","Restore")?{vault::restore(p)?;return Ok(true)},
 13=>if message(d,f,dark,"Import KOReader","Copy progress where Margin has no position and match highlighted text in local EPUBs? Positions are approximate. Existing data will be backed up first.","Import")?{
 vault::put("before-import.json",&json!({"version":1,"reader":p,"journal":read()?}))?;
 let mut paths=BTreeSet::new();for root in ["/mnt/us/Books","/mnt/us/documents"]{scan(Path::new(root),0,&mut paths)}
 let mut db=read()?;let(mut moved,mut added,mut failed)=(0,0,0);
 for path in paths{match vault::import_sidecar(&shelf::book(path),p,&mut db){Ok((m,a))=>{moved+=usize::from(m);added+=a},Err(_)=>failed+=1}}
 write(&db)?;save(p)?;
 message(d,f,dark,"Import complete",&format!("{moved} approximate positions and {added} matching highlights copied. {failed} unreadable files. Originals are unchanged."),"Done")?;return Ok(true)
 },
 14=>{
 let (w,h)=d.scale.size();
 let fonts=font_files();
 let text=format!("{} × {} · {} bpp · {}. {} local font files. {}. {}. No serial number is collected.",w,h,d.bytes*8,if portable::enabled(){"Offline test"}else{"PW5 mode"},fonts.len(),if read().is_ok(){"Journal available"}else{"Journal unreadable"},if Path::new("start-on-boot").exists(){"Startup configured"}else{"Startup off"});
 if message(d,f,dark,"Device check",&text,"Repeat touch test")?{
 let _=fs::remove_file("touch-ok");portable::check(d,f,&mut Canvas::new(1236,1648))?;
 }},
 15 if !portable::enabled()=>{crate::phone::run(d,f,p)?;refresh_covers();return Ok(true)},
 _=>return Ok(false)
 }
 }
}
