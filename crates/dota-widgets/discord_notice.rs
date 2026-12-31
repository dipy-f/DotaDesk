
use super::*;
use std::sync::{Mutex,atomic::{AtomicBool,AtomicIsize,Ordering}};
static ROOT:AtomicIsize=AtomicIsize::new(0);
static COVERING:AtomicBool=AtomicBool::new(false);
struct Notice{at:std::time::Instant,app:String,discord:bool,title:String,body:String,face:Option<String>,seconds:u32,synthetic:bool}
unsafe fn smooth_oval(dc:H,r:Rect,c:U){if !vector_text::ellipses(dc,&[r],c){oval(dc,r,c);}}
static PENDING:Mutex<std::collections::VecDeque<Notice>>=Mutex::new(std::collections::VecDeque::new());
thread_local!{static POPUP:RefCell<Option<H>>=const{RefCell::new(None)};static ANIM:RefCell<Option<Slide>>=const{RefCell::new(None)};static HOVER:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};static IS_DISCORD:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};static DISPLAY_COUNT:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
#[link(name="user32")]extern "system"{fn PostMessageW(hwnd:H,msg:U,w:usize,l:L)->i32;fn FillRect(dc:H,rect:*const Rect,brush:H)->i32;}
pub(super) fn bind(hwnd:H){ROOT.store(hwnd,Ordering::Relaxed);}
pub(super) fn covering_island()->bool{COVERING.load(Ordering::Relaxed)}
pub(super) fn status(allowed:bool){smooth_mode::set_notice_permission(allowed);if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("discord-notices-status.txt",if allowed{"WINDOWS_NOTIFICATION_PERMISSION=ALLOWED; scope=recent Windows notifications"}else{"WINDOWS_NOTIFICATION_PERMISSION=DENIED; scope=recent Windows notifications"});}}
fn clean(s:&str,limit:usize)->String{s.chars().map(|c|if c=='\n'||c=='\r'||c=='\t'{' '}else{c}).filter(|c|!c.is_control()).take(limit).collect()}
unsafe fn wrap_notice(dc:H,text:&str,size:i32,width:i32)->Vec<String>{
 let font=CreateFontW(-size.max(9),0,0,0,400,0,0,0,1,0,0,4,0,wide("Segoe UI").as_ptr());if font==0{return vec![trimfit(text,52)]}
 let old=SelectObject(dc,font);let measure=|part:&str|{let x:Vec<u16>=part.encode_utf16().collect();let mut z=Size{cx:0,cy:0};GetTextExtentPoint32W(dc,x.as_ptr(),x.len()as i32,&mut z);z.cx};
 let mut rest=text.trim().to_owned();let mut lines=Vec::new();
 for row in 0..3 {if rest.is_empty(){break}if measure(&rest)<=width{lines.push(rest);break}if row==2{lines.push(fit_text_width(dc,&rest,size,400,width));break}
 let chars:Vec<char>=rest.chars().collect();let(mut lo,mut hi)=(1,chars.len());while lo<hi{let mid=(lo+hi+1)/2;let part: String=chars[..mid].iter().collect();if measure(&part)<=width{lo=mid}else{hi=mid-1}}
 let split=(1..lo).rev().find(|i|chars[*i].is_whitespace()&&*i>lo/2).unwrap_or(lo);lines.push(chars[..split].iter().collect::<String>().trim().to_owned());rest=chars[split..].iter().collect::<String>().trim_start().to_owned();
 }
 SelectObject(dc,old);DeleteObject(font);lines
}
unsafe fn reveal_region(hwnd:H,w:i32,h:i32,f:f32){if f>=0.995{SetWindowRgn(hwnd,0,1);return}let shown=((w as f32)*(0.42+0.58*f.clamp(0.,1.))).round().max(1.)as i32;let left=(w-shown)/2;let radius=(h/3).clamp(18,46);let region=CreateRoundRectRgn(left,0,left+shown+1,h+1,radius,radius);if region!=0&&SetWindowRgn(hwnd,region,1)==0{DeleteObject(region);}}
fn avatar_bytes(face:Option<&str>)->Option<Vec<u8>>{
 let p=std::fs::canonicalize(face?).ok()?;let temp=std::fs::canonicalize(std::env::temp_dir()).ok()?;
 if p.parent()?!=temp || p.extension()?.to_string_lossy().to_ascii_lowercase()!="png"{return None;}
 let name=p.file_stem()?.to_str()?.as_bytes();if name.len()!=36||!name.iter().enumerate().all(|(i,b)|if [8,13,18,23].contains(&i){*b==b'-'}else{b.is_ascii_hexdigit()}){return None;}
 let meta=std::fs::metadata(&p).ok()?;if !meta.is_file()||meta.len()>512*1024||meta.len()<8{return None;}
 let data=std::fs::read(p).ok()?;if data.len()>512*1024||!data.starts_with(b"\x89PNG\r\n\x1a\n"){return None;}Some(data)
}
pub(super) fn enqueue(app:String,title:String,body:String,face:Option<String>,discord:bool,seconds:u32){enqueue_kind(app,title,body,face,discord,seconds,false)}
fn enqueue_kind(app:String,title:String,body:String,face:Option<String>,discord:bool,seconds:u32,synthetic:bool){let h=ROOT.load(Ordering::Relaxed);if h==0||smooth_mode::immersed()||!synthetic&&(!smooth_mode::notices()||!smooth_mode::notifications_ready()){return;}let item=Notice{at:std::time::Instant::now(),app:clean(&app,55),discord,title:clean(&title,90),body:clean(&body,220),face,seconds:seconds.clamp(3,12),synthetic};if let Ok(mut p)=PENDING.lock(){p.retain(|n|n.at.elapsed().as_secs()<35);if p.back().is_some_and(|n|n.app==item.app&&n.title==item.title&&n.body==item.body&&n.at.elapsed().as_secs()<3){return;}if p.len()>=16{p.pop_front();}p.push_back(item);}unsafe{PostMessageW(h,0x800A,0,0);}}
pub(super) unsafe fn close(){if let Ok(mut p)=PENDING.lock(){p.clear();}finish();} unsafe fn finish(){HOVER.with(|c|c.set(false));ANIM.with(|a|{a.borrow_mut().take();});let h=POPUP.with(|c|c.borrow_mut().take());if let Some(h)=h{DestroyWindow(h);}if COVERING.swap(false,Ordering::Relaxed){let root=ROOT.load(Ordering::Relaxed);if root!=0{InvalidateRect(root,null(),0);UpdateWindow(root);}}}
struct Slide{x:i32,y:i32,w:i32,h:i32,from:i32,to:i32,started:std::time::Instant,exit:bool,seconds:u32}
unsafe fn begin_exit(hwnd:H){KillTimer(hwnd,1);ANIM.with(|a|{if let Some(s)=a.borrow_mut().as_mut(){if !s.exit{let mut r=Rect::default();GetWindowRect(hwnd,&mut r);s.from=r.top;s.to=s.y-s.h-3;s.started=std::time::Instant::now();s.exit=true;SetTimer(hwnd,2,16,0);}}});}
unsafe fn slide_tick(hwnd:H){let done=ANIM.with(|a|{let mut a=a.borrow_mut();let Some(s)=a.as_mut() else{return None};let t=(s.started.elapsed().as_secs_f32()/0.32).min(1.0);let ease=if s.exit{t*t*t}else{1.0-(1.0-t).powi(3)};let y=s.from+((s.to-s.from)as f32*ease).round()as i32;SetWindowPos(hwnd,-1,s.x,y,s.w,s.h,0x0010|0x0040);reveal_region(hwnd,s.w,s.h,if s.exit{1.0-ease}else{ease});if t>=1.0{Some((s.exit,s.seconds))}else{None}});if let Some((exit,seconds))=done{KillTimer(hwnd,2);if exit{finish();let root=ROOT.load(Ordering::Relaxed);if root!=0{PostMessageW(root,0x800A,0,0);}}else{if !HOVER.with(|c|c.get()){SetTimer(hwnd,1,seconds*1000,0);}}}}
unsafe extern "system" fn wnd(hwnd:H,msg:U,w:usize,l:L)->L{match msg{
 0x21=>3,
 WM_LBUTTONDOWN=>{let x=(l as i16)as i32;let mut r=Rect::default();GetClientRect(hwnd,&mut r);if x<r.right-36{if IS_DISCORD.with(|c|c.get()){let root=ROOT.load(Ordering::Relaxed);if root!=0{open_fixed(root,"discord://");}}else{launcher::win_key(b'N');}}begin_exit(hwnd);0},
 0x200=>{if !HOVER.with(|c|c.replace(true)){KillTimer(hwnd,1);let mut tm=MouseTrack{size:std::mem::size_of::<MouseTrack>()as U,flags:2,hwnd,hover:0};TrackMouseEvent(&mut tm);}0},0x2A3=>{HOVER.with(|c|c.set(false));if ANIM.with(|a|a.borrow().as_ref().is_some_and(|s|!s.exit)){SetTimer(hwnd,1,1800,0);}0},WM_TIMER=>{if w==1{begin_exit(hwnd);}else if w==2{slide_tick(hwnd);}0},WM_DESTROY=>{KillTimer(hwnd,1);KillTimer(hwnd,2);0},_=>DefWindowProcW(hwnd,msg,w,l)
}}
pub(super) unsafe fn preview(){enqueue_kind("Windows".into(),"Dota Desk".into(),"Emoji test: \u{1f602} \u{2764}\u{fe0f} \u{1f44d} \u{1f389} - مرحبا! A live notification with color emoji.".into(),None,false,5,true);}
pub(super) unsafe fn show_pending(root:H){
 if POPUP.with(|p|p.borrow().is_some()){return;}let item=PENDING.lock().ok().and_then(|mut p|{p.retain(|n|n.at.elapsed().as_secs()<35);p.pop_front()});let Some(n)=item else{return};if smooth_mode::immersed()||!n.synthetic&&(!smooth_mode::notices()||!smooth_mode::notifications_ready()){return;}
 let instance=GetModuleHandleW(null());let class=wide("DotaDeskDiscordNotice");let caption=wide("Dota Desk Discord notification");let wc=WndClass{style:0,proc:Some(wnd),cls:0,wnd:0,instance,icon:0,cursor:LoadCursorW(0,32512usize as *const u16),background:0,menu:null(),name:class.as_ptr()};RegisterClassW(&wc);
 let mut root_rect=Rect::default();let mut client=Rect::default();if GetWindowRect(root,&mut root_rect)==0||GetClientRect(root,&mut client)==0{return;}
 let progress=STATE.with(|s|s.borrow().control_anim);let island=desklook::rects(client.right,client.bottom,progress)[9];
 let scale=(client.bottom as f32/1032.).min(client.right as f32/1660.).clamp(0.75,2.0);let w=(475.*scale).round() as i32;let measure=CreateCompatibleDC(0);let lines=if measure!=0{let out=wrap_notice(measure,&n.body,(15.*scale).round()as i32,(364.*scale).round()as i32);DeleteDC(measure);out}else{vec![trimfit(&n.body,52)]};let h=((94+20*lines.len().saturating_sub(1)as i32)as f32*scale).round()as i32;
 let x=root_rect.left+(client.right-w)/2;let y=root_rect.top+if progress>0.15{island.bottom+8}else{-((10.*scale).round() as i32)};
 let hwnd=CreateWindowExW(0x08080088,class.as_ptr(),caption.as_ptr(),0x80000000,x,y,w,h,root,0,instance,null_mut());if hwnd==0{return;}
 let synthetic=n.synthetic;let discord=n.discord;let app=if n.app.is_empty(){if discord{"Discord".to_owned()}else{"Windows".to_owned()}}else{n.app};let title=if n.title.is_empty(){app.clone()}else{n.title};IS_DISCORD.with(|c|c.set(discord));let initial=title.chars().next().unwrap_or('D').to_string().to_uppercase();let image=avatar_bytes(n.face.as_deref());
 let ok=crystal::popup_render_scaled(hwnd,w,h,4,|dc,ss|{let p=|v:i32|((v as f32*scale).round() as i32)*ss;let ww=w*ss;let hh=h*ss;let left=rgb(119,60,21);let right=rgb(12,10,10);let text=rgb(254,248,240);let dim=rgb(190,173,159);
 for band in 0..256{let l=ww*band/256;let edge=ww*(band+1)/256;let f=(band as f32/255.).powf(0.85);let brush=CreateSolidBrush(mix(left,right,f));let rect=rr(l,0,(edge-l).max(1),hh);FillRect(dc,&rect,brush);DeleteObject(brush);}
 let avatar=rr(p(20),p(26),p(54),p(54));smooth_oval(dc,rr(avatar.left-p(2),avatar.top-p(2),p(58),p(58)),rgb(240,159,72));
 if !image.as_ref().is_some_and(|bytes|glass::avatar_transient(dc,avatar,bytes)){smooth_oval(dc,avatar,mix(left,right,0.42));txt(dc,p(47),p(34),&initial,p(22),600,text,1);}
 let badge=rr(p(58),p(60),p(24),p(24));smooth_oval(dc,rr(badge.left-p(2),badge.top-p(2),p(28),p(28)),rgb(15,18,25));smooth_oval(dc,badge,if discord{rgb(88,101,242)}else{rgb(41,116,177)});if discord{dockapps::draw(dc,4,badge,p(22));}else{txt(dc,badge.left+p(12),badge.top+p(3),&app.chars().next().unwrap_or('W').to_string().to_uppercase(),p(13),700,text,1);}
 let tx=p(89);let room=(ww-p(100)-tx).max(p(70));let ttl=fit_text_width(dc,&title,p(18),600,room);if !emoji_text::draw(dc,tx,p(30),room,&ttl,p(18),600,text){txt(dc,tx,p(30),&ttl,p(18),600,text,0);}for(i,line)in lines.iter().enumerate(){let y=p(57+20*i as i32);if !emoji_text::draw(dc,tx,y,(ww-p(22)-tx).max(p(70)),line,p(15),400,text){txt(dc,tx,y,line,p(15),400,text,0);}}let source=fit_text_width(dc,&app,p(12),500,p(95));txt(dc,ww-p(39),p(28),&source,p(12),500,dim,2);let _=vector_text::island_icon(dc,ww-p(19),p(34),p(13),8,dim);});
 if !ok{DestroyWindow(hwnd);return;}
 if progress<=0.15{COVERING.store(true,Ordering::Relaxed);let _=crystal::erase_island(root);InvalidateRect(root,null(),0);UpdateWindow(root);}
 POPUP.with(|c|*c.borrow_mut()=Some(hwnd));let off=y-h-3;ANIM.with(|a|*a.borrow_mut()=Some(Slide{x,y,w,h,from:off,to:y,started:std::time::Instant::now(),exit:false,seconds:n.seconds}));HOVER.with(|c|c.set(false));reveal_region(hwnd,w,h,0.0);SetWindowPos(hwnd,-1,x,off,w,h,0x0010|0x0040);ShowWindow(hwnd,4);SetTimer(hwnd,2,16,0);if !synthetic{smooth_mode::notice_displayed();}
 DISPLAY_COUNT.with(|c|{c.set(c.get().saturating_add(1));if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("discord-notices-display.txt",format!("DISPLAY_COUNT={}; avatar_loaded={}; synthetic={}; no message text logged",c.get(),image.is_some(),synthetic));}});
}
