use super::*;
use std::time::SystemTime;
struct Cached{path:PathBuf,stamp:Option<SystemTime>,rows:Vec<(u64,String)>}
thread_local!{static DATA:RefCell<Option<Cached>>=const{RefCell::new(None)};}
fn filename(s:&str)->String{s.chars().take(100).map(|c|if c.is_alphanumeric()||c==' '||c=='-'||c=='_'{c}else{'_'}).collect::<String>().trim().to_string()}
fn lrc_time(tag:&str)->Option<u64>{let(min,sec)=tag.split_once(':')?;let min=min.parse::<u64>().ok()?;let sec=sec.parse::<f64>().ok()?;if min>600||!sec.is_finite()||!(0.0..60.0).contains(&sec){return None}Some(min*60_000+(sec*1000.)as u64)}
fn parse(text:&str)->Vec<(u64,String)>{
 let offset=text.lines().take(1024).find_map(|l|l.trim().strip_prefix("[offset:").and_then(|v|v.strip_suffix(']')).and_then(|v|v.trim().parse::<i64>().ok())).unwrap_or(0).clamp(-300_000,300_000);
 let mut rows=Vec::new();
 for line in text.lines().take(1024){let mut rest=line.trim_start();let mut times=Vec::new();for _ in 0..8{let Some((tag,after))=rest.strip_prefix('[').and_then(|s|s.split_once(']'))else{break};let Some(at)=lrc_time(tag)else{break};times.push(at);rest=after;}
 let words=rest.trim();if times.is_empty()||words.is_empty(){continue;}let words:String=words.chars().take(180).collect();
 for at in times{rows.push(((at as i64+offset).max(0)as u64,words.clone()));}}
 rows.sort_by_key(|p|p.0);rows.dedup();rows
}
pub(super) fn lines(info:&media::MediaInfo)->Option<(String,String)>{
 if !info.available||info.title.is_empty()||info.artist.is_empty(){return None}let dir=std::env::current_exe().ok()?.parent()?.to_path_buf();let name=format!("{} - {}.lrc",filename(&info.artist),filename(&info.title));let path=dir.join("lyrics").join(name);let meta=fs::metadata(&path).ok()?;if !meta.is_file()||meta.len()>131072{return None}let stamp=meta.modified().ok();
 DATA.with(|c|{let mut c=c.borrow_mut();if c.as_ref().map(|x|x.path!=path||x.stamp!=stamp).unwrap_or(true){let text=fs::read_to_string(&path).ok()?;*c=Some(Cached{path,stamp,rows:parse(&text)});}let rows=&c.as_ref()?.rows;let pos=info.position*1000;let i=rows.partition_point(|r|r.0<=pos);if i==0{return None}Some((rows[i-1].1.clone(),rows.get(i).map(|x|x.1.clone()).unwrap_or_default()))})
}
#[cfg(test)]mod tests{use super::*;#[test]fn valid_lrc(){let r=parse("[00:01.50]test line\n[00:05.00]second test");assert_eq!(r.len(),2);assert_eq!(r[0].0,1500);} #[test]fn multiple_tags_and_offset(){let r=parse("[offset:+250]\n[00:01.00][00:03.00]test\n[00:07.00]other");assert_eq!(r,vec![(1250,"test".into()),(3250,"test".into()),(7250,"other".into())]);} #[test]fn rejects_invalid_time(){assert!(parse("[99:90]invalid\n[ar:artist]").is_empty());}}
