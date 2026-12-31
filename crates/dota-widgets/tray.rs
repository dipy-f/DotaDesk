use super::*;
use std::sync::atomic::{AtomicIsize,AtomicU32,Ordering};
static TASKBAR_CREATED:AtomicU32=AtomicU32::new(0);
static ROOT:AtomicIsize=AtomicIsize::new(0);static ICON:AtomicIsize=AtomicIsize::new(0);
pub(super) const MESSAGE:U=0x8007;
#[repr(C)]struct Nid{size:U,hwnd:H,id:U,flags:U,callback:U,icon:H,tip:[u16;128],state:U,state_mask:U,info:[u16;256],version:U,title:[u16;64],info_flags:U,guid:[u8;16],balloon_icon:H}
#[repr(C)]struct AppBarData{size:U,hwnd:H,callback:U,edge:U,rect:Rect,param:L}
#[link(name="shell32")]extern "system"{fn Shell_NotifyIconW(msg:U,n:*mut Nid)->i32;fn SHAppBarMessage(msg:U,d:*mut AppBarData)->usize;}
#[link(name="user32")]extern "system"{fn CreatePopupMenu()->H;fn AppendMenuW(m:H,flags:U,id:usize,s:*const u16)->i32;fn TrackPopupMenu(m:H,flags:U,x:i32,y:i32,res:i32,h:H,r:*const Rect)->i32;fn DestroyMenu(m:H)->i32;fn GetCursorPos(p:*mut Point)->i32;fn SetForegroundWindow(h:H)->i32;fn FindWindowW(c:*const u16,t:*const u16)->H;fn LoadIconW(h:H,name:*const u16)->H;fn CreateIcon(h:H,w:i32,hgt:i32,p:u8,b:u8,and:*const u8,xor:*const u8)->H;fn DestroyIcon(h:H)->i32;fn PostMessageW(hwnd:H,msg:U,w:usize,l:L)->i32;fn RegisterWindowMessageW(name:*const u16)->U;fn RegisterHotKey(h:H,id:i32,mods:U,key:U)->i32;fn UnregisterHotKey(h:H,id:i32)->i32;}
thread_local!{static ORIGINAL:RefCell<Option<usize>>=const{RefCell::new(None)};}
fn appdata()->AppBarData{AppBarData{size:std::mem::size_of::<AppBarData>()as U,hwnd:0,callback:0,edge:0,rect:Rect::default(),param:0}}
unsafe fn make_icon()->H{
 let mut and=[255u8;128];let mut xor=[0u8;4096];for y in 0..32i32{for x in 0..32i32{let dx=(x-15).abs();let dy=(y-15).abs();let inset=(dx-10).max(0);let iny=(dy-10).max(0);if inset*inset+iny*iny>25{continue}let row=(31-y)as usize;let col=x as usize;and[row*4+col/8]&=!(1u8<<(7-col%8));let i=(row*32+col)*4;let dot=[(10,10),(21,10),(10,21),(21,21)].iter().any(|&(a,b)|(x-a)*(x-a)+(y-b)*(y-b)<10);xor[i]=if dot{255}else{(120+y*3).min(255)as u8};xor[i+1]=if dot{250}else{(53+y*2)as u8};xor[i+2]=if dot{239}else{32};xor[i+3]=255;}}CreateIcon(GetModuleHandleW(null()),32,32,1,32,and.as_ptr(),xor.as_ptr())
}
unsafe fn nid(hwnd:H)->Nid{let mut n:Nid=zeroed();n.size=std::mem::size_of::<Nid>()as U;n.hwnd=hwnd;n.id=1;n.flags=1|2|4;n.callback=MESSAGE;let h=ICON.load(Ordering::Relaxed);n.icon=if h!=0{h}else{LoadIconW(0,32512usize as *const u16)};let label=wide(if smooth_mode::enabled(){"Dota Desk: click to show/hide desktop icons; right-click for settings"}else{"Dota Desk - desktop theme"});n.tip[..label.len()].copy_from_slice(&label);n}
pub(super) unsafe fn start(hwnd:H)->bool{TASKBAR_CREATED.store(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),Ordering::Relaxed);ROOT.store(hwnd,Ordering::Relaxed);let ok=if smooth_mode::enabled(){true}else{ICON.store(make_icon(),Ordering::Relaxed);let mut n=nid(hwnd);Shell_NotifyIconW(0,&mut n)!=0};let hot=RegisterHotKey(hwnd,1,0x4003,0x44)!=0;let _=RegisterHotKey(hwnd,2,0x4003,0x49);if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("tray-status.txt",format!("TRAY_ICON={} RECOVERY_HOTKEY={}",ok,hot));}ok}
pub(super) fn request_settings(){let hwnd=ROOT.load(Ordering::Relaxed);if hwnd!=0{unsafe{PostMessageW(hwnd,0x8009,0,0);}}}
pub(super) fn is_created_message(msg:U)->bool{msg!=0&&msg==TASKBAR_CREATED.load(Ordering::Relaxed)}
pub(super) unsafe fn refresh_icon(){if smooth_mode::enabled(){return;}let hwnd=ROOT.load(Ordering::Relaxed);if hwnd==0{return;}let mut n=nid(hwnd);if Shell_NotifyIconW(0,&mut n)==0{Shell_NotifyIconW(1,&mut n);}if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("tray-refresh.txt","Tray registration retried after shell creation");}}
pub(super) unsafe fn is_auto()->bool{let mut d=appdata();SHAppBarMessage(4,&mut d)&1!=0}
unsafe fn set_auto(enabled:bool)->bool{let mut d=appdata();d.hwnd=FindWindowW(wide("Shell_TrayWnd").as_ptr(),null());if d.hwnd==0{return false}let previous=SHAppBarMessage(4,&mut d);d.param=if enabled{(previous|1)as L}else{(previous&!1)as L};SHAppBarMessage(10,&mut d);is_auto()==enabled}

