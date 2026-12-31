
#![allow(non_snake_case)]
mod desklook; mod media; mod glass; mod dockapps; mod crystal; mod discord; mod vector_text; mod gpu_anim; mod tasktrack; mod dockbar; mod tray; mod lyrics; mod desktop_icons; mod launcher; mod taskbar_guard; mod audio; mod smooth_mode; mod discord_notice; mod emoji_text;
use std::{cell::RefCell, ffi::c_void, fs, path::PathBuf, ptr::{null, null_mut}, mem::zeroed};
type H=isize; type U=u32; type L=isize;
#[repr(C)] #[derive(Clone,Copy,Default)] struct Rect {left:i32,top:i32,right:i32,bottom:i32}
#[repr(C)] #[derive(Clone,Copy,Default)] struct Point {x:i32,y:i32}
#[repr(C)] struct MouseTrack{size:U,flags:U,hwnd:H,hover:U}
#[repr(C)] struct Msg {hwnd:H,message:U,wparam:usize,lparam:L,time:U,pt:Point,lprivate:U}
#[repr(C)] struct WndClass {style:U,proc:Option<unsafe extern "system" fn(H,U,usize,L)->L>,cls:i32,wnd:i32,instance:H,icon:H,cursor:H,background:H,menu:*const u16,name:*const u16}
#[repr(C)] struct Paint {hdc:H,erase:i32,rc:Rect,restore:i32,inc_update:i32,reserved:[u8;32]}
#[repr(C)] #[derive(Default)] struct SysTime {year:u16,month:u16,weekday:u16,day:u16,hour:u16,minute:u16,second:u16,millis:u16}
#[repr(C)] struct Size {cx:i32,cy:i32}
#[link(name="ole32")] extern "system" {fn CoInitializeEx(p:*mut c_void,flags:U)->i32; fn CoUninitialize();}
#[link(name="kernel32")] extern "system" {fn GetModuleHandleW(name:*const u16)->H;fn CreateMutexW(attr:*mut c_void,initial:i32,name:*const u16)->H;fn GetLastError()->U;fn CloseHandle(h:H)->i32; fn GetLocalTime(t:*mut SysTime);}
#[link(name="user32")] extern "system" {
 fn RegisterClassW(c:*const WndClass)->u16; fn CreateWindowExW(ex:U,class:*const u16,title:*const u16,style:U,x:i32,y:i32,cx:i32,cy:i32,parent:H,menu:H,instance:H,param:*mut c_void)->H;
 fn ShowWindow(h:H,cmd:i32)->i32; fn UpdateWindow(h:H)->i32; fn GetMessageW(m:*mut Msg,h:H,a:U,b:U)->i32;fn TranslateMessage(m:*const Msg)->i32;fn DispatchMessageW(m:*const Msg)->L;
 fn DefWindowProcW(h:H,m:U,w:usize,l:L)->L;fn PostQuitMessage(code:i32);fn DestroyWindow(h:H)->i32; fn BeginPaint(h:H,p:*mut Paint)->H; fn EndPaint(h:H,p:*const Paint)->i32;
 fn GetClientRect(h:H,r:*mut Rect)->i32;fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32;fn SetTimer(h:H,id:usize,ms:U,p:usize)->usize;fn KillTimer(h:H,id:usize)->i32;
 fn LoadCursorW(h:H,name:*const u16)->H;fn GetSystemMetrics(index:i32)->i32;fn SystemParametersInfoW(action:U,param:U,p:*mut c_void,flags:U)->i32;
 fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,hh:i32,flags:U)->i32;fn SetWindowRgn(h:H,r:H,redraw:i32)->i32;fn GetWindowLongPtrW(h:H,idx:i32)->L;fn SetWindowLongPtrW(h:H,idx:i32,style:L)->L;fn SetLayeredWindowAttributes(h:H,key:U,alpha:u8,flags:U)->i32;fn GetWindowRect(h:H,r:*mut Rect)->i32;fn SetFocus(h:H)->H;fn TrackMouseEvent(event:*mut MouseTrack)->i32;
 fn ReleaseCapture()->i32;fn SendMessageW(h:H,m:U,w:usize,l:L)->L;fn keybd_event(vk:u8,scan:u8,flags:U,extra:usize);
 fn MessageBoxW(h:H,t:*const u16,c:*const u16,ty:U)->i32; fn SetProcessDPIAware()->i32;
}
#[link(name="gdi32")] extern "system" {
 fn CreateSolidBrush(c:U)->H;fn CreateRectRgn(l:i32,t:i32,r:i32,b:i32)->H;fn CreateRoundRectRgn(l:i32,t:i32,r:i32,b:i32,x:i32,y:i32)->H;fn CombineRgn(d:H,a:H,b:H,mode:i32)->i32;fn SelectObject(h:H,o:H)->H;fn DeleteObject(o:H)->i32;fn GetStockObject(i:i32)->H;
 fn Rectangle(h:H,l:i32,t:i32,r:i32,b:i32)->i32;fn RoundRect(h:H,l:i32,t:i32,r:i32,b:i32,ew:i32,eh:i32)->i32;fn Ellipse(h:H,l:i32,t:i32,r:i32,b:i32)->i32;fn Polygon(h:H,p:*const Point,n:i32)->i32;
 fn SetBkMode(h:H,mode:i32)->i32;fn SetTextColor(h:H,c:U)->U;fn TextOutW(h:H,x:i32,y:i32,t:*const u16,n:i32)->i32;fn GetTextExtentPoint32W(h:H,t:*const u16,n:i32,s:*mut Size)->i32;
 fn CreateFontW(h:i32,w:i32,esc:i32,ori:i32,weight:i32,it:U,under:U,strike:U,ch:U,out:U,clip:U,quality:U,pitch:U,face:*const u16)->H;
 fn CreateCompatibleDC(h:H)->H;fn CreateCompatibleBitmap(h:H,x:i32,y:i32)->H;fn DeleteDC(h:H)->i32;fn BitBlt(dest:H,x:i32,y:i32,w:i32,hh:i32,src:H,sx:i32,sy:i32,op:U)->i32;fn StretchBlt(dest:H,x:i32,y:i32,w:i32,hh:i32,src:H,sx:i32,sy:i32,sw:i32,sh:i32,op:U)->i32;fn SetStretchBltMode(dc:H,mode:i32)->i32;fn SetBrushOrgEx(dc:H,x:i32,y:i32,p:*mut Point)->i32;
}
#[link(name="shell32")] extern "system" {fn ShellExecuteW(h:H,op:*const u16,file:*const u16,parameters:*const u16,dir:*const u16,show:i32)->H;}
const WM_PAINT:U=15;const WM_DESTROY:U=2;const WM_TIMER:U=0x113;const WM_SIZE:U=5;const WM_LBUTTONDOWN:U=0x201;const WM_CHAR:U=0x102;const WM_KEYDOWN:U=0x100;const WM_ERASEBKGND:U=20;const WM_CREATE:U=1;const WM_NCLBUTTONDOWN:U=0xA1;
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
fn rgb(r:u8,g:u8,b:u8)->U{r as U|((g as U)<<8)|((b as U)<<16)}
fn from_hex(c:U)->U{rgb((c>>16) as u8,(c>>8) as u8,c as u8)}
fn mix(a:U,b:U,t:f32)->U{let f=|s:u32|(((a>>s&255) as f32*(1.-t)+(b>>s&255) as f32*t).clamp(0.,255.)) as U; f(0)|(f(8)<<8)|(f(16)<<16)}
#[derive(Copy,Clone)] struct Theme {name:&'static str,top:U,bottom:U,accent:U,mountain:U,night:bool}
const THEMES:[Theme;14]=[
 Theme{name:"Rose dusk",top:0x352543,bottom:0xf5a397,accent:0xffa6c9,mountain:0x453c6b,night:false},
 Theme{name:"Moonlit forest",top:0x0b1738,bottom:0x4059a9,accent:0xa4c7ff,mountain:0x112746,night:true},
 Theme{name:"Rain city",top:0x113b42,bottom:0x77a8a0,accent:0x8ee8d7,mountain:0x16444c,night:true},
 Theme{name:"Violet hour",top:0x1c1043,bottom:0xa562c3,accent:0xe6a8ff,mountain:0x292143,night:true},
 Theme{name:"Amber dream",top:0x52274a,bottom:0xffc47a,accent:0xffcb97,mountain:0x734355,night:false},
 Theme{name:"Deep ocean",top:0x0b2848,bottom:0x64b7ba,accent:0x7dd7eb,mountain:0x275071,night:false},
 Theme{name:"Sakura",top:0x6b3f62,bottom:0xf8c2c8,accent:0xffa8d2,mountain:0x80536e,night:false},
 Theme{name:"Aurora",top:0x112948,bottom:0x4f9f82,accent:0x9cfad7,mountain:0x244854,night:true},
 Theme{name:"Sandstone",top:0x5c4255,bottom:0xeebd96,accent:0xffdea9,mountain:0x7d554b,night:false},
 Theme{name:"Snowfall",top:0x33455f,bottom:0xc6d9ec,accent:0xe5f5ff,mountain:0x58748b,night:false},
 Theme{name:"Deep plum",top:0x251333,bottom:0x783e6c,accent:0xf7a6d5,mountain:0x3a203f,night:true},
 Theme{name:"Mint valley",top:0x23455a,bottom:0xa6c8aa,accent:0xbbefc5,mountain:0x4b7467,night:false},
 Theme{name:"Crimson night",top:0x261b39,bottom:0xbf4e6b,accent:0xff93a6,mountain:0x482841,night:true},
 Theme{name:"Midnight blue",top:0x07162b,bottom:0x344a8a,accent:0x91b9ff,mountain:0x17243e,night:true}
];
#[derive(Clone)] struct Todo {done:bool,text:String}
#[derive(Copy,Clone)] enum Action {DockApp(usize),Start,Control,Tab(usize),VolDown,VolMute,VolUp,Clipboard,Habit(usize),Spotify,ThemePrev,ThemeNext,Theme(usize),Prev,Play,Next,Toggle(usize),Remove(usize),TaskPage(usize),Edit,Add,Explorer,Settings,Discord,Apply,Restore,Photo,Desktop,Maximize,Minimize,Close,Capture,Focus,Feed,DiscordConnect,DiscordMute,DiscordDeafen,SeekAt(u8),VolumeLevel(u8),VolumeMixer,AudioOutput,Notifications}
#[derive(Copy,Clone)] struct Hit{rect:Rect,action:Action}
struct State {theme:usize,todos:Vec<Todo>,task_page:usize,habits:[bool;21],edit:String,editing:bool,hit:Vec<Hit>,dir:PathBuf,maximized:bool,restore:Rect,desktop:bool,desktop_restore:Rect,control:bool,control_anim:f32,control_start:Option<(std::time::Instant,f32)>,control_tab:usize,hover_dock:Option<usize>,hover_scale:f32,hover_top:Option<usize>,top_hover_strength:f32,last_media:u64,last_discord:u64,focus_end:Option<std::time::Instant>,pet:u32,status:String,last_minute:u16,wallpaper_saved:bool,show_week:bool,show_right:bool,hide_native:bool,show_calendar:bool,clock_position:u8,music_position:u8,week_position:u8,show_dash:bool,show_moon:bool,show_focus:bool,show_lyrics:bool,auto_immersive:bool,top_tabs:[bool;8],hover_open:bool,moon_position:u8,calendar_position:u8,focus_position:u8,auto_theme:bool,clock12:bool,date_style:u8,clock_style:u8}
impl State {
 fn load()->Self{
  let dir=std::env::current_exe().ok().and_then(|p|p.parent().map(|p|p.to_path_buf())).unwrap_or_else(||PathBuf::from("."));
  Self::load_from(dir)
 }
 fn load_from(dir:PathBuf)->Self{
  let theme=fs::metadata(dir.join("theme.txt")).ok().filter(|m|m.len()<128).and_then(|_|fs::read_to_string(dir.join("theme.txt")).ok()).and_then(|s|s.trim().parse::<usize>().ok()).filter(|n|*n<14).unwrap_or(0);
  let todos=fs::metadata(dir.join("tasks.txt")).ok().filter(|m|m.len()<16384).and_then(|_|fs::read_to_string(dir.join("tasks.txt")).ok()).map(|s|s.lines().take(8).filter_map(|l|{let (k,t)=l.split_once('\t')?;Some(Todo{done:k=="1",text:t.chars().take(75).collect()})}).collect()).unwrap_or_else(||Vec::new());
  let wallpaper_saved=dir.join("original-wallpaper.txt").is_file();let options=fs::read_to_string(dir.join("desktop-options.txt")).unwrap_or_else(|_|"0100".into());let opts=options.as_bytes();let show_week=opts.first()==Some(&49u8);let show_right=opts.get(1)!=Some(&48u8);let hide_native=opts.get(2)==Some(&49u8);let show_calendar=opts.get(3)==Some(&49u8);let pos=|i|match opts.get(i){Some(b'1')=>1,Some(b'2')=>2,Some(b'3')=>3,_=>0};let clock_position=pos(4);let music_position=pos(5);let week_position=pos(6);let flag=|i|opts.get(i)!=Some(&b'0');let show_dash=flag(7);let show_moon=flag(8);let show_focus=flag(9);let show_lyrics=flag(10);let auto_immersive=flag(11);let top_tabs=std::array::from_fn(|i|flag(12+i));let hover_open=flag(20);let old_right=|i,visible|if opts.get(i).is_some(){pos(i)}else if show_right&&visible{1}else{2};let moon_position=old_right(21,show_moon);let calendar_position=old_right(22,show_calendar);let focus_position=old_right(23,show_focus);let auto_theme=flag(24);let clock12=opts.get(25)==Some(&b'1');let date_style=pos(26).min(2);let clock_style=opts.get(27).copied().unwrap_or(b'0').saturating_sub(b'0').min(5);let active_tab=top_tabs.iter().position(|x|*x).unwrap_or(0);
  let mut habits=[false;21];if let Ok(bits)=fs::read_to_string(dir.join("habits.txt")){for (i,b) in bits.bytes().take(21).enumerate(){habits[i]=b==b'1';}}Self{theme,todos,task_page:0,habits,edit:String::new(),editing:false,hit:Vec::new(),dir,maximized:false,restore:Rect::default(),desktop:false,desktop_restore:Rect::default(),control:false,control_anim:0.,control_start:None,control_tab:active_tab,hover_dock:None,hover_scale:0.,hover_top:None,top_hover_strength:0.,last_media:0,last_discord:0,focus_end:None,pet:0,status:"Local only  /  Ready".into(),last_minute:99,wallpaper_saved,show_week,show_right,hide_native,show_calendar,clock_position,music_position,week_position,show_dash,show_moon,show_focus,show_lyrics,auto_immersive,top_tabs,hover_open,moon_position,calendar_position,focus_position,auto_theme,clock12,date_style,clock_style}
 }
 fn save(&mut self){let _=fs::write(self.dir.join("desktop-options.txt"),format!("{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}",self.show_week as u8,self.show_right as u8,self.hide_native as u8,self.show_calendar as u8,self.clock_position,self.music_position,self.week_position,self.show_dash as u8,self.show_moon as u8,self.show_focus as u8,self.show_lyrics as u8,self.auto_immersive as u8,self.top_tabs.iter().map(|b|if *b{'1'}else{'0'}).collect::<String>(),self.hover_open as u8,self.moon_position,self.calendar_position,self.focus_position,self.auto_theme as u8,self.clock12 as u8,self.date_style,self.clock_style));let bits:String=self.habits.iter().map(|b|if *b{'1'}else{'0'}).collect();let _=fs::write(self.dir.join("habits.txt"),bits);let tasks=self.todos.iter().map(|t|format!("{}\t{}\n",if t.done{"1"}else{"0"},t.text.replace(['\n','\r','\t']," "))).collect::<String>();if fs::write(self.dir.join("theme.txt"),self.theme.to_string()).is_err()||fs::write(self.dir.join("tasks.txt"),tasks).is_err(){self.status="Could not save settings".into()}}
 fn add(&mut self){let t=self.edit.trim();if !t.is_empty()&&self.todos.len()<8{self.todos.push(Todo{done:false,text:t.to_owned()});self.task_page=self.todos.len().saturating_sub(1)/4;self.edit.clear();self.hit.retain(|h|!matches!(h.action,Action::Toggle(_)|Action::Remove(_)|Action::TaskPage(_)));self.save()}else if self.todos.len()>=8{self.status="8 task slots full".into();}}
}
impl State { fn remove_task(&mut self,i:usize){if i>=self.todos.len(){return;}self.todos.remove(i);self.task_page=self.task_page.min(self.todos.len().saturating_sub(1)/4);self.hit.retain(|h|!matches!(h.action,Action::Toggle(_)|Action::Remove(_)|Action::TaskPage(_)));self.save();} }
thread_local!{static STATE:RefCell<State>=RefCell::new(State::load());}
fn rr(x:i32,y:i32,w:i32,h:i32)->Rect{Rect{left:x,top:y,right:x+w,bottom:y+h}}
unsafe fn fill(dc:H,r:Rect,c:U,radius:i32){let brush=CreateSolidBrush(c);let ob=SelectObject(dc,brush);let op=SelectObject(dc,GetStockObject(8));if radius>0{RoundRect(dc,r.left,r.top,r.right,r.bottom,radius,radius);}else{Rectangle(dc,r.left,r.top,r.right,r.bottom);}SelectObject(dc,op);SelectObject(dc,ob);DeleteObject(brush);}
unsafe fn oval(dc:H,r:Rect,c:U){let b=CreateSolidBrush(c);let ob=SelectObject(dc,b);let op=SelectObject(dc,GetStockObject(8));Ellipse(dc,r.left,r.top,r.right,r.bottom);SelectObject(dc,op);SelectObject(dc,ob);DeleteObject(b);}
unsafe fn poly(dc:H,p:&[Point],c:U){let b=CreateSolidBrush(c);let ob=SelectObject(dc,b);let op=SelectObject(dc,GetStockObject(8));Polygon(dc,p.as_ptr(),p.len() as i32);SelectObject(dc,op);SelectObject(dc,ob);DeleteObject(b);}
unsafe fn txt(dc:H,x:i32,y:i32,s:&str,size:i32,weight:i32,color:U,center:i32){ if vector_text::text(dc,x,y,s,size,weight,color,center,"Segoe UI"){return;}
 let face=wide("Segoe UI");let f=CreateFontW(-size.max(9),0,0,0,weight,0,0,0,1,0,0,4,0,face.as_ptr());let old=SelectObject(dc,f);SetBkMode(dc,1);SetTextColor(dc,color);let t:Vec<u16>=s.encode_utf16().collect();let mut dim=Size{cx:0,cy:0};GetTextExtentPoint32W(dc,t.as_ptr(),t.len() as i32,&mut dim);let xx=if center==1{x-dim.cx/2}else if center==2{x-dim.cx}else{x};TextOutW(dc,xx,y,t.as_ptr(),t.len() as i32);SelectObject(dc,old);DeleteObject(f);
}
fn line_shape(x:f32,layer:usize)->f32{let a=layer as f32;0.67+0.075*a+(x*15.+a*1.6).sin()*0.038+(x*37.+a*0.8).sin()*0.014+(x*7.7+a).cos()*0.032}
unsafe fn landscape(dc:H,w:i32,h:i32,t:Theme){
 let top=from_hex(t.top);let bottom=from_hex(t.bottom);let steps=90;
 for i in 0..steps{let f=i as f32/steps as f32;fill(dc,rr(0,i*h/steps,w,(i+1)*h/steps-i*h/steps+1),mix(top,bottom,f),0);}
 let sunx=(w as f32*0.68) as i32;let suny=(h as f32*0.39) as i32;let rad=(h as f32*0.07) as i32;
 if t.night{for i in 0..75{let x=((i*137+123)%997)*w/997;let y=((i*i*31+73)%461)*h/950;oval(dc,rr(x,y,2+(i%3==0) as i32,2),mix(rgb(255,255,255),top,0.3));}}
 oval(dc,rr(sunx-rad,suny-rad,rad*2,rad*2),if t.night{rgb(239,242,251)}else{mix(rgb(255,231,184),from_hex(t.accent),0.2)});
 for layer in 0..4{let mut p=Vec::with_capacity(82);p.push(Point{x:0,y:h});for i in 0..81{let x=i as f32/80.;p.push(Point{x:(x*w as f32) as i32,y:(line_shape(x,layer)*h as f32) as i32})}p.push(Point{x:w,y:h});let c=mix(from_hex(t.mountain),rgb(10,17,28),layer as f32*0.21);poly(dc,&p,c);}
}
unsafe fn card(dc:H,r:Rect,color:U){fill(dc,rr(r.left+2,r.top+4,r.right-r.left,r.bottom-r.top),rgb(18,15,30),20);fill(dc,r,color,20);}
unsafe fn button(dc:H,s:&mut State,r:Rect,label:&str,color:U,fg:U,size:i32,act:Action){
 fill(dc,r,color,14);txt(dc,(r.left+r.right)/2,r.top+(r.bottom-r.top-size)/2-2,label,size,600,fg,1);s.hit.push(Hit{rect:r,action:act});
}
unsafe fn fit_text_width(dc:H,s:&str,size:i32,weight:i32,width:i32)->String{if width<=0{return String::new()}let face=wide("Segoe UI");let f=CreateFontW(-size.max(9),0,0,0,weight,0,0,0,1,0,0,4,0,face.as_ptr());if f==0{return trimfit(s,(width/(size.max(9)/2).max(1))as usize);}let old=SelectObject(dc,f);let measure=|v:&str|{let a:Vec<u16>=v.encode_utf16().collect();let mut z=Size{cx:0,cy:0};GetTextExtentPoint32W(dc,a.as_ptr(),a.len()as i32,&mut z);z.cx};let result=if measure(s)<=width{s.to_owned()}else{let chars:Vec<char>=s.chars().collect();let mut lo=0usize;let mut hi=chars.len();while lo<hi{let mid=(lo+hi+1)/2;let t=chars[..mid].iter().collect::<String>()+"…";if measure(&t)<=width{lo=mid}else{hi=mid-1}}chars[..lo].iter().collect::<String>()+"…"};SelectObject(dc,old);DeleteObject(f);result}
fn trimfit(t:&str,n:usize)->String{if t.chars().count()>n{t.chars().take(n.saturating_sub(1)).chain(Some('…')).collect()}else{t.into()}}
fn days_in(y:u16,m:u16)->u16{match m{1|3|5|7|8|10|12=>31,4|6|9|11=>30,2=>if y%4==0&&(y%100!=0||y%400==0){29}else{28},_=>30}}
unsafe fn render(dc:H,w:i32,h:i32,s:&mut State){if s.desktop{desklook::render(dc,w,h,s);return;}
 let t=THEMES[s.theme];landscape(dc,w,h,t);s.hit.clear();
 let scale=(h as f32/730.).min(w as f32/1120.).clamp(0.5,1.5);let p=|a:i32|(a as f32*scale).round() as i32;let white=rgb(247,240,250);let muted=mix(white,from_hex(t.top),0.30);let accent=from_hex(t.accent);let panel=mix(from_hex(t.top),rgb(15,16,26),0.48);let sub=mix(panel,accent,0.18);
 let margin=p(28);let gap=p(12);let leftw=p(274);let rightw=p(226);let right=w-margin-rightw;let header=p(58);
 txt(dc,margin,p(17),"DOTA DESK",p(17),700,white,0);txt(dc,margin+p(112),p(19),&format!("·  {}",t.name),p(13),400,muted,0);
 button(dc,s,rr(w-margin-p(104),p(12),p(32),p(30)),"−",panel,white,p(18),Action::Minimize);
 button(dc,s,rr(w-margin-p(68),p(12),p(32),p(30)),"□",panel,white,p(17),Action::Maximize);
 button(dc,s,rr(w-margin-p(32),p(12),p(32),p(30)),"×",panel,white,p(19),Action::Close);
 let mut now=SysTime::default();GetLocalTime(&mut now);s.last_minute=now.minute;
 let y=header+gap;card(dc,rr(margin,y,leftw,p(145)),panel);
 txt(dc,margin+p(18),y+p(12),"LOCAL TIME",p(11),600,muted,0);
 txt(dc,margin+p(18),y+p(29),&format!("{:02}:{:02}",now.hour,now.minute),p(54),300,white,0);
 let wd=["Sunday","Monday","Tuesday","Wednesday","Thursday","Friday","Saturday"];
 let mo=["January","February","March","April","May","June","July","August","September","October","November","December"];
 txt(dc,margin+p(18),y+p(103),&format!("{}, {} {}",wd[now.weekday as usize],mo[now.month.saturating_sub(1).min(11) as usize],now.day),p(14),500,muted,0);
 let y2=y+p(145)+gap;card(dc,rr(margin,y2,leftw,p(128)),panel);
 txt(dc,margin+p(17),y2+p(13),"NOW PLAYING · SYSTEM MEDIA",p(11),600,muted,0);
 txt(dc,margin+p(17),y2+p(32),"Music controls",p(19),600,white,0);
 txt(dc,margin+p(17),y2+p(58),"Use your active player",p(12),400,muted,0);
 for (i,(a,label)) in [(Action::Prev,"◀"),(Action::Play,"▶ / Ⅱ"),(Action::Next,"▶")].into_iter().enumerate(){button(dc,s,rr(margin+p(17)+i as i32*p(81),y2+p(81),p(72),p(32)),label,sub,white,p(14),a);}
 let y3=y2+p(128)+gap;let dock_y=h-p(69);let todo_h=(dock_y-y3-gap).max(p(135)).min(p(298));card(dc,rr(margin,y3,leftw,todo_h),panel);
 txt(dc,margin+p(18),y3+p(12),"TODAY / TO-DO",p(11),600,muted,0);
 let count=s.todos.iter().filter(|a|a.done).count();
 txt(dc,margin+leftw-p(18),y3+p(12),&format!("{}/{}",count,s.todos.len()),p(11),600,accent,2);
 let avail=((todo_h-p(73))/p(27)).max(1) as usize;
 let rows:Vec<_>=s.todos.iter().take(avail).cloned().collect();
 for (i,td) in rows.iter().enumerate(){let yy=y3+p(35)+i as i32*p(27);let r=rr(margin+p(14),yy,leftw-p(50),p(25));oval(dc,rr(margin+p(18),yy+p(4),p(16),p(16)),if td.done{accent}else{sub});if td.done{txt(dc,margin+p(26),yy+p(2),"✓",p(12),700,panel,1);}txt(dc,margin+p(43),yy+p(4),&trimfit(&td.text,26),p(13),400,if td.done{muted}else{white},0);s.hit.push(Hit{rect:r,action:Action::Toggle(i)});button(dc,s,rr(margin+leftw-p(33),yy+p(2),p(20),p(21)),"×",panel,muted,p(12),Action::Remove(i));}
 let input_y=y3+todo_h-p(37);let input=rr(margin+p(13),input_y,leftw-p(58),p(27));fill(dc,input,sub,10);txt(dc,input.left+p(9),input.top+p(5),&if s.editing{format!("{}│",trimfit(&s.edit,23))}else if s.edit.is_empty(){"Add task…".to_owned()}else{trimfit(&s.edit,24)},p(12),400,muted,0);s.hit.push(Hit{rect:input,action:Action::Edit});button(dc,s,rr(margin+leftw-p(40),input_y,p(27),p(27)),"+",accent,panel,p(17),Action::Add);
 // Right: calendar, focus and theme chip
 card(dc,rr(right,y,rightw,p(172)),panel);txt(dc,right+p(16),y+p(13),"CALENDAR",p(11),600,muted,0);txt(dc,right+p(16),y+p(34),&format!("{} {}",mo[now.month.saturating_sub(1).min(11) as usize],now.year),p(16),600,white,0);
 let cw=(rightw-p(28))/7;let start=((now.weekday as i32-(now.day as i32-1)%7+7)%7) as u16;let labels=["S","M","T","W","T","F","S"];
 for (i,l) in labels.iter().enumerate(){txt(dc,right+p(14)+cw*i as i32+cw/2,y+p(61),l,p(10),600,muted,1);}
 for day in 1..=days_in(now.year,now.month){let ix=start+day-1;let x=right+p(14)+cw*(ix%7) as i32+cw/2;let yy=y+p(77)+p(14)*(ix/7) as i32;if day==now.day{oval(dc,rr(x-p(9),yy-1,p(18),p(17)),accent);}txt(dc,x,yy,&day.to_string(),p(10),if day==now.day{700}else{400},if day==now.day{panel}else{white},1);}
 let fy=y+p(172)+gap;card(dc,rr(right,fy,rightw,p(127)),panel);txt(dc,right+p(16),fy+p(14),"FOCUS TIMER",p(11),600,muted,0);
 let remain=s.focus_end.map(|x|x.saturating_duration_since(std::time::Instant::now()).as_secs()).unwrap_or(25*60);txt(dc,right+rightw/2,fy+p(28),&format!("{:02}:{:02}",remain/60,remain%60),p(36),300,white,1);
 button(dc,s,rr(right+p(16),fy+p(84),rightw-p(32),p(28)),if s.focus_end.is_some(){"Stop focus"}else{"Start 25 min"},sub,white,p(12),Action::Focus);
 let ty=fy+p(127)+gap;card(dc,rr(right,ty,rightw,p(118)),panel);txt(dc,right+p(16),ty+p(12),"14 LOOKS",p(11),600,muted,0);
 txt(dc,right+p(16),ty+p(32),t.name,p(16),600,white,0);
 for i in 0..14 {let col=i%7;let row=i/7;let x=right+p(17)+p(27)*col as i32;let yy=ty+p(65)+p(22)*row as i32;let r=rr(x,yy,p(18),p(18));oval(dc,r,from_hex(THEMES[i].accent));if i==s.theme{txt(dc,x+p(9),yy-1,"✓",p(12),700,panel,1);}s.hit.push(Hit{rect:r,action:Action::Theme(i)});}
 // Center: intentionally lots of scenery, subtle title.
 let cx=w/2;let center_left=margin+leftw+gap;let center_right=right-gap;
 if center_right-center_left>p(200){txt(dc,cx,(h as f32*0.27) as i32,&t.name.to_uppercase(),p(14),600,white,1);txt(dc,cx,(h as f32*0.27) as i32+p(21),"YOUR DESKTOP. YOUR MOOD.",p(10),400,white,1);}
 // dock
 let labels=[(Action::ThemePrev,"‹"),(Action::ThemeNext,"Look ›"),(Action::Apply,"Wallpaper"),(Action::Explorer,"Files"),(Action::Discord,"Discord"),(Action::Capture,"Capture"),(Action::Feed,"♥ Cat"),(Action::Settings,"Settings"),(Action::Restore,"Restore"),(Action::Photo,"Photo"),(Action::Desktop,if s.desktop{"Preview"}else{"Desktop"})];
 let bw=p(74);let dw=bw*labels.len() as i32+p(16);let dx=(w-dw)/2;let dy=h-p(55);card(dc,rr(dx,dy,dw,p(42)),panel);
 for (i,(a,l)) in labels.into_iter().enumerate(){let x=dx+p(8)+i as i32*bw;button(dc,s,rr(x+2,dy+p(5),bw-4,p(32)),l,sub,white,p(if l=="Wallpaper"{11}else{12}),a);}
 txt(dc,margin,h-p(82),&trimfit(&s.status,80),p(11),600,white,0);
}
fn rgb_from_c(c:U)->[u8;3]{[(c>>16) as u8,(c>>8) as u8,c as u8]}
fn make_wallpaper(path:&std::path::Path,t:Theme)->std::io::Result<()>{
 let (w,h)=(1920usize,1080usize);let mut out=Vec::with_capacity(54+w*h*3);out.extend(b"BM");out.extend(((54+w*h*3) as u32).to_le_bytes());out.extend([0;4]);out.extend(54u32.to_le_bytes());out.extend(40u32.to_le_bytes());out.extend((w as i32).to_le_bytes());out.extend((h as i32).to_le_bytes());out.extend(1u16.to_le_bytes());out.extend(24u16.to_le_bytes());out.extend([0;4]);out.extend(((w*h*3) as u32).to_le_bytes());out.extend([0;16]);
 let top=from_hex(t.top);let bottom=from_hex(t.bottom);let hills=from_hex(t.mountain);let hx:Vec<_>=(0..w).map(|x|[0,1,2,3].map(|l|line_shape(x as f32/w as f32,l))).collect();
 for y in (0..h).rev(){let yf=y as f32/h as f32;let base=mix(top,bottom,yf);for x in 0..w{let xf=x as f32/w as f32;let mut c=base;let dx=(xf-0.68)*w as f32/h as f32;let dy=yf-0.39;if dx*dx+dy*dy<0.07*0.07{c=if t.night{rgb(239,242,251)}else{mix(rgb(255,231,184),from_hex(t.accent),0.2)};}for l in 0..4{if yf>=hx[x][l]{c=mix(hills,rgb(10,17,28),l as f32*0.21);}}out.extend(rgb_from_c(c));}}
 fs::write(path,out)
}
unsafe fn open_fixed(hwnd:H,target:&str)->bool{let op=wide("open");let file=wide(target);ShellExecuteW(hwnd,op.as_ptr(),file.as_ptr(),null(),null(),1)>32}
unsafe fn media(vk:u8){keybd_event(vk,0,0,0);keybd_event(vk,0,2,0);}
fn collapse_for_settings(s:&mut State)->bool{
 if !s.desktop||(!s.control&&s.control_start.is_none()){return false;}
 s.control=false;s.control_anim=0.;s.control_start=None;s.hover_top=None;s.top_hover_strength=0.;s.editing=false;true
}
fn settings_handoff_test()->bool{
 let mut s=State::load();s.desktop=true;s.control=true;s.control_anim=1.;s.control_start=Some((std::time::Instant::now(),0.4));s.hover_top=Some(7);s.top_hover_strength=1.;s.editing=true;
 let opened=collapse_for_settings(&mut s)&&!s.control&&s.control_anim==0.&&s.control_start.is_none()&&s.hover_top.is_none()&&s.top_hover_strength==0.&&!s.editing;
 let repeated=!collapse_for_settings(&mut s);s.control_anim=0.4;s.control_start=Some((std::time::Instant::now(),0.4));let animating=collapse_for_settings(&mut s)&&s.control_anim==0.&&s.control_start.is_none();
 s.desktop=false;s.control=true;let preview=!collapse_for_settings(&mut s)&&s.control;
 opened&&repeated&&animating&&preview
}
// Settings transfers focus to a separate top-level launcher window. Closing the
// dashboard first also cancels any pending hover/animation callback; never use
// the normal execute() focus tail after handing off to the launcher.
unsafe fn open_dashboard_settings(hwnd:H){
 let collapse=STATE.with(|c|collapse_for_settings(&mut c.borrow_mut()));
 if collapse{for timer in [3,5,6,7]{KillTimer(hwnd,timer);}gpu_anim::stop();set_desktop_region(hwnd);}
 launcher::open(true);
}
unsafe fn execute(hwnd:H,a:Action){
 match a{
 Action::Close=>{DestroyWindow(hwnd);return},
 Action::Minimize=>{ShowWindow(hwnd,6);return},
 Action::DockApp(i)=>{if !dockapps::launch(hwnd,i){STATE.with(|c|c.borrow_mut().status=format!("Could not open {}",dockapps::APPS[i].label));}},Action::Start=>{media(0x5B);},Action::VolDown=>media(0xAE),Action::VolUp=>media(0xAF),Action::VolMute=>{audio::toggle();},Action::VolumeLevel(v)=>{audio::set(v);},Action::VolumeMixer=>{open_fixed(hwnd,"ms-settings:apps-volume");},Action::AudioOutput=>{open_fixed(hwnd,"ms-settings:sound");},Action::SeekAt(v)=>media::send(media::Command::Seek(v)),Action::Notifications=>{launcher::win_key(b'N');},Action::Clipboard=>{keybd_event(0x5B,0,0,0);keybd_event(0x56,0,0,0);keybd_event(0x56,0,2,0);keybd_event(0x5B,0,2,0);},Action::Tab(i)=>{if i>=8||!STATE.with(|s|s.borrow().top_tabs[i]){return;}if i==2{audio::refresh();}let open=STATE.with(|c|{let mut s=c.borrow_mut();s.control_tab=i.min(7);if !s.control{s.control_anim=current_motion(&s);s.control=true;s.control_start=Some((std::time::Instant::now(),s.control_anim));true}else{false}});if open{begin_control_motion(hwnd);}InvalidateRect(hwnd,null(),0);},Action::Control=>{STATE.with(|c|{let mut s=c.borrow_mut();s.control_anim=current_motion(&s);s.control=!s.control;s.control_start=Some((std::time::Instant::now(),s.control_anim));});begin_control_motion(hwnd);if STATE.with(|c|c.borrow().desktop){set_desktop_region(hwnd);}},Action::Photo=>{choose_photo(hwnd);},Action::Desktop=>{toggle_desktop(hwnd);return},Action::Maximize=>{if STATE.with(|c|c.borrow().desktop){toggle_desktop(hwnd);return}let (maxed,r)=STATE.with(|cell|{let mut s=cell.borrow_mut();if !s.maximized{GetWindowRect(hwnd,&mut s.restore);s.maximized=true;}else{s.maximized=false;}(s.maximized,s.restore)});if maxed{let mut work=Rect::default();SystemParametersInfoW(0x30,0,&mut work as *mut _ as *mut c_void,0);SetWindowPos(hwnd,0,work.left,work.top,work.right-work.left,work.bottom-work.top,0x14);}else{SetWindowPos(hwnd,0,r.left,r.top,r.right-r.left,r.bottom-r.top,0x14);}},
 Action::Prev=>media::send(media::Command::Previous),Action::Play=>media::send(media::Command::Toggle),Action::Next=>media::send(media::Command::Next),Action::Spotify=>{if !open_fixed(hwnd,"spotify:"){STATE.with(|c|c.borrow_mut().status="Spotify is not installed".into());}},
 Action::Explorer=>{let p=std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(||PathBuf::from("C:\\Windows")).join("explorer.exe");open_fixed(hwnd,&p.to_string_lossy());},Action::Settings=>{open_dashboard_settings(hwnd);return},
 Action::DiscordMute=>{discord::shortcut(false);},Action::DiscordDeafen=>{discord::shortcut(true);},Action::DiscordConnect=>{discord::toggle();},Action::Discord=>{if !open_fixed(hwnd,"discord://"){STATE.with(|c|c.borrow_mut().status="Discord app is not registered".into());}},
 Action::Capture=>{if !open_fixed(hwnd,"ms-screenclip:"){STATE.with(|c|c.borrow_mut().status="Open Windows Snipping Tool manually".into());}},
 Action::Apply=>{let (dir,theme,saved)=STATE.with(|c|{let s=c.borrow();(s.dir.clone(),THEMES[s.theme],s.wallpaper_saved)});let res=MessageBoxW(hwnd,wide("Apply this look as your Windows wallpaper? The previous wallpaper path will be saved.").as_ptr(),wide("Dota Desk").as_ptr(),0x21);if res==1{if !saved{let mut buf=[0u16;32768];if SystemParametersInfoW(0x73,buf.len() as U,buf.as_mut_ptr() as *mut c_void,0)!=0{let n=buf.iter().position(|x|*x==0).unwrap_or(buf.len());if fs::write(dir.join("original-wallpaper.txt"),String::from_utf16_lossy(&buf[..n])).is_ok(){STATE.with(|c|c.borrow_mut().wallpaper_saved=true);}}}
 if !STATE.with(|c|c.borrow().wallpaper_saved){STATE.with(|c|c.borrow_mut().status="Could not back up wallpaper; cancelled".into());}
 else {let p=dir.join("wallpaper.bmp");if make_wallpaper(&p,theme).is_ok(){let mut w=wide(&p.to_string_lossy());let applied=SystemParametersInfoW(20,0,w.as_mut_ptr() as *mut c_void,3)!=0;STATE.with(|c|c.borrow_mut().status=if applied{"Wallpaper applied".into()}else{"Wallpaper couldn't be applied".into()});}}}},
 Action::Restore=>{let dir=STATE.with(|c|c.borrow().dir.clone());if let Ok(original)=fs::read_to_string(dir.join("original-wallpaper.txt")){if original.len()<32768&&(original.is_empty()||local_image_path(std::path::Path::new(&original)))&&MessageBoxW(hwnd,wide("Restore your saved wallpaper?").as_ptr(),wide("Dota Desk").as_ptr(),0x21)==1{let mut name=wide(&original);let ok=SystemParametersInfoW(20,0,name.as_mut_ptr() as *mut c_void,3)!=0;STATE.with(|c|c.borrow_mut().status=if ok{"Original wallpaper restored".into()}else{"Restore failed".into()});}}else{STATE.with(|c|c.borrow_mut().status="No wallpaper has been saved yet".into());}},
 _=>STATE.with(|c|{let mut s=c.borrow_mut();match a{
  Action::Habit(i)=>{if i<21{s.habits[i]=!s.habits[i];s.save();}},Action::ThemePrev=>{s.auto_theme=false;s.theme=(s.theme+13)%14;s.save();},Action::ThemeNext=>{s.auto_theme=false;s.theme=(s.theme+1)%14;s.save();},Action::Theme(i)=>{s.auto_theme=false;s.theme=i;s.save();},Action::Toggle(i)=>{if let Some(td)=s.todos.get_mut(i){td.done=!td.done;s.save();}},Action::Remove(i)=>{if i<s.todos.len(){s.remove_task(i);}},Action::TaskPage(page)=>{s.task_page=page.min(s.todos.len().saturating_sub(1)/4);s.hit.retain(|h|!matches!(h.action,Action::Toggle(_)|Action::Remove(_)|Action::TaskPage(_)));},Action::Edit=>{s.editing=true;},Action::Add=>s.add(),Action::Focus=>{s.focus_end=if s.focus_end.is_some(){None}else{Some(std::time::Instant::now()+std::time::Duration::from_secs(1500))};},Action::Feed=>{s.pet+=1;s.status=format!("Cat fed!  ♥  {}",s.pet);},_=>{}}})
 };SetFocus(hwnd);InvalidateRect(hwnd,null(),0);if matches!(a,Action::Remove(_)|Action::TaskPage(_)){UpdateWindow(hwnd);}
}


