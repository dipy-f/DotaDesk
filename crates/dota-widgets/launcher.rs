
use super::*;
use std::sync::atomic::{AtomicIsize,Ordering};
const W:i32=620;const HGT:i32=550;const ROWS:usize=7;
static WINDOW:AtomicIsize=AtomicIsize::new(0);
#[link(name="user32")]extern "system"{fn SetForegroundWindow(h:H)->i32;fn IsWindowVisible(h:H)->i32;}
#[derive(Clone,Debug)]struct App{label:String,target:String}
#[derive(Clone,Copy)]enum Choice{Apps,Customize,Features,TopTabs,TabSwitch(usize),Feature(usize),WindowsStart,QuickSettings,TaskView,Notifications,Open(usize),Pin(usize),Position(usize,u8),Toggle(usize),Theme(i32),AutoTheme,Clock12,DateStyle,ClockStyle,Search}
struct Panel{apps:Vec<App>,query:String,selected:usize,offset:usize,mode:bool,advanced:bool,tabs_mode:bool,hits:Vec<(Rect,Choice)>,hover:Option<usize>,status:String,last_scan:Option<std::time::Instant>}
thread_local!{static PANEL:RefCell<Panel>=RefCell::new(Panel{apps:Vec::new(),query:String::new(),selected:0,offset:0,mode:false,advanced:false,tabs_mode:false,hits:Vec::new(),hover:None,status:String::new(),last_scan:None});}
fn is_local_target(p:&str)->bool{let b=p.as_bytes();b.len()>3&&b[0].is_ascii_alphabetic()&&b[1]==b':'&&matches!(b[2],b'\\'|b'/')}
fn scan_dir(root:&std::path::Path,depth:u8,apps:&mut Vec<App>){
 if depth>6||apps.len()>=700{return}let Ok(list)=fs::read_dir(root)else{return};
 for e in list.flatten(){if apps.len()>=700{break}let p=e.path();let Ok(ty)=e.file_type()else{continue};if ty.is_symlink(){continue}
 if ty.is_dir(){scan_dir(&p,depth+1,apps);continue}if !ty.is_file(){continue}
 if !p.extension().and_then(|x|x.to_str()).map(|x|x.eq_ignore_ascii_case("lnk")).unwrap_or(false){continue}
 let Some(label)=p.file_stem().and_then(|x|x.to_str())else{continue};let target=p.to_string_lossy().into_owned();
 if label.is_empty()||!is_local_target(&target)||apps.iter().any(|a|a.label.eq_ignore_ascii_case(label)){continue}apps.push(App{label:label.into(),target});
 }
}
fn discover()->Vec<App>{
 let mut apps=dockapps::APPS.iter().enumerate().map(|(i,a)|App{label:a.label.into(),target:format!("#{}",i)}).collect::<Vec<_>>();
 for key in ["APPDATA","ProgramData"]{if let Some(base)=std::env::var_os(key){scan_dir(&PathBuf::from(base).join("Microsoft").join("Windows").join("Start Menu").join("Programs"),0,&mut apps)}}
 for pin in dockbar::pinned_items(){if apps.iter().any(|a|a.target.eq_ignore_ascii_case(&pin)){continue}if is_local_target(&pin){let label=std::path::Path::new(&pin).file_stem().and_then(|x|x.to_str()).unwrap_or("App").to_string();apps.push(App{label,target:pin});}}
 apps
}
fn score(label:&str,q:&str)->Option<i32>{let l=label.to_lowercase();let q=q.trim().to_lowercase();if q.is_empty(){return Some(50)}if l==q{return Some(0)}if l.starts_with(&q){return Some(5)}if l.contains(&q){return Some(12)}if q.split_whitespace().all(|t|l.contains(t)){return Some(18)}let mut chars=l.chars();if q.chars().all(|c|chars.any(|x|x==c)){return Some(30)}None}
fn results(p:&Panel)->Vec<usize>{let pins=dockbar::pinned_items();let mut out=p.apps.iter().enumerate().filter_map(|(i,a)|{let sc=score(&a.label,&p.query)?;let rank=pins.iter().position(|x|x.eq_ignore_ascii_case(&a.target));Some((i,sc,rank.unwrap_or(usize::MAX),a.label.to_lowercase()))}).collect::<Vec<_>>();out.sort_by(|a,b|a.1.cmp(&b.1).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)));out.into_iter().map(|x|x.0).collect()}
fn move_selection(p:&mut Panel,d:isize){let n=results(p).len();if n==0{p.selected=0;p.offset=0;return}p.selected=(p.selected as isize+d).clamp(0,n as isize-1)as usize;if p.selected<p.offset{p.offset=p.selected}if p.selected>=p.offset+ROWS{p.offset=p.selected+1-ROWS}}
fn hit(p:&mut Panel,r:Rect,c:Choice){p.hits.push((r,c))}
unsafe fn text(dc:H,s:i32,x:i32,y:i32,t:&str,size:i32,weight:i32,color:U,align:i32){txt(dc,x*s,y*s,t,size*s,weight,color,align)}
unsafe fn glyph(dc:H,s:i32,x:i32,y:i32,g:&str,size:i32,col:U){let _=vector_text::text(dc,x*s,y*s,g,size*s,400,col,1,"Segoe MDL2 Assets");}
unsafe fn button(dc:H,p:&mut Panel,s:i32,r:Rect,l:&str,c:Choice,selected:bool,base:U,white:U){fill(dc,rr(r.left*s,r.top*s,(r.right-r.left)*s,(r.bottom-r.top)*s),base,12*s);text(dc,s,(r.left+r.right)/2,r.top+8,l,13,if selected{700}else{500},white,1);hit(p,r,c)}
unsafe fn app_icon(dc:H,s:i32,app:&App,x:i32,y:i32){let r=rr(x*s,y*s,36*s,36*s);if let Some(i)=app.target.strip_prefix('#').and_then(|p|p.parse::<usize>().ok()).filter(|&i|i<dockapps::APPS.len()){dockapps::draw(dc,i,r,30*s);}else{dockapps::draw_path(dc,&app.target,&app.label,r,30*s);}}
unsafe fn render(dc:H,s:i32,p:&mut Panel){
 let theme=STATE.with(|c|c.borrow().theme);let t=THEMES[theme];let accent=from_hex(t.accent);let white=rgb(239,246,255);let mute=rgb(165,185,201);let base=mix(rgb(22,32,48),accent,0.18);let selected=mix(base,accent,0.32);
 p.hits.clear();
 text(dc,s,22,15,"DOTA DESK",24,700,white,0);text(dc,s,24,49,if p.advanced&&p.tabs_mode{"OPTIONAL DASHBOARD TABS"}else if p.advanced{"FEATURE VISIBILITY"}else if p.mode{"CUSTOMIZE YOUR DESKTOP"}else{"QUICK LAUNCHER"},10,600,mute,0);
 button(dc,p,s,rr(284,20,107,36),"Features",Choice::Features,p.advanced,if p.advanced{selected}else{base},white);
 button(dc,p,s,rr(398,20,95,36),"Apps",Choice::Apps,!p.mode,if p.mode{base}else{selected},white);
 button(dc,p,s,rr(500,20,100,36),"Customize",Choice::Customize,p.mode&&!p.advanced,if p.mode&&!p.advanced{selected}else{base},white);
 if !p.mode{
  fill(dc,rr(20*s,76*s,580*s,48*s),mix(base,white,0.11),18*s);glyph(dc,s,43,89,"\u{E721}",19,white);
  let prompt=if p.query.is_empty(){"Search installed apps...".to_owned()}else{format!("{}|",p.query)};
  text(dc,s,63,87,&trimfit(&prompt,48),19,500,if p.query.is_empty(){mute}else{white},0);hit(p,rr(20,76,580,48),Choice::Search);
  let list=results(p);if p.selected>=list.len(){p.selected=list.len().saturating_sub(1)}if p.offset>p.selected{p.offset=p.selected}
  text(dc,s,25,132,&format!("{} {}",list.len(),if p.query.is_empty(){"APPS"}else{"MATCHES"}),11,600,mute,0);text(dc,s,596,132,"CLICK + TO PIN",10,500,mute,2);
  for(row,&idx)in list.iter().skip(p.offset).take(ROWS).enumerate(){let y=151+row as i32*45;let a=p.apps[idx].clone();let chosen=p.selected==p.offset+row;let r=rr(20,y,580,42);if chosen||p.hover==Some(idx){fill(dc,rr(20*s,y*s,580*s,42*s),if chosen{selected}else{base},12*s);}app_icon(dc,s,&a,31,y+3);text(dc,s,78,y+11,&trimfit(&a.label,43),15,if chosen{700}else{500},white,0);hit(p,rr(20,y,526,42),Choice::Open(idx));
   let pinned=dockbar::is_pinned(&a.target);let pin=rr(553,y+3,42,36);fill(dc,rr(pin.left*s,pin.top*s,42*s,36*s),if pinned{mix(base,accent,0.22)}else{base},10*s);text(dc,s,574,y+8,if pinned{"✓"}else{"+"},18,600,if pinned{accent}else{white},1);hit(p,pin,Choice::Pin(idx));
  }
  if list.is_empty(){text(dc,s,310,219,"No matching apps",19,500,mute,1);}
  text(dc,s,22,473,if p.status.is_empty(){"Enter to launch • Esc to close • + to pin"}else{&p.status},11,500,mute,0);
  button(dc,p,s,rr(22,500,135,34),"Windows Start",Choice::WindowsStart,false,base,white);button(dc,p,s,rr(165,500,134,34),"Task view",Choice::TaskView,false,base,white);button(dc,p,s,rr(307,500,140,34),"Quick settings",Choice::QuickSettings,false,base,white);button(dc,p,s,rr(455,500,143,34),"Notifications",Choice::Notifications,false,base,white);
 }else if p.advanced&&p.tabs_mode{
 let tabs=STATE.with(|s|s.borrow().top_tabs);for(i,label)in ["Discord calls","Music","Sound controls","Focus timer","To-do","Clipboard shortcut","Files","Quick / notifications"].iter().enumerate(){let y=82+i as i32*49;let on=tabs[i];text(dc,s,26,y+11,label,15,600,white,0);button(dc,p,s,rr(492,y,100,37),if on{"ON"}else{"OFF"},Choice::TabSwitch(i),on,if on{selected}else{base},white);}text(dc,s,25,507,"Hidden icons no longer occupy space.",12,500,mute,0);button(dc,p,s,rr(480,499,112,37),"Back",Choice::Features,false,base,white);
 }else if p.advanced{
  let (dash,moon,focus,lyrics,auto,hover)=STATE.with(|c|{let s=c.borrow();(s.show_dash,s.show_moon,s.show_focus,s.show_lyrics,s.auto_immersive,s.hover_open)});
  let rows=[("Top dashboard",dash),("Moon widget",moon),("Focus widget",focus),("Live lyrics (local LRC)",lyrics),("Full screen: Hide / Overlay",auto),("Immersive mode now",smooth_mode::manual()),("Dota main dock",smooth_mode::dock()),("Windows notifications at top",smooth_mode::notices()),("Integrated screen / floating dock",smooth_mode::integrated()),("Hover to open dashboard",hover)];for(i,(label,on))in rows.into_iter().enumerate(){let y=82+i as i32*42;text(dc,s,26,y+11,label,15,600,white,0);button(dc,p,s,rr(492,y,100,37),if i==4{if on{"HIDE"}else{"OVERLAY"}}else if on{"ON"}else{"OFF"},Choice::Feature(i),on,if on{selected}else{base},white);}text(dc,s,25,505,"Ctrl + Alt + I: show / hide all together",12,600,mute,0);text(dc,s,25,524,"Notifications stay local.",10,500,mute,0);button(dc,p,s,rr(480,499,112,37),"Top tabs",Choice::TopTabs,false,base,white);
 }else{
  let (positions,theme,automatic,clock12,date_style,clock_style)=STATE.with(|c|{let s=c.borrow();([s.clock_position,s.music_position,if s.show_week{s.week_position}else{2},if s.show_right&&s.show_moon{s.moon_position}else{2},if s.show_right&&s.show_calendar{s.calendar_position}else{2},if s.show_right&&s.show_focus{s.focus_position}else{2}],s.theme,s.auto_theme,s.clock12,s.date_style,s.clock_style)});
  for(i,label)in ["Clock","Music player","This Week","Moon and date","Calendar","Focus timer"].iter().enumerate(){let y=80+i as i32*46;text(dc,s,25,y+10,label,15,600,white,0);for(j,(pos,l))in [(0u8,"Left"),(3,"Center"),(1,"Right"),(2,"Hide")].iter().enumerate(){let on=*pos==positions[i];button(dc,p,s,rr(223+j as i32*94,y,87,36),l,Choice::Position(i,*pos),on,if on{selected}else{base},white);}}
  button(dc,p,s,rr(25,358,195,37),&format!("Style: {}",desklook::CLOCK_STYLES[clock_style.min(5)as usize]),Choice::ClockStyle,false,base,white);button(dc,p,s,rr(230,358,135,37),if clock12{"12-hour"}else{"24-hour"},Choice::Clock12,false,base,white);button(dc,p,s,rr(375,358,223,37),["Full date","DD/MM/YYYY","YYYY-MM-DD"][date_style.min(2)as usize],Choice::DateStyle,false,base,white);
  text(dc,s,25,427,&format!("Theme: {}",THEMES[theme].name),14,600,white,0);button(dc,p,s,rr(283,415,121,37),if automatic{"Auto ON"}else{"Auto OFF"},Choice::AutoTheme,automatic,if automatic{selected}else{base},white);button(dc,p,s,rr(415,415,85,37),"<",Choice::Theme(-1),false,base,white);button(dc,p,s,rr(511,415,85,37),">",Choice::Theme(1),false,base,white);
  text(dc,s,25,477,"Show desktop icons",15,600,white,0);button(dc,p,s,rr(492,465,100,37),if desktop_icons::hidden(){"OFF"}else{"ON"},Choice::Toggle(3),!desktop_icons::hidden(),base,white);
  text(dc,s,25,511,"All settings saved locally",11,500,mute,0);
 }
}
unsafe fn hide(hwnd:H){ShowWindow(hwnd,0);}
unsafe fn chosen(hwnd:H,c:Choice){
 match c{
 Choice::Apps=>PANEL.with(|p|{let mut p=p.borrow_mut();p.mode=false;p.advanced=false;p.status.clear();}),
 Choice::Customize=>PANEL.with(|p|{let mut p=p.borrow_mut();p.mode=true;p.advanced=false;p.status.clear();}),
 Choice::Features=>PANEL.with(|p|{let mut p=p.borrow_mut();p.mode=true;p.advanced=true;p.tabs_mode=false;p.status.clear();}),
 Choice::TopTabs=>PANEL.with(|p|{let mut p=p.borrow_mut();p.mode=true;p.advanced=true;p.tabs_mode=true;}),
 Choice::TabSwitch(i)=>{STATE.with(|s|{let mut s=s.borrow_mut();if i<8{s.top_tabs[i]=!s.top_tabs[i];if !s.top_tabs[s.control_tab]{s.control_tab=s.top_tabs.iter().position(|b|*b).unwrap_or(0);s.control=false;s.control_anim=0.;s.control_start=None;}s.save();}});tray::redraw_root();},
 Choice::Feature(i)=>{match i{0|1|2|3|4=>STATE.with(|c|{let mut s=c.borrow_mut();match i{0=>s.show_dash=!s.show_dash,1=>{s.show_moon=!s.show_moon;if s.show_moon{s.show_right=true;if s.moon_position==2{s.moon_position=1;}}},2=>{s.show_focus=!s.show_focus;if s.show_focus{s.show_right=true;if s.focus_position==2{s.focus_position=1;}}},3=>s.show_lyrics=!s.show_lyrics,4=>{s.auto_immersive=!s.auto_immersive;smooth_mode::set_auto(s.auto_immersive);},_=>{}}s.save();}),5=>smooth_mode::toggle_manual(),6=>smooth_mode::toggle_dock(),7=>smooth_mode::toggle_notice(),8=>smooth_mode::toggle_integrated(),9=>STATE.with(|s|{let mut s=s.borrow_mut();s.hover_open=!s.hover_open;s.save();}),_=>{}}tray::redraw_root();},
 Choice::Search=>{SetFocus(hwnd);},
 Choice::Open(i)=>{let a=PANEL.with(|p|p.borrow().apps.get(i).cloned());if let Some(a)=a{hide(hwnd);if !dockbar::activate_pin(hwnd,&a.target){ShowWindow(hwnd,5);PANEL.with(|p|p.borrow_mut().status="Could not launch this app".into());}}}
 Choice::Pin(i)=>{let a=PANEL.with(|p|p.borrow().apps.get(i).cloned());if let Some(a)=a{let wanted=!dockbar::is_pinned(&a.target);let ok=dockbar::set_pin(&a.target,wanted);PANEL.with(|p|p.borrow_mut().status=if ok{if wanted{"Pinned to dock"}else{"Removed from dock"}}else{"Dock full or app unavailable"}.into());}}
 Choice::Position(i,pos)=>{STATE.with(|s|{let mut s=s.borrow_mut();match i{0=>s.clock_position=pos,1=>s.music_position=pos,2=>{s.show_week=pos!=2;s.week_position=pos;},3=>{s.show_moon=pos!=2;s.moon_position=pos;if pos!=2{s.show_right=true;}},4=>{s.show_calendar=pos!=2;s.calendar_position=pos;if pos!=2{s.show_right=true;}},5=>{s.show_focus=pos!=2;s.focus_position=pos;if pos!=2{s.show_right=true;}},_=>{}}s.save();});tray::redraw_root();}
 Choice::Toggle(i)=>{match i{0=>STATE.with(|s|{let mut s=s.borrow_mut();s.show_right=!s.show_right;s.save();}),1=>STATE.with(|s|{let mut s=s.borrow_mut();s.show_calendar=!s.show_calendar;s.save();}),2=>{if smooth_mode::enabled(){smooth_mode::toggle_dock();return;}let on=STATE.with(|s|{let mut s=s.borrow_mut();s.hide_native=!s.hide_native;s.save();s.hide_native});if on{tray::apply_requested()}else{tray::restore();}},3=>{desktop_icons::toggle();dockbar::redraw();},_=>{}}tray::redraw_root();}
 Choice::Theme(d)=>{STATE.with(|s|{let mut s=s.borrow_mut();s.auto_theme=false;s.theme=(s.theme as i32+d).rem_euclid(THEMES.len()as i32)as usize;s.save();});tray::redraw_root();dockbar::redraw();}
 Choice::AutoTheme=>{STATE.with(|s|{let mut s=s.borrow_mut();s.auto_theme=!s.auto_theme;if s.auto_theme{if let Some(i)=glass::recommended_theme(){s.theme=i;}}s.save();});tray::redraw_root();},Choice::Clock12=>{STATE.with(|s|{let mut s=s.borrow_mut();s.clock12=!s.clock12;s.save();});tray::redraw_root();},Choice::DateStyle=>{STATE.with(|s|{let mut s=s.borrow_mut();s.date_style=(s.date_style+1)%3;s.save();});tray::redraw_root();},Choice::ClockStyle=>{STATE.with(|s|{let mut s=s.borrow_mut();s.clock_style=(s.clock_style+1)%6;s.save();});tray::redraw_root();}, Choice::WindowsStart=>{hide(hwnd);media(0x5B);},
 Choice::TaskView=>{hide(hwnd);win_key(0x09);},Choice::QuickSettings=>{hide(hwnd);win_key(b'A');},Choice::Notifications=>{hide(hwnd);win_key(b'N');}
 }InvalidateRect(hwnd,null(),0);
}
pub(super) unsafe fn win_key(key:u8){keybd_event(0x5B,0,0,0);keybd_event(key,0,0,0);keybd_event(key,0,2,0);keybd_event(0x5B,0,2,0);}
unsafe extern "system" fn wnd(hwnd:H,msg:U,w:usize,l:L)->L{match msg{
 WM_PAINT=>{let mut paint:Paint=zeroed();BeginPaint(hwnd,&mut paint);let _=crystal::popup_render(hwnd,W,HGT,|dc,s|PANEL.with(|p|render(dc,s,&mut p.borrow_mut())));EndPaint(hwnd,&paint);0},
 WM_ERASEBKGND=>1,0x0006=>{if w&0xffff==0{hide(hwnd);}0},
 0x0010=>{hide(hwnd);0},WM_DESTROY=>{WINDOW.store(0,Ordering::Relaxed);0},
 WM_CHAR=>{let redraw=PANEL.with(|p|{let mut p=p.borrow_mut();if p.mode{return false}if w==8{p.query.pop();}else if let Some(c)=char::from_u32(w as u32){if c.is_control()||p.query.chars().count()>=80{return false}p.query.push(c);}else{return false}p.selected=0;p.offset=0;p.status.clear();true});if redraw{InvalidateRect(hwnd,null(),0);}0},
 WM_KEYDOWN=>{match w{0x1b=>hide(hwnd),0x0d=>{let selected=PANEL.with(|p|{let p=p.borrow();if p.mode{None}else{results(&p).get(p.selected).copied()}});if let Some(i)=selected{chosen(hwnd,Choice::Open(i));}},0x26|0x28|0x21|0x22=>{PANEL.with(|p|{let mut p=p.borrow_mut();if !p.mode{move_selection(&mut p,match w{0x26=>-1,0x28=>1,0x21=>-7,_=>7});}});InvalidateRect(hwnd,null(),0);},_=>{}}0},
 0x020A=>{let delta=(w>>16)as i16;PANEL.with(|p|{let mut p=p.borrow_mut();if !p.mode{move_selection(&mut p,if delta>0{-3}else{3});}});InvalidateRect(hwnd,null(),0);0},
 0x0200=>{let x=l as i16 as i32;let y=(l>>16)as i16 as i32;let changed=PANEL.with(|p|{let mut p=p.borrow_mut();let h=p.hits.iter().find(|(r,_)|x>=r.left&&x<r.right&&y>=r.top&&y<r.bottom).and_then(|(_,a)|match *a{Choice::Open(i)|Choice::Pin(i)=>Some(i),_=>None});if h!=p.hover{p.hover=h;true}else{false}});if changed{InvalidateRect(hwnd,null(),0);}0},
 WM_LBUTTONDOWN=>{let x=l as i16 as i32;let y=(l>>16)as i16 as i32;let c=PANEL.with(|p|p.borrow().hits.iter().rev().find(|(r,_)|x>=r.left&&x<r.right&&y>=r.top&&y<r.bottom).map(|(_,c)|*c));if let Some(c)=c{chosen(hwnd,c);}0},
 0x0205=>{let x=l as i16 as i32;let y=(l>>16)as i16 as i32;let c=PANEL.with(|p|p.borrow().hits.iter().find(|(r,_)|x>=r.left&&x<r.right&&y>=r.top&&y<r.bottom).and_then(|(_,c)|match *c{Choice::Open(i)|Choice::Pin(i)=>Some(i),_=>None}));if let Some(i)=c{chosen(hwnd,Choice::Pin(i));}0},_=>DefWindowProcW(hwnd,msg,w,l)
}}
pub(super) unsafe fn open(settings:bool){
 let mut hwnd=WINDOW.load(Ordering::Relaxed);if hwnd!=0&&IsWindowVisible(hwnd)!=0&&!settings{hide(hwnd);return}
 if hwnd==0{let instance=GetModuleHandleW(null());let class=wide("DotaDeskLauncher");let wc=WndClass{style:0,proc:Some(wnd),cls:0,wnd:0,instance,icon:0,cursor:LoadCursorW(0,32512usize as *const u16),background:0,menu:null(),name:class.as_ptr()};RegisterClassW(&wc);hwnd=CreateWindowExW(0x00080088,class.as_ptr(),wide("Dota Desk Launcher").as_ptr(),0x80000000,0,0,W,HGT,0,0,instance,null_mut());if hwnd==0{return}WINDOW.store(hwnd,Ordering::Relaxed);}
 PANEL.with(|p|{let mut p=p.borrow_mut();if p.last_scan.map(|t|t.elapsed().as_secs()>60).unwrap_or(true){p.apps=discover();p.last_scan=Some(std::time::Instant::now());}p.mode=settings;p.advanced=false;p.tabs_mode=false;p.query.clear();p.selected=0;p.offset=0;p.hover=None;p.status.clear();});
 let sw=GetSystemMetrics(0);let sh=GetSystemMetrics(1);SetWindowPos(hwnd,-1,(sw-W)/2,(sh-HGT-85).max(5),W,HGT,0x0010);ShowWindow(hwnd,5);SetForegroundWindow(hwnd);SetFocus(hwnd);InvalidateRect(hwnd,null(),0);UpdateWindow(hwnd);
}
pub(super) unsafe fn redraw(){let hwnd=WINDOW.load(Ordering::Relaxed);if hwnd!=0{InvalidateRect(hwnd,null(),0);}} pub(super) unsafe fn reflow(){let hwnd=WINDOW.load(Ordering::Relaxed);if hwnd!=0&&IsWindowVisible(hwnd)!=0{let sw=GetSystemMetrics(0);let sh=GetSystemMetrics(1);SetWindowPos(hwnd,-1,(sw-W)/2,(sh-HGT-85).max(5),W,HGT,0x0010);}} pub(super) unsafe fn close(){let hwnd=WINDOW.swap(0,Ordering::Relaxed);if hwnd!=0{DestroyWindow(hwnd);}}
pub(super) unsafe fn selftest()->bool{
 let sample=Panel{apps:vec![App{label:"Spotify".into(),target:"#3".into()},App{label:"Discord".into(),target:"#4".into()},App{label:"Windows Terminal".into(),target:"#0".into()}],query:"term".into(),selected:0,offset:0,mode:false,advanced:false,tabs_mode:false,hits:Vec::new(),hover:None,status:String::new(),last_scan:None};
 let handoff=settings_handoff_test();let ok=results(&sample)==vec![2]&&score("Visual Studio Code","vsc").is_some()&&score("Spotify","zz").is_none()&&handoff;
 let n=discover().len();let _=fs::write("launcher-test.txt",format!("{} search={} installed_apps_detected={n} settings_handoff={handoff}",if ok&&n>=9{"PASS"}else{"FAIL"},ok));ok&&n>=9
}