#[link(name="user32")]extern "system"{fn IsWindowVisible(h:H)->i32;}
thread_local!{static TEMPORARY:RefCell<Option<std::time::Instant>>=const{RefCell::new(None)};}
fn native_window()->H{unsafe{FindWindowW(wide("Shell_TrayWnd").as_ptr(),null())}}
pub(super) fn native_visible()->bool{let h=native_window();h!=0&&unsafe{IsWindowVisible(h)!=0}}
unsafe fn native_show(show:bool)->bool{let h=native_window();if h==0{return false}ShowWindow(h,if show{4}else{0});(IsWindowVisible(h)!=0)==show}
pub(super) unsafe fn restore_saved(dir:&std::path::Path)->bool{
 let file=dir.join("taskbar-original.txt");let Some(old)=fs::read_to_string(&file).ok().and_then(|s|s.trim().parse::<usize>().ok()).filter(|i|*i<4)else{return false};
 let visible=native_show(true);let state=set_auto(old&1!=0);if visible&&state{let _=fs::remove_file(&file);let _=fs::remove_file(taskbar_guard::owner_file(dir));true}else{false}
}
pub(super) unsafe fn enforce_native(){
 let hide=STATE.with(|s|s.borrow().hide_native);if !hide||!dockbar::registered(){return}
 if TEMPORARY.with(|t|t.borrow().map(|until|std::time::Instant::now()<until).unwrap_or(false)){return}
 if !taskbar_guard::alive(){let dir=STATE.with(|s|s.borrow().dir.clone());restore_saved(&dir);return}
 if !is_auto(){set_auto(true);}if native_visible(){native_show(false);}
}
pub(super) unsafe fn show_temporarily(){if smooth_mode::enabled(){smooth_mode::stop();return;}TEMPORARY.with(|t|*t.borrow_mut()=Some(std::time::Instant::now()+std::time::Duration::from_secs(12)));native_show(true);set_auto(false);}
pub(super) unsafe fn taskbar_status()->String{format!("native_visible={} auto_hide={}",native_visible(),is_auto())}
pub(super) unsafe fn emergency_restore(){let Some(dir)=std::env::current_exe().ok().and_then(|p|p.parent().map(|p|p.to_owned()))else{return};if !restore_saved(&dir){native_show(true);}}
pub(super) unsafe fn apply_requested(){
 if smooth_mode::enabled(){smooth_mode::start(false);return;}
 let requested=STATE.with(|c|c.borrow().hide_native);if !requested||!dockbar::registered(){return}
 let dir=STATE.with(|c|c.borrow().dir.clone());let original=dir.join("taskbar-original.txt");
 let previous=fs::read_to_string(&original).ok().and_then(|s|s.trim().parse::<usize>().ok()).filter(|x|*x<4).unwrap_or_else(||{let mut d=appdata();SHAppBarMessage(4,&mut d)&3});
 if fs::write(&original,previous.to_string()).is_err(){return}
 ORIGINAL.with(|o|*o.borrow_mut()=Some(previous));
 if fs::write(taskbar_guard::owner_file(&dir),taskbar_guard::parent_pid().to_string()).is_err()||!taskbar_guard::protected(){restore_saved(&dir);if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("taskbar-mode.txt","GUARD NOT READY - NATIVE TASKBAR KEPT");}return}
 let auto=set_auto(true);let hidden=auto&&native_show(false);if !hidden{restore_saved(&dir);}
 if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("taskbar-mode.txt",format!("native_taskbar_hidden={} recovery_guard={} old_state={}",hidden,taskbar_guard::alive(),previous));}
}
pub(super) unsafe fn restore(){if smooth_mode::enabled(){return;}TEMPORARY.with(|t|*t.borrow_mut()=None);ORIGINAL.with(|o|{o.borrow_mut().take();});let dir=STATE.with(|s|s.borrow().dir.clone());if dir.join("taskbar-owner.txt").is_file()||dir.join("taskbar-original.txt").is_file(){restore_saved(&dir);}}