#[repr(C)] struct OpenFileName {
 size:U,owner:H,instance:H,filter:*const u16,custom:*mut u16,max_custom:U,filter_index:U,file:*mut u16,max_file:U,file_title:*mut u16,max_file_title:U,initial_dir:*const u16,title:*const u16,flags:U,file_offset:u16,file_extension:u16,def_ext:*const u16,custdata:L,hook:usize,template:*const u16,reserved:*mut c_void,reserved_size:U,flags_ex:U
}
#[link(name="comdlg32")] extern "system" {fn GetOpenFileNameW(ofn:*mut OpenFileName)->i32;}
fn local_image_path(p:&std::path::Path)->bool{
 use std::path::{Component,Prefix};
 matches!(p.components().next(),Some(Component::Prefix(x)) if matches!(x.kind(),Prefix::Disk(_)|Prefix::VerbatimDisk(_)))&&p.is_absolute()&&p.is_file()&&p.extension().and_then(|e|e.to_str()).map(|e|["jpg","jpeg","png","bmp"].contains(&e.to_ascii_lowercase().as_str())).unwrap_or(false)
}
unsafe fn choose_photo(hwnd:H){
 use std::{ffi::OsString,os::windows::ffi::OsStringExt};
 let mut buf=[0u16;32768];let filter:Vec<u16>="Images\0*.jpg;*.jpeg;*.png;*.bmp\0\0".encode_utf16().collect();let title=wide("Choose a local wallpaper image");
 let mut f:OpenFileName=zeroed();f.size=std::mem::size_of::<OpenFileName>() as U;f.owner=hwnd;f.filter=filter.as_ptr();f.filter_index=1;f.file=buf.as_mut_ptr();f.max_file=buf.len() as U;f.title=title.as_ptr();f.flags=0x00080000|0x00001000|0x00000800|0x00000008;
 if GetOpenFileNameW(&mut f)==0{return;}
 let n=buf.iter().position(|x|*x==0).unwrap_or(buf.len());let file=PathBuf::from(OsString::from_wide(&buf[..n]));if !local_image_path(&file){STATE.with(|c|c.borrow_mut().status="Choose a local JPG, PNG or BMP".into());return;}
 if MessageBoxW(hwnd,wide("Apply the selected local image as your wallpaper?").as_ptr(),wide("Dota Desk").as_ptr(),0x21)!=1{return;}
 let (dir,saved)=STATE.with(|c|{let s=c.borrow();(s.dir.clone(),s.wallpaper_saved)});
 if !saved {let mut orig=[0u16;32768];if SystemParametersInfoW(0x73,orig.len() as U,orig.as_mut_ptr() as *mut c_void,0)!=0{let n=orig.iter().position(|x|*x==0).unwrap_or(orig.len());if fs::write(dir.join("original-wallpaper.txt"),String::from_utf16_lossy(&orig[..n])).is_ok(){STATE.with(|c|c.borrow_mut().wallpaper_saved=true);}}}
 if !STATE.with(|c|c.borrow().wallpaper_saved){STATE.with(|c|c.borrow_mut().status="Could not save original wallpaper; cancelled".into());return;}
 let mut name:Vec<u16>=std::os::windows::ffi::OsStrExt::encode_wide(file.as_os_str()).chain(Some(0)).collect();
 let ok=SystemParametersInfoW(20,0,name.as_mut_ptr() as *mut c_void,3)!=0;
 STATE.with(|c|c.borrow_mut().status=if ok{"Local photo applied; use Desktop to see it".into()}else{"Windows could not set this image".into()});
}

unsafe fn set_desktop_region(hwnd:H){SetWindowRgn(hwnd,0,0);InvalidateRect(hwnd,null(),0);}
unsafe fn refresh_desktop_bounds(hwnd:H){if !STATE.with(|s|s.borrow().desktop){return;}let mut area=Rect::default();let mut old=Rect::default();if SystemParametersInfoW(0x30,0,&mut area as *mut _ as *mut c_void,0)==0||GetWindowRect(hwnd,&mut old)==0{return;}if area.right<=area.left||area.bottom<=area.top{return;}if (area.left,area.top,area.right,area.bottom)!=(old.left,old.top,old.right,old.bottom){gpu_anim::stop();discord_notice::close();launcher::reflow();SetWindowPos(hwnd,0,area.left,area.top,area.right-area.left,area.bottom-area.top,0x14);set_desktop_region(hwnd);apply_fullscreen_layer(hwnd);InvalidateRect(hwnd,null(),0);}} unsafe fn apply_fullscreen_layer(hwnd:H){if STATE.with(|s|s.borrow().desktop){if smooth_mode::auto(){SetWindowPos(hwnd,-2,0,0,0,0,0x13);SetWindowPos(hwnd,1,0,0,0,0,0x13);}else{SetWindowPos(hwnd,-1,0,0,0,0,0x13);}}} unsafe fn toggle_desktop(hwnd:H){
 let (desktop,r)=STATE.with(|c|{let mut s=c.borrow_mut();if !s.desktop{GetWindowRect(hwnd,&mut s.desktop_restore);}s.desktop=!s.desktop;(s.desktop,s.desktop_restore)});
 if desktop{let ex=GetWindowLongPtrW(hwnd,-20);SetWindowLongPtrW(hwnd,-20,(ex&!0x40000)|0x80000|0x80);SetWindowRgn(hwnd,0,0);let mut area=Rect::default();if SystemParametersInfoW(0x30,0,&mut area as *mut _ as *mut c_void,0)==0{return;}SetWindowPos(hwnd,if smooth_mode::auto(){1}else{-1},area.left,area.top,area.right-area.left,area.bottom-area.top,0x10);set_desktop_region(hwnd);}
 else{SetWindowRgn(hwnd,0,1);let ex=GetWindowLongPtrW(hwnd,-20);SetWindowLongPtrW(hwnd,-20,(ex&!0x80080)|0x40000);SetWindowPos(hwnd,0,r.left,r.top,r.right-r.left,r.bottom-r.top,0x10);}
 InvalidateRect(hwnd,null(),0);
}