pub(super) unsafe fn stop(){restore();let hwnd=ROOT.swap(0,Ordering::Relaxed);if hwnd!=0{if !smooth_mode::enabled(){let mut n=nid(hwnd);Shell_NotifyIconW(2,&mut n);}UnregisterHotKey(hwnd,1);UnregisterHotKey(hwnd,2);}let icon=ICON.swap(0,Ordering::Relaxed);if icon!=0{DestroyIcon(icon);}}
pub(super) unsafe fn menu(){let hwnd=ROOT.load(Ordering::Relaxed);if hwnd==0{return}let m=CreatePopupMenu();if m==0{return}
 let (week,right,hide,calendar)=STATE.with(|s|{let s=s.borrow();(s.show_week,s.show_right,s.hide_native,s.show_calendar)});let entries=[(8,"Dota Desk settings"),(13,if desktop_icons::hidden(){"Show desktop icons"}else{"Hide desktop icons"}),(14,"Dota Desk taskbar settings"),(9,if smooth_mode::enabled(){"Restore Windows taskbar (exit)"}else{"Show Windows taskbar for 12 seconds"}),(10,"Task view"),(11,"Quick settings"),(12,"Notifications / calendar"),(1,if week{"Hide This Week"}else{"Show This Week"}),(2,if right{"Hide right-side widgets"}else{"Show right-side widgets"}),(7,if calendar{"Hide calendar"}else{"Show calendar"}),(3,if smooth_mode::enabled(){"Dota Desk taskbar settings"}else if hide{"Restore Windows taskbar"}else{"Use Dota Desk as main taskbar"}),(4,"Next theme"),(5,"Open music & control panel"),(6,"Exit Dota Desk (restore taskbar)")];for(i,label)in entries{AppendMenuW(m,0,i,wide(label).as_ptr());}let clock=CreatePopupMenu();if clock!=0{let pos=STATE.with(|s|s.borrow().clock_position);for(i,label)in ["Left","Right","Hide clock"].iter().enumerate(){AppendMenuW(clock,if pos as usize==i{8}else{0},40+i,wide(label).as_ptr());}AppendMenuW(m,0x10,clock as usize,wide("Clock position").as_ptr());}for (title,base,pos) in [("Music position",43,STATE.with(|s|s.borrow().music_position)),("This Week position",46,STATE.with(|s|{let s=s.borrow();if s.show_week{s.week_position}else{2}}))]{let menu=CreatePopupMenu();if menu!=0{for(i,label)in ["Left","Right","Hide"].iter().enumerate(){AppendMenuW(menu,if pos as usize==i{8}else{0},base+i,wide(label).as_ptr());}AppendMenuW(m,0x10,menu as usize,wide(title).as_ptr());}}let looks=CreatePopupMenu();if looks!=0{let chosen=STATE.with(|s|s.borrow().theme);for(i,t)in THEMES.iter().enumerate(){AppendMenuW(looks,if chosen==i{8}else{0},20+i,wide(t.name).as_ptr());}AppendMenuW(m,0x10,looks as usize,wide("Choose look (14 themes)").as_ptr());}let mut p=Point::default();GetCursorPos(&mut p);SetForegroundWindow(hwnd);let chosen=TrackPopupMenu(m,0x0100|0x0002,p.x,p.y,0,hwnd,null());DestroyMenu(m);
 match chosen{8=>launcher::open(true),13=>{desktop_icons::toggle();},14=>{if smooth_mode::enabled(){smooth_mode::start(true);}},9=>show_temporarily(),10=>launcher::win_key(0x09),11=>launcher::win_key(b'A'),12=>launcher::win_key(b'N'),43..=45=>STATE.with(|s|{let mut s=s.borrow_mut();s.music_position=(chosen-43)as u8;s.save();}),46..=48=>STATE.with(|s|{let mut s=s.borrow_mut();s.show_week=chosen!=48;s.week_position=if chosen==48{0}else{(chosen-46)as u8};s.save();}),40..=42=>STATE.with(|s|{let mut s=s.borrow_mut();s.clock_position=(chosen-40)as u8;s.save();}),20..=33=>execute(hwnd,Action::Theme((chosen-20)as usize)),7=>STATE.with(|s|{let mut s=s.borrow_mut();s.show_calendar=!s.show_calendar;s.save();}),1=>STATE.with(|s|{let mut s=s.borrow_mut();s.show_week=!s.show_week;if s.show_week&&s.week_position==2{s.week_position=0;}s.save();}),2=>STATE.with(|s|{let mut s=s.borrow_mut();s.show_right=!s.show_right;s.save();}),3=>{if smooth_mode::enabled(){smooth_mode::start(true);return;}let hide=STATE.with(|s|{let mut s=s.borrow_mut();s.hide_native=!s.hide_native;s.save();s.hide_native});if hide{apply_requested()}else{restore();}},4=>execute(hwnd,Action::ThemeNext),5=>{ShowWindow(hwnd,4);execute(hwnd,Action::Tab(1));},6=>{smooth_mode::stop();return},_=>{}}
 InvalidateRect(hwnd,null(),0);
}

pub(super) unsafe fn redraw_root(){let hwnd=ROOT.load(Ordering::Relaxed);if hwnd!=0{InvalidateRect(hwnd,null(),0);}}