unsafe extern "system" fn wndproc(hwnd:H,msg:U,w:usize,l:L)->L{
 if tray::is_created_message(msg){tray::refresh_icon();return 0;}
 match msg {
 WM_CREATE=>{SetTimer(hwnd,1,1000,0);0},
 WM_ERASEBKGND=>1,
 WM_SIZE=>{if STATE.with(|c|c.borrow().desktop){set_desktop_region(hwnd);}InvalidateRect(hwnd,null(),0);0},0x007E|0x02E0=>{refresh_desktop_bounds(hwnd);InvalidateRect(hwnd,null(),0);0},
 WM_PAINT=>{let mut paint:Paint=zeroed();let dc=BeginPaint(hwnd,&mut paint);let mut r=Rect::default();GetClientRect(hwnd,&mut r);let ww=r.right.max(1);let hh=r.bottom.max(1);if STATE.with(|c|c.borrow().desktop){let good=crystal::paint(hwnd,ww,hh);if good{EndPaint(hwnd,&paint);return 0;}}let factor=if STATE.with(|c|c.borrow().desktop)&&ww.saturating_mul(hh)<=3_000_000{2}else{1};let sw=ww*factor;let sh=hh*factor;let mem=CreateCompatibleDC(dc);let bmp=CreateCompatibleBitmap(dc,sw,sh);if mem!=0&&bmp!=0{let old=SelectObject(mem,bmp);STATE.with(|c|{let mut s=c.borrow_mut();render(mem,sw,sh,&mut s);if factor==2{for hit in &mut s.hit{hit.rect.left/=2;hit.rect.top/=2;hit.rect.right/=2;hit.rect.bottom/=2;}}});if factor==2{SetStretchBltMode(dc,4);SetBrushOrgEx(dc,0,0,null_mut());StretchBlt(dc,0,0,ww,hh,mem,0,0,sw,sh,0x00CC0020);}else{BitBlt(dc,0,0,ww,hh,mem,0,0,0x00CC0020);}SelectObject(mem,old);DeleteObject(bmp);DeleteDC(mem);}else{if bmp!=0{DeleteObject(bmp);}if mem!=0{DeleteDC(mem);}STATE.with(|c|render(dc,ww,hh,&mut c.borrow_mut()));}EndPaint(hwnd,&paint);0},
 0x800C=>{if w!=0{discord_notice::close();launcher::close();gpu_anim::stop();ShowWindow(hwnd,0);}else{ShowWindow(hwnd,4);apply_fullscreen_layer(hwnd);InvalidateRect(hwnd,null(),0);}0},0x800D=>{apply_fullscreen_layer(hwnd);0},0x800F=>{refresh_desktop_bounds(hwnd);launcher::redraw();0},0x8010=>{discord_notice::close();launcher::redraw();0},0x800E=>{if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){STATE.with(|s|s.borrow_mut().auto_immersive=w!=0);smooth_mode::set_auto(w!=0);}0},0x800A=>{discord_notice::show_pending(hwnd);0},0x800B=>{if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){discord_notice::preview();}0},0x8009=>{launcher::open(true);0},0x312=>{if w==1{tray::menu();}else if w==2{smooth_mode::toggle_manual();}0},tray::MESSAGE=>{if smooth_mode::enabled()&&l as U==0x202{desktop_icons::toggle();}else if l as U==0x205||(!smooth_mode::enabled()&&(l as U==0x203||l as U==0x202)){tray::menu();}0},0x8003=>{if STATE.with(|c|{let s=c.borrow();s.control_anim>=0.84&&s.control_tab==0}){InvalidateRect(hwnd,null(),0);}0},WM_TIMER=>{if w==6{KillTimer(hwnd,6);let tab=STATE.with(|s|{let s=s.borrow();if s.hover_open&&!s.control{s.hover_top}else{None}});if let Some(i)=tab{execute(hwnd,Action::Tab(i));}return 0;}if w==7{KillTimer(hwnd,7);let close=STATE.with(|s|{let s=s.borrow();s.hover_open&&s.control&&!s.editing});if close{STATE.with(|s|{let mut s=s.borrow_mut();s.control_anim=current_motion(&s);s.control=false;s.control_start=Some((std::time::Instant::now(),s.control_anim));});begin_control_motion(hwnd);set_desktop_region(hwnd);InvalidateRect(hwnd,null(),0);}return 0;}if w==5{let done=STATE.with(|c|{let mut s=c.borrow_mut();s.top_hover_strength=(s.top_hover_strength+0.16).min(1.);s.top_hover_strength>=1.||s.hover_top.is_none()});InvalidateRect(hwnd,null(),0);if done{KillTimer(hwnd,5);}return 0;}if w==4{KillTimer(hwnd,4);tray::refresh_icon();return 0;}if w==3{if gpu_anim::active(){let done=STATE.with(|c|{let mut s=c.borrow_mut();if s.control_start.map(|x|x.0.elapsed().as_millis()>=250).unwrap_or(true){s.control_anim=if s.control{1.}else{0.};s.control_start=None;true}else{false}});if done{KillTimer(hwnd,3);gpu_anim::finish();InvalidateRect(hwnd,null(),0);UpdateWindow(hwnd);gpu_anim::stop();}return 0;}let done=STATE.with(|c|{let mut s=c.borrow_mut();if let Some((t,from))=s.control_start{let x=(t.elapsed().as_secs_f32()/0.25).clamp(0.,1.);let eased=x*x*(3.-2.*x);let target=if s.control{1.}else{0.};s.control_anim=from+(target-from)*eased;if x>=1.{s.control_start=None;s.control_anim=target;true}else{false}}else{true}});if done{KillTimer(hwnd,3);}InvalidateRect(hwnd,null(),0);return 0;}if w==2{let done=STATE.with(|c|{let mut s=c.borrow_mut();s.hover_scale=(s.hover_scale+0.20).min(1.);s.hover_scale>=1.});InvalidateRect(hwnd,null(),0);if done{KillTimer(hwnd,2);}return 0;}let mut rect=Rect::default();GetClientRect(hwnd,&mut rect);let themed=STATE.with(|c|{let s=c.borrow();(s.theme,s.desktop)});let wallpaper_change=themed.1&&glass::refresh(rect.right,rect.bottom,themed.0,false);let palette_change=if themed.1&&STATE.with(|s|s.borrow().auto_theme){if let Some(best)=glass::recommended_theme(){STATE.with(|s|{let mut s=s.borrow_mut();if s.theme!=best{s.theme=best;s.save();true}else{false}})}else{false}}else{false};if themed.1{smooth_mode::publish_palette(STATE.with(|s|THEMES[s.borrow().theme].accent));}let audio_changed=STATE.with(|c|{let s=c.borrow();s.control&&s.control_anim>=0.84&&s.control_tab==2})&&audio::refresh();let redraw=STATE.with(|c|{let mut s=c.borrow_mut();let mut t=SysTime::default();GetLocalTime(&mut t);let mut focus=false;if let Some(end)=s.focus_end{focus=true;if end<=std::time::Instant::now(){s.focus_end=None;s.status="Focus session finished".into();}}let rev=media::revision();let mc=rev!=s.last_media;s.last_media=rev;let dr=discord::revision();let dc=dr!=s.last_discord;s.last_discord=dr;let minute_changed=t.minute!=s.last_minute;s.last_minute=t.minute;let open=s.control&&s.control_anim>=0.84;minute_changed&&(s.clock_position!=2||s.show_right||!dockbar::enabled())||focus&&(s.show_right||open&&s.control_tab==3)||mc&&(s.music_position!=2||open&&s.control_tab==1)||dc&&open&&s.control_tab==0||wallpaper_change||palette_change||audio_changed||(open&&s.control_tab==0&&discord::info().connected)});if redraw{InvalidateRect(hwnd,null(),0);}gpu_anim::trim_idle();0},0x200=>{let x=(l as i16)as i32;let y=((l>>16)as i16)as i32;let top=STATE.with(|c|c.borrow().hit.iter().rev().find(|h|x>=h.rect.left&&x<h.rect.right&&y>=h.rect.top&&y<h.rect.bottom).and_then(|h|if let Action::Tab(i)=h.action{Some(i)}else{None}));let top_changed=STATE.with(|c|{let mut s=c.borrow_mut();if s.hover_top!=top{s.hover_top=top;s.top_hover_strength=0.;true}else{false}});if top_changed{if top.is_some(){SetTimer(hwnd,5,16,0);if STATE.with(|s|s.borrow().hover_open&&!s.borrow().control){SetTimer(hwnd,6,180,0);}}else{KillTimer(hwnd,5);KillTimer(hwnd,6);}InvalidateRect(hwnd,null(),0);}if top.is_some()&&!gpu_anim::active(){gpu_anim::warm_on_hover(hwnd);}if STATE.with(|s|s.borrow().hover_open&&s.borrow().control){let mut rr=Rect::default();GetClientRect(hwnd,&mut rr);let island=desklook::rects(rr.right,rr.bottom,STATE.with(|s|s.borrow().control_anim))[9];if x>=island.left&&x<island.right&&y>=island.top&&y<island.bottom{KillTimer(hwnd,7);}else{SetTimer(hwnd,7,350,0);}}let changed=STATE.with(|c|{let mut s=c.borrow_mut();let a=s.hit.iter().rev().find(|h|x>=h.rect.left&&x<h.rect.right&&y>=h.rect.top&&y<h.rect.bottom).and_then(|h|if let Action::DockApp(i)=h.action{Some(i)}else{None});if a!=s.hover_dock{s.hover_dock=a;s.hover_scale=0.;true}else{false}});let mut tm=MouseTrack{size:std::mem::size_of::<MouseTrack>()as U,flags:2,hwnd,hover:0};TrackMouseEvent(&mut tm);if changed{SetTimer(hwnd,2,18,0);InvalidateRect(hwnd,null(),0);}0},0x2A3=>{STATE.with(|c|{let mut s=c.borrow_mut();s.hover_dock=None;s.hover_scale=0.;s.hover_top=None;s.top_hover_strength=0.;});KillTimer(hwnd,2);KillTimer(hwnd,5);KillTimer(hwnd,6);if STATE.with(|s|s.borrow().hover_open&&s.borrow().control){SetTimer(hwnd,7,350,0);}InvalidateRect(hwnd,null(),0);0},0x001A=>{refresh_desktop_bounds(hwnd);let mut r=Rect::default();GetClientRect(hwnd,&mut r);let theme=STATE.with(|c|c.borrow().theme);if glass::refresh(r.right,r.bottom,theme,true){InvalidateRect(hwnd,null(),0);}0},WM_LBUTTONDOWN=>{let x=(l as i16) as i32;let y=((l>>16) as i16) as i32;let act=STATE.with(|c|c.borrow().hit.iter().rev().find(|h|x>=h.rect.left&&x<h.rect.right&&y>=h.rect.top&&y<h.rect.bottom).map(|h|h.action));if let Some(a)=act{execute(hwnd,a)}else if y<48&&!STATE.with(|c|c.borrow().desktop){ReleaseCapture();SendMessageW(hwnd,WM_NCLBUTTONDOWN,2,0);}else{STATE.with(|c|c.borrow_mut().editing=false);InvalidateRect(hwnd,null(),0);}0},
 WM_CHAR=>{let redraw=STATE.with(|c|{let mut s=c.borrow_mut();if !s.editing{return false;}match w as u32{13=>{s.add();},8=>{s.edit.pop();},27=>{s.editing=false;},n=>{if let Some(ch)=char::from_u32(n){if !ch.is_control()&&s.edit.chars().count()<75{s.edit.push(ch);}}}}true});if redraw{InvalidateRect(hwnd,null(),0);}0},
 WM_KEYDOWN=>{if w==0x1B{let editing=STATE.with(|c|c.borrow().editing);if !editing{let was=STATE.with(|c|{let mut s=c.borrow_mut();let was=s.control;s.control_anim=current_motion(&s);s.control=false;if was{s.control_start=Some((std::time::Instant::now(),s.control_anim));}was});if was{begin_control_motion(hwnd);set_desktop_region(hwnd);InvalidateRect(hwnd,null(),0);}else{if !STATE.with(|s|s.borrow().desktop){ShowWindow(hwnd,6);}}}}0},
 WM_DESTROY=>{discord_notice::close();launcher::close();tray::stop();dockbar::stop();KillTimer(hwnd,1);STATE.with(|c|c.borrow_mut().save());PostQuitMessage(0);0},_=>DefWindowProcW(hwnd,msg,w,l)
 }
}
pub fn run_widget_loop(){if std::env::args().any(|a|a=="--wallpaper-source-test"){if !glass::wallpaper_source_test(){std::process::exit(1)}return;}if std::env::args().any(|a|a=="--clock-styles-test"){unsafe{let com=CoInitializeEx(null_mut(),2)>=0;let ok=crystal::clock_styles_test();if com{CoUninitialize();}if !ok{std::process::exit(1);}}return;}if std::env::args().any(|a|a=="--display-layout-test"){if !desklook::display_layout_test(){std::process::exit(1)}return;}if std::env::args().any(|a|a=="--toggle-desktop-icons"){unsafe{desktop_icons::toggle();}return;}if std::env::args().any(|a|a=="--audio-read-test"){unsafe{let com=CoInitializeEx(null_mut(),2)>=0;audio::refresh();let ok=audio::state().is_some();let _=fs::write("audio-read-test.txt",format!("{} default_output_available={}",if ok{"PASS"}else{"UNAVAILABLE"},ok));if com{CoUninitialize();}}return;}let args:Vec<String>=std::env::args().collect();if args.get(1).map(|s|s.as_str())==Some("--taskbar-guard"){if let Some(pid)=args.get(2).and_then(|s|s.parse::<u32>().ok()){unsafe{taskbar_guard::run(pid)}}return;}if args.get(1).map(|s|s.as_str())==Some("--restore-taskbar"){unsafe{tray::emergency_restore();}return;}if args.get(1).map(|s|s.as_str())==Some("--taskbar-status"){unsafe{let _=fs::write("taskbar-status.txt",tray::taskbar_status());}return;}if std::env::args().any(|a|a=="--dock-reorder-test"){if !dockbar::reorder_test(){std::process::exit(1)}return;}if std::env::args().any(|a|a=="--launcher-selftest"){unsafe{let com=CoInitializeEx(null_mut(),2)>=0;let ok=launcher::selftest();if com{CoUninitialize();}if !ok{std::process::exit(1);}}return;}if std::env::args().any(|a|a=="--idle-paint-bench"){unsafe{let com=CoInitializeEx(null_mut(),2)>=0;let instance=GetModuleHandleW(null());let class=wide("DotaDeskIdleBench");let wc=WndClass{style:0,proc:Some(wndproc),cls:0,wnd:0,instance,icon:0,cursor:0,background:0,menu:null(),name:class.as_ptr()};RegisterClassW(&wc);let hwnd=CreateWindowExW(0x80080,class.as_ptr(),wide("Dota Desk offscreen benchmark").as_ptr(),0x80000000,-2400,-1200,1920,1032,0,0,instance,null_mut());let ok=hwnd!=0&&crystal::steady_bench(hwnd);if hwnd!=0{DestroyWindow(hwnd);}if com{CoUninitialize();}if !ok{std::process::exit(1);}}return;}if std::env::args().any(|a|a=="--mask-bench"){if !crystal::mask_bench(){std::process::exit(1)}return;}if std::env::args().any(|a|a=="--blur-bench"){if !glass::blur_bench(){std::process::exit(1)}return;}if std::env::args().any(|a|a=="--desktop-icons-selftest"){unsafe{let orig=desktop_icons::hidden();let first=desktop_icons::set_hidden(!orig);let second=desktop_icons::set_hidden(orig);let _=fs::write("desktop-icons-test.txt",format!("{} original_hidden={} toggled={} restored={}",if first&&second{"PASS"}else{"FAIL"},orig,first,second));if !first||!second{std::process::exit(1);}}return;}if std::env::args().any(|a|a=="--theme-selftest"){unsafe{let com=CoInitializeEx(null_mut(),2)>=0;media::init();std::thread::sleep(std::time::Duration::from_secs(1));let ok=crystal::theme_selftest();if com{CoUninitialize();}if !ok{std::process::exit(1);}}return;} if std::env::args().any(|a|a=="--gpu-motion-test"||a=="--gpu-reversal-test"){unsafe{let com=CoInitializeEx(null_mut(),2)>=0;let ok=gpu_motion_test();let _=std::fs::write(if std::env::args().any(|a|a=="--gpu-reversal-test"){"gpu-reversal-test.txt"}else{"gpu-motion-test.txt"},if ok{"PASS - motion committed"}else{"FAIL"});if !ok{std::process::exit(1);}if com{CoUninitialize();}}return;} if std::env::args().any(|a|a=="--gpu-probe"){unsafe{let com=CoInitializeEx(null_mut(),2)>=0; let result=gpu_anim::probe().map(|_| "HARDWARE COMPOSITION READY".to_string()).unwrap_or_else(|e|format!("{}",e));let _=std::fs::write("gpu-probe.txt",result);if com{CoUninitialize();}}return;} if std::env::args().any(|a|a=="--animation-bench"){unsafe{crystal::animation_bench();}return;} if std::env::args().any(|a|a=="--vault-selftest"){let _=std::fs::write("vault-selftest.txt",if discord::vault_selftest(){"PASS"}else{"FAIL"});return;} if std::env::args().any(|a|a=="--vault-status"){let _=std::fs::write("vault-status.txt",if discord::has_saved_link(){"SAVED"}else{"NOT SAVED"});return;} if std::env::args().any(|a|a=="--voice-design-preview"){unsafe{crystal::voice_preview();}return;} if std::env::args().any(|a|a=="--discord-probe"){let result=discord::probe().map(|_|"READY".to_string()).unwrap_or_else(|e|e);let _=std::fs::write("discord-rust-probe.txt",result);return;}unsafe {
 let singleton=CreateMutexW(null_mut(),0,wide("Local\\DotaDesk.Native.Theme").as_ptr());if singleton==0||GetLastError()==183{if singleton!=0{CloseHandle(singleton);}return}SetProcessDPIAware();let com=CoInitializeEx(null_mut(),2)>=0;media::init();let instance=GetModuleHandleW(null());let class=wide("DotaDeskNativeWindow");let title=wide("Dota Desk — Local Desktop Studio");
 let wc=WndClass{style:3,proc:Some(wndproc),cls:0,wnd:0,instance,icon:0,cursor:LoadCursorW(0,32512usize as *const u16),background:0,menu:null(),name:class.as_ptr()};if RegisterClassW(&wc)==0{return;}
 let sw=GetSystemMetrics(0);let sh=GetSystemMetrics(1);let w=(sw-100).min(1280).max(760);let h=(sh-100).min(800).max(540);
 let hwnd=CreateWindowExW(0x00040000,class.as_ptr(),title.as_ptr(),0x80000000,(sw-w)/2,(sh-h)/2,w,h,0,0,instance,null_mut());if hwnd==0{return;}toggle_desktop(hwnd);ShowWindow(hwnd,4);SetWindowPos(hwnd,1,0,0,0,0,0x13);UpdateWindow(hwnd);if smooth_mode::enabled(){tray::start(hwnd);smooth_mode::start(false);SetTimer(hwnd,4,1700,0);InvalidateRect(hwnd,null(),0);UpdateWindow(hwnd);}else if dockbar::start(){tray::start(hwnd);tray::apply_requested();InvalidateRect(hwnd,null(),0);UpdateWindow(hwnd);}smooth_mode::bind(hwnd);smooth_mode::set_auto(STATE.with(|s|s.borrow().auto_immersive));discord::bind_window(hwnd);discord_notice::bind(hwnd);discord::start_auto();let mut msg:Msg=zeroed();while GetMessageW(&mut msg,0,0,0)>0{TranslateMessage(&msg);DispatchMessageW(&msg);}if com{CoUninitialize();}CloseHandle(singleton);
}}





















fn current_motion(s:&State)->f32{if let Some((t,from))=s.control_start{let x=(t.elapsed().as_secs_f32()/0.25).clamp(0.,1.);let eased=x*x*(3.-2.*x);let target=if s.control{1.}else{0.};from+(target-from)*eased}else{s.control_anim}}
unsafe fn begin_control_motion(hwnd:H){
 let use_gpu=STATE.with(|c|c.borrow().desktop)&&gpu_anim::start(hwnd);if !use_gpu&&gpu_anim::active(){gpu_anim::stop();}
 if use_gpu{STATE.with(|c|{let mut s=c.borrow_mut();s.control_start=Some((std::time::Instant::now(),s.control_anim));});}
 KillTimer(hwnd,3);SetTimer(hwnd,3,if use_gpu{250}else{10},0);
}
unsafe fn gpu_motion_test()->bool{
 let instance=GetModuleHandleW(null());let class=wide("DotaDeskMotionTestRoot");let wc=WndClass{style:0,proc:Some(wndproc),cls:0,wnd:0,instance,icon:0,cursor:0,background:0,menu:null(),name:class.as_ptr()};RegisterClassW(&wc);let title=wide("Dota Desk GPU offscreen test");
 let hwnd=CreateWindowExW(0x80080,class.as_ptr(),title.as_ptr(),0x80000000,-2400,-1200,1920,1032,0,0,instance,null_mut());if hwnd==0{return false}
 discord::preview();STATE.with(|c|{let mut s=c.borrow_mut();s.desktop=true;s.control=false;s.control_anim=0.;});if !crystal::paint(hwnd,1920,1032){DestroyWindow(hwnd);return false}
 STATE.with(|c|{let mut s=c.borrow_mut();s.control=true;s.control_start=Some((std::time::Instant::now(),0.));});let open=gpu_anim::start(hwnd);if std::env::args().any(|x|x=="--gpu-reversal-test"){std::thread::sleep(std::time::Duration::from_millis(90));STATE.with(|c|{let mut s=c.borrow_mut();s.control_anim=current_motion(&s);s.control=false;s.control_start=Some((std::time::Instant::now(),s.control_anim));});let reverse=gpu_anim::start(hwnd);std::thread::sleep(std::time::Duration::from_millis(265));gpu_anim::finish();STATE.with(|c|{let mut s=c.borrow_mut();s.control_anim=0.;s.control_start=None;});let painted=crystal::paint(hwnd,1920,1032);gpu_anim::stop();DestroyWindow(hwnd);return open&&reverse&&painted}std::thread::sleep(std::time::Duration::from_millis(265));gpu_anim::finish();STATE.with(|c|c.borrow_mut().control_anim=1.);crystal::paint(hwnd,1920,1032);gpu_anim::stop();
 STATE.with(|c|c.borrow_mut().control=false);let close=gpu_anim::start(hwnd);std::thread::sleep(std::time::Duration::from_millis(265));gpu_anim::finish();STATE.with(|c|c.borrow_mut().control_anim=0.);crystal::paint(hwnd,1920,1032);gpu_anim::stop();DestroyWindow(hwnd);open&&close
}

pub fn launch_embedded(show:fn(),quit:fn(),refresh:fn(),dock:fn(),notice:fn(),integrated:fn(),displayed:fn()){smooth_mode::install(show,quit,refresh,dock,notice,integrated,displayed);let _=std::thread::Builder::new().name("dota-widgets".into()).spawn(run_widget_loop);}
pub fn toggle_desktop_icons(){unsafe{desktop_icons::toggle();}}
pub fn show_widget_settings(){tray::request_settings();}
pub fn show_windows_notice(app:String,title:String,body:String,face:Option<String>,discord:bool,seconds:u32){discord_notice::enqueue(app,title,body,face,discord,seconds)}
pub fn discord_notice_status(allowed:bool){discord_notice::status(allowed)}
pub fn set_shell_options(dock:bool,notice:bool,integrated:bool){smooth_mode::set_shell_options(dock,notice,integrated)}
pub fn sync_immersive(fullscreen:bool)->bool{smooth_mode::sync_immersive(fullscreen)} pub fn take_theme_palette()->Option<u32>{smooth_mode::take_palette()} pub fn fullscreen_overlay()->bool{!smooth_mode::auto()} pub fn immersed_now()->bool{smooth_mode::immersed()} pub fn manual_immersive()->bool{smooth_mode::manual()} pub fn notifications_ready()->bool{smooth_mode::notifications_ready()}

#[cfg(test)]
mod task_delete_tests {
 use super::*;
 #[test]
 fn removes_exact_task_retains_order_and_persists(){
  let dir=std::env::temp_dir().join(format!("dota-task-test-{}",std::process::id()));
  fs::create_dir_all(&dir).unwrap();
  fs::write(dir.join("tasks.txt"),"0\tOne\n1\tTwo\n0\tThree\n0\tFour\n1\tFive\n").unwrap();
  let mut s=State::load_from(dir.clone());
  s.task_page=1;
  s.hit.push(Hit{rect:rr(0,0,10,10),action:Action::Remove(4)});
  s.hit.push(Hit{rect:rr(0,0,10,10),action:Action::Toggle(3)});
  s.remove_task(4);assert_eq!(s.task_page,0);assert!(s.hit.is_empty());
  s.remove_task(1);s.remove_task(999);
  let mut reload=State::load_from(dir.clone());
  assert_eq!(reload.todos.iter().map(|t|(&*t.text,t.done)).collect::<Vec<_>>(),vec![("One",false),("Three",false),("Four",false)]);
  while !reload.todos.is_empty(){reload.remove_task(0);}
  assert!(State::load_from(dir.clone()).todos.is_empty());
  reload.edit="After empty".into();reload.add();assert_eq!(State::load_from(dir.clone()).todos[0].text,"After empty");
  for f in ["tasks.txt","theme.txt","desktop-options.txt","habits.txt"]{let _=fs::remove_file(dir.join(f));}
  let _=fs::remove_dir(dir);
 }
}