use super::*;
use std::sync::atomic::{AtomicIsize,Ordering};
static BAR:AtomicIsize=AtomicIsize::new(0);
static FOCUS_HOOK:AtomicIsize=AtomicIsize::new(0);static WINDOW_HOOK:AtomicIsize=AtomicIsize::new(0);
#[link(name="user32")]extern "system"{fn SetWinEventHook(min:U,max:U,module:H,callback:Option<unsafe extern "system" fn(H,U,H,i32,i32,U,U)>,pid:U,thread:U,flags:U)->H;fn UnhookWinEvent(h:H)->i32;fn PostMessageW(h:H,msg:U,w:usize,l:L)->i32;}
unsafe extern "system" fn window_event(_:H,event:U,window:H,object:i32,child:i32,_:U,_:U){if window==0||object!=0||child!=0{return}let dock=BAR.load(Ordering::Relaxed);if dock!=0{PostMessageW(dock,0x8008,event as usize,0);}}
unsafe fn start_events()->bool{let a=SetWinEventHook(3,3,0,Some(window_event),0,0,2);let b=SetWinEventHook(0x8000,0x8003,0,Some(window_event),0,0,2);FOCUS_HOOK.store(a,Ordering::Relaxed);WINDOW_HOOK.store(b,Ordering::Relaxed);a!=0&&b!=0}
unsafe fn stop_events(){for h in [FOCUS_HOOK.swap(0,Ordering::Relaxed),WINDOW_HOOK.swap(0,Ordering::Relaxed)]{if h!=0{UnhookWinEvent(h);}}}
const CALLBACK:U=0x8006;
#[repr(C)]struct BarData{size:U,hwnd:H,callback:U,edge:U,rect:Rect,param:L}
#[link(name="shell32")]extern "system"{fn SHAppBarMessage(msg:U,data:*mut BarData)->usize;}
#[derive(Clone)]enum Click{Start,Menu,DesktopIcons,TaskView,Quick,Notifications,ShowDesktop,Pinned(String),Task(tasktrack::Task)}

#[derive(Clone)]struct Press{click:Click,rect:Rect,x:i32,y:i32,drag:bool}
#[link(name="user32")]extern "system"{fn SetCapture(h:H)->H;}
#[link(name="shell32")]extern "system"{fn DragAcceptFiles(h:H,accept:i32);fn DragQueryFileW(drop:H,i:U,file:*mut u16,cch:U)->U;fn DragQueryPoint(drop:H,p:*mut Point)->i32;fn DragFinish(drop:H);}
fn draggable(c:&Click)->bool{matches!(c,Click::Pinned(_)|Click::Task(_))}
fn item_for(c:&Click)->Option<String>{match c{Click::Pinned(p)=>Some(p.clone()),Click::Task(t)=>Some(t.pinned.map(|i|format!("#{}",i)).unwrap_or_else(||t.path.clone())),_=>None}}
fn reorder(v:&mut Vec<String>,item:String,target:Option<(&str,bool)>)->bool{
 if target.map(|(p,_)|p.eq_ignore_ascii_case(&item)).unwrap_or(false){return false}
 if !v.iter().any(|x|x.eq_ignore_ascii_case(&item))&&v.len()>=24{return false}v.retain(|x|!x.eq_ignore_ascii_case(&item));
 let index=target.and_then(|(p,after)|v.iter().position(|x|x.eq_ignore_ascii_case(p)).map(|i|i+usize::from(after))).unwrap_or(v.len());v.insert(index.min(v.len()),item);true
}
unsafe fn drag_pin(hwnd:H,item:String,x:i32,y:i32){
 if !(builtin(&item).is_some()||valid_exe(&item)&&std::path::Path::new(&item).is_file()){return}
 let (within,target)=STATE_BAR.with(|s|{let s=s.borrow();let within=y>=0&&y<s.rect.bottom-s.rect.top&&s.hits.iter().any(|(r,_)|x>=r.left-8&&x<=r.right+8);let target=s.hits.iter().find_map(|(r,c)|if x>=r.left&&x<r.right{if let Click::Pinned(p)=c{Some((p.clone(),x>(r.left+r.right)/2))}else{None}}else{None});(within,target)});
 if within{let mut v=pins();if reorder(&mut v,item,target.as_ref().map(|(p,a)|(p.as_str(),*a))){write_pins(v);refresh(hwnd,true);}}
}
unsafe fn activate_click(hwnd:H,click:Click){match click{
 Click::Start=>launcher::open(false),Click::TaskView=>launcher::win_key(0x09),Click::Quick=>launcher::win_key(b'A'),Click::Notifications=>launcher::win_key(b'N'),Click::ShowDesktop=>launcher::win_key(b'D'),Click::Menu=>tray::menu(),
 Click::DesktopIcons=>{if !desktop_icons::toggle(){MessageBoxW(hwnd,wide("Windows did not change the desktop icon setting.").as_ptr(),wide("Dota Desk").as_ptr(),0x30);}},
 Click::Pinned(p)=>{activate_pin(hwnd,&p);},Click::Task(t)=>{tasktrack::activate(&t);}
}}
pub(super) fn reorder_test()->bool{let mut v=vec!["#0".into(),"#1".into(),"#2".into()];let a=reorder(&mut v,"#2".into(),Some(("#0",false)))&&v==vec!["#2","#0","#1"];let b=reorder(&mut v,"#3".into(),Some(("#0",true)))&&v==vec!["#2","#0","#3","#1"];let c=!reorder(&mut v,"#0".into(),Some(("#0",true)));let ok=a&&b&&c;let _=fs::write("dock-reorder-test.txt",if ok{"PASS - moving, adding and self-drop"}else{"FAIL"});ok}

struct Bar{registered:bool,positioning:bool,hidden:bool,rect:Rect,hits:Vec<(Rect,Click)>,hover:Option<usize>,progress:f32,last_key:u64,press:Option<Press>}
thread_local!{static STATE_BAR:RefCell<Bar>=const{RefCell::new(Bar{registered:false,positioning:false,hidden:false,rect:Rect{left:0,top:0,right:0,bottom:0},hits:Vec::new(),hover:None,progress:0.,last_key:0,press:None})};}
pub(super) fn registered()->bool{STATE_BAR.with(|s|s.borrow().registered)} pub(super) fn enabled()->bool{smooth_mode::enabled()||BAR.load(Ordering::Relaxed)!=0}
fn data(hwnd:H)->BarData{BarData{size:std::mem::size_of::<BarData>()as U,hwnd,callback:CALLBACK,edge:3,rect:Rect::default(),param:0}}
unsafe fn position(hwnd:H){
 if STATE_BAR.with(|s|{let mut s=s.borrow_mut();if s.positioning{return true}s.positioning=true;false}){return}
 let sw=GetSystemMetrics(0);let sh=GetSystemMetrics(1);let mut d=data(hwnd);d.rect=rr(0,sh-66,sw,66);
 let registered=STATE_BAR.with(|s|s.borrow().registered);
 if registered{SHAppBarMessage(2,&mut d);d.rect.top=d.rect.bottom-66;SHAppBarMessage(3,&mut d);}
 else{let mut area=Rect::default();SystemParametersInfoW(0x30,0,&mut area as *mut _ as *mut c_void,0);d.rect=rr(area.left,area.bottom-66,area.right-area.left,66);}
 STATE_BAR.with(|s|s.borrow_mut().rect=d.rect);SetWindowPos(hwnd,-1,d.rect.left,d.rect.top,d.rect.right-d.rect.left,d.rect.bottom-d.rect.top,0x0010);STATE_BAR.with(|s|s.borrow_mut().positioning=false);InvalidateRect(hwnd,null(),0);
}

fn defaults()->Vec<String>{(0..dockapps::APPS.len()).map(|i|format!("#{}",i)).collect()}
fn builtin(p:&str)->Option<usize>{p.strip_prefix('#')?.parse::<usize>().ok().filter(|i|*i<dockapps::APPS.len())}
fn pin_file()->PathBuf{STATE.with(|s|s.borrow().dir.join("dock-pins.json"))}
thread_local!{static PINS:RefCell<Option<Vec<String>>>=const{RefCell::new(None)};}
fn pins()->Vec<String>{PINS.with(|p|{let mut p=p.borrow_mut();if p.is_none(){*p=Some(fs::read_to_string(pin_file()).ok().and_then(|x|serde_json::from_str::<Vec<String>>(&x).ok()).map(|v|v.into_iter().filter(|x|builtin(x).is_some()||valid_exe(x)).take(24).collect()).unwrap_or_else(defaults));}p.as_ref().unwrap().clone()})}
fn valid_exe(p:&str)->bool{let b=p.as_bytes();if b.len()<3||!b[0].is_ascii_alphabetic()||b[1]!=b':'||!matches!(b[2],b'\\'|b'/'){return false}let path=std::path::Path::new(p);path.is_absolute()&&path.extension().and_then(|x|x.to_str()).map(|x|x.eq_ignore_ascii_case("exe")||x.eq_ignore_ascii_case("lnk")).unwrap_or(false)}
fn write_pins(v:Vec<String>){if let Ok(json)=serde_json::to_string(&v){if fs::write(pin_file(),json).is_ok(){PINS.with(|p|*p.borrow_mut()=Some(v));}}}
fn matches_pin(p:&str,t:&tasktrack::Task)->bool{if let Some(i)=builtin(p){t.pinned==Some(i)}else{p.eq_ignore_ascii_case(&t.path)}}
pub(super) fn pinned_items()->Vec<String>{pins()}
pub(super) fn is_pinned(p:&str)->bool{pins().iter().any(|v|v.eq_ignore_ascii_case(p))}
pub(super) unsafe fn set_pin(p:&str,wanted:bool)->bool{let mut v=pins();if wanted{if is_pinned(p){return true}if v.len()>=24||!(builtin(p).is_some()||valid_exe(p)&&std::path::Path::new(p).is_file()){return false}v.push(p.to_owned());}else{v.retain(|x|!x.eq_ignore_ascii_case(p));}write_pins(v);redraw();is_pinned(p)==wanted}
pub(super) unsafe fn redraw(){let hwnd=BAR.load(Ordering::Relaxed);if hwnd!=0{refresh(hwnd,true);}}
pub(super) unsafe fn activate_pin(hwnd:H,p:&str)->bool{if let Some(t)=tasktrack::tasks().into_iter().find(|t|matches_pin(p,t)){tasktrack::activate(&t)}else if let Some(i)=builtin(p){dockapps::launch(hwnd,i)}else if valid_exe(p)&&std::path::Path::new(p).is_file(){open_fixed(hwnd,p)}else{false}}
fn label(p:&str)->String{builtin(p).map(|i|dockapps::APPS[i].label.to_owned()).unwrap_or_else(||std::path::Path::new(p).file_stem().and_then(|x|x.to_str()).unwrap_or("App").to_string())}
#[link(name="user32")]extern "system"{fn CreatePopupMenu()->H;fn AppendMenuW(m:H,flags:U,id:usize,s:*const u16)->i32;fn TrackPopupMenu(m:H,flags:U,x:i32,y:i32,res:i32,h:H,r:*const Rect)->i32;fn DestroyMenu(m:H)->i32;fn GetCursorPos(p:*mut Point)->i32;fn SetForegroundWindow(h:H)->i32;}
unsafe fn pin_menu(hwnd:H,click:Click){
 let mut v=pins();let m=CreatePopupMenu();if m==0{return}
 let (item,existing)=match click{Click::Pinned(p)=>(p,true),Click::Task(t)=>(t.pinned.map(|i|format!("#{}",i)).unwrap_or(t.path),false),_=>{DestroyMenu(m);tray::menu();return}};
 let entries=if existing{vec![(1,"Unpin from dock"),(2,"Move left"),(3,"Move right")]}else{vec![(4,"Pin to dock")]};
 for (id,name) in entries{AppendMenuW(m,0,id,wide(name).as_ptr());}let mut pos=Point::default();GetCursorPos(&mut pos);SetForegroundWindow(hwnd);let chosen=TrackPopupMenu(m,0x0100|0x0002,pos.x,pos.y,0,hwnd,null());DestroyMenu(m);
 if let Some(i)=v.iter().position(|p|p.eq_ignore_ascii_case(&item)){match chosen{1=>{v.remove(i);},2 if i>0=>v.swap(i,i-1),3 if i+1<v.len()=>v.swap(i,i+1),_=>return}}else if chosen==4&&v.len()<24&&(builtin(&item).is_some()||valid_exe(&item)){v.push(item);}else{return}
 write_pins(v);refresh(hwnd,true);
}

#[link(name="user32")]extern "system"{fn GetForegroundWindow()->H;fn IsWindowVisible(h:H)->i32;fn GetWindowThreadProcessId(h:H,p:*mut U)->U;fn GetClassNameW(h:H,s:*mut u16,n:i32)->i32;}
#[link(name="kernel32")]extern "system"{fn GetCurrentProcessId()->U;}
unsafe fn external_fullscreen()->bool{
 let h=GetForegroundWindow();if h==0{return false}
 let mut pid=0;GetWindowThreadProcessId(h,&mut pid);if pid==GetCurrentProcessId()||pid==0{return false}
 let mut class=[0u16;128];let n=GetClassNameW(h,class.as_mut_ptr(),128).max(0)as usize;let class=String::from_utf16_lossy(&class[..n]);if matches!(class.as_str(),"Progman"|"WorkerW"|"Shell_TrayWnd"|"Shell_SecondaryTrayWnd"){return false}
 let style=GetWindowLongPtrW(h,-16) as usize;if style&0x00C00000!=0{return false}
 let mut r=Rect::default();GetWindowRect(h,&mut r)!=0&&r.left<=0&&r.top<=0&&r.right>=GetSystemMetrics(0)&&r.bottom>=GetSystemMetrics(1)
}
unsafe fn sync_visibility(hwnd:H){
 let want_hide=external_fullscreen();let changed=STATE_BAR.with(|s|{let mut s=s.borrow_mut();let change=s.hidden!=want_hide;s.hidden=want_hide;change});
 if want_hide {if changed{ShowWindow(hwnd,0);}}else if changed||IsWindowVisible(hwnd)==0{ShowWindow(hwnd,4);SetWindowPos(hwnd,-1,0,0,0,0,0x53);InvalidateRect(hwnd,null(),0);}
 if changed&&std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("dock-visibility.txt",if want_hide{"HIDDEN EXTERNAL FULLSCREEN"}else{"VISIBLE DESKTOP"});}
}
fn contains(r:Rect,x:i32,y:i32)->bool{x>=r.left&&x<r.right&&y>=r.top&&y<r.bottom}
fn key()->u64{use std::hash::{Hash,Hasher};let mut h=std::collections::hash_map::DefaultHasher::new();let mut t=SysTime::default();unsafe{GetLocalTime(&mut t)};t.hour.hash(&mut h);t.minute.hash(&mut h);STATE.with(|s|s.borrow().theme.hash(&mut h));glass::revision().hash(&mut h);pins().hash(&mut h);desktop_icons::hidden().hash(&mut h);for task in tasktrack::tasks(){task.path.hash(&mut h);task.handles.hash(&mut h);tasktrack::active(&task).hash(&mut h);}STATE_BAR.with(|s|{let s=s.borrow();s.hover.hash(&mut h);s.progress.to_bits().hash(&mut h);s.rect.right.hash(&mut h);s.rect.bottom.hash(&mut h);s.rect.top.hash(&mut h);});h.finish()}
pub(super) unsafe fn render(dc:H,screen:Rect,scale:i32,full_w:i32,_full_h:i32){
 let p=|x:i32|x*scale;let theme=STATE.with(|s|s.borrow().theme);let t=THEMES[theme];let base=mix(from_hex(t.top),rgb(15,19,31),0.55);let sub=mix(base,from_hex(t.accent),0.2);let white=rgb(248,250,255);
 let tasks=tasktrack::tasks();let pins=pins();let max_extra=5;let extras=tasks.iter().filter(|t|!pins.iter().any(|p|matches_pin(p,t))).take(max_extra).cloned().collect::<Vec<_>>();
 let bw=full_w;let bh=p(50);let rect=rr(0,0,bw,bh);glass::draw_crop(dc,rect,screen,GetSystemMetrics(0)*scale,GetSystemMetrics(1)*scale,base,p(22));
 let (hover,progress)=STATE_BAR.with(|s|{let s=s.borrow();(s.hover,s.progress)});let mut hits=Vec::new();let start=rr(p(12),p(9),p(34),p(34));oval(dc,start,sub);for j in 0..2{for i in 0..2{fill(dc,rr(start.left+p(8+i*10),start.top+p(8+j*10),p(8),p(8)),white,p(1));}}hits.push((start,Click::Start));
 let view=rr(p(55),p(7),p(38),p(36));let vc=(view.left+view.right)/2;fill(dc,rr(vc-p(10),p(15),p(15),p(13)),mix(base,white,0.46),p(2));fill(dc,rr(vc-p(5),p(11),p(15),p(13)),white,p(2));hits.push((view,Click::TaskView));let mut xpos=p(100);let mut hovered_label=None;
 for item in &pins{if xpos+p(258)>bw{break}let r=rr(xpos,p(4),p(46),p(42));let h=hits.len();let sz=p(32)+(p(6)as f32*if hover==Some(h){progress}else{0.})as i32;
 let running=tasks.iter().find(|t|matches_pin(item,t));let name=label(item);if hover==Some(h){fill(dc,r,mix(base,white,0.13),p(12));hovered_label=Some(name.clone());}if let Some(i)=builtin(item){dockapps::draw(dc,i,r,sz);}else{dockapps::draw_path(dc,item,&name,r,sz);}if let Some(t)=running{let c=if tasktrack::active(t){rgb(165,202,255)}else{rgb(172,179,195)};fill(dc,rr((r.left+r.right)/2-p(6),p(46),p(12),p(2)),c,p(2));}hits.push((r,Click::Pinned(item.clone())));xpos+=p(53);}
 if !extras.is_empty(){fill(dc,rr(xpos,p(10),p(1),p(30)),mix(base,white,0.26),p(1));xpos+=p(12);}
 for task in extras{if xpos+p(258)>bw{break}let r=rr(xpos,p(4),p(46),p(42));let h=hits.len();let sz=p(31)+(p(6)as f32*if hover==Some(h){progress}else{0.})as i32;if hover==Some(h){fill(dc,r,mix(base,white,0.13),p(12));hovered_label=Some(task.label.clone());}dockapps::draw_path(dc,&task.path,&task.label,r,sz);let c=if tasktrack::active(&task){rgb(165,202,255)}else{rgb(172,179,195)};fill(dc,rr((r.left+r.right)/2-p(6),p(46),p(12),p(2)),c,p(2));hits.push((r,Click::Task(task)));xpos+=p(48);}
 let show=rr(bw-p(242),p(10),p(33),p(30));fill(dc,rr(show.left+p(7),show.top+p(4),p(20),p(15)),mix(base,white,0.35),p(3));fill(dc,rr(show.left+p(9),show.top+p(6),p(16),p(11)),base,p(2));fill(dc,rr(show.left+p(12),show.top+p(20),p(10),p(2)),white,p(1));hits.push((show,Click::ShowDesktop));let quick=rr(bw-p(202),p(9),p(36),p(34));let _=vector_text::text(dc,(quick.left+quick.right)/2,quick.top+p(7),"\u{E767}",p(19),400,white,1,"Segoe MDL2 Assets");hits.push((quick,Click::Quick));let icons=rr(bw-p(157),p(9),p(34),p(34));let ix=icons.left+p(8);let iy=icons.top+p(7);let disabled=desktop_icons::hidden();let ic=if disabled{rgb(145,166,188)}else{white};if hover==Some(hits.len()){fill(dc,icons,mix(base,white,0.13),p(9));hovered_label=Some(if disabled{"Show icons"}else{"Hide icons"}.to_string());}for j in 0..2{for i in 0..2{fill(dc,rr(ix+i*p(10),iy+j*p(10),p(7),p(7)),ic,p(1));}}if disabled{poly(dc,&[Point{x:ix-p(2),y:iy+p(17)},Point{x:ix+p(19),y:iy-p(3)},Point{x:ix+p(21),y:iy-p(1)},Point{x:ix,y:iy+p(19)}],rgb(210,225,240));}hits.push((icons,Click::DesktopIcons));let menu=rr(bw-p(118),p(13),p(27),p(25));let cx=(menu.left+menu.right)/2;let yy=menu.top+p(7);poly(dc,&[Point{x:cx-p(5),y:yy+p(5)},Point{x:cx,y:yy},Point{x:cx+p(5),y:yy+p(5)},Point{x:cx+p(3),y:yy+p(7)},Point{x:cx,y:yy+p(4)},Point{x:cx-p(3),y:yy+p(7)}],white);hits.push((menu,Click::Menu));let mut now=SysTime::default();GetLocalTime(&mut now);let clock=rr(bw-p(100),p(4),p(95),p(42));txt(dc,bw-p(15),p(9),&format!("{:02}:{:02}",now.hour,now.minute),p(13),600,white,2);let label=hovered_label.map(|s|trimfit(&s,12)).unwrap_or_else(||format!("{:02}/{:02}/{}",now.day,now.month,now.year));txt(dc,bw-p(15),p(27),&label,p(9),500,rgb(184,205,218),2);hits.push((clock,Click::Notifications));let dragging=STATE_BAR.with(|s|s.borrow().press.as_ref().map(|p|p.drag).unwrap_or(false));if dragging{if let Some(i)=hover{if let Some((r,Click::Pinned(_)))=hits.get(i){fill(dc,rr(r.left-p(3),p(8),p(3),p(34)),rgb(153,214,255),p(2));}}}
 let x=screen.left/scale;let y=screen.top/scale;let bar=STATE_BAR.with(|s|s.borrow().rect);for (r,_) in &mut hits{r.left=r.left/scale+x-bar.left;r.right=r.right/scale+x-bar.left;r.top=r.top/scale+y-bar.top;r.bottom=r.bottom/scale+y-bar.top;}STATE_BAR.with(|s|s.borrow_mut().hits=hits);
}
unsafe fn refresh(hwnd:H,force:bool){let hidden=STATE_BAR.with(|s|s.borrow().hidden);if hidden{return}let changed=tasktrack::refresh();let k=key();let redraw=STATE_BAR.with(|s|{let mut s=s.borrow_mut();if s.last_key!=k||changed||force{s.last_key=k;true}else{false}});if redraw{InvalidateRect(hwnd,null(),0);}}
unsafe extern "system" fn wnd(hwnd:H,msg:U,w:usize,l:L)->L{match msg{
 WM_PAINT=>{let mut p:Paint=zeroed();BeginPaint(hwnd,&mut p);let r=STATE_BAR.with(|s|s.borrow().rect);let pins=pins();let n=tasktrack::tasks().iter().filter(|x|!pins.iter().any(|p|matches_pin(p,x))).count().min(5);let width=(353+pins.len() as i32*53+n as i32*48+if n>0{12}else{0}).min((r.right-r.left-20).max(250));let result=crystal::dock_update(hwnd,r,width);if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("dock-render.txt",format!("visible_render={} size={}x{} apps={}",result,r.right-r.left,r.bottom-r.top,tasktrack::tasks().len()));}EndPaint(hwnd,&p);0},
 WM_ERASEBKGND=>1,0x21=>3,
 0x8008=>{if w==3{sync_visibility(hwnd);}SetTimer(hwnd,4,90,0);0},WM_TIMER=>{if w==1{sync_visibility(hwnd);tray::enforce_native();refresh(hwnd,false)}else if w==4{KillTimer(hwnd,4);sync_visibility(hwnd);tray::enforce_native();refresh(hwnd,false)}else if w==2{let done=STATE_BAR.with(|s|{let mut s=s.borrow_mut();s.progress=(s.progress+0.28).min(1.);s.progress>=1.});InvalidateRect(hwnd,null(),0);if done{KillTimer(hwnd,2);}}0},
 0x200=>{let x=l as i16 as i32;let y=(l>>16)as i16 as i32;let changed=STATE_BAR.with(|s|{let mut s=s.borrow_mut();let a=s.hits.iter().position(|(r,_)|contains(*r,x,y));let mut drag_changed=false;if let Some(p)=s.press.as_mut(){if !p.drag&&draggable(&p.click)&&((x-p.x).abs()>7||(y-p.y).abs()>7){p.drag=true;drag_changed=true;}}if a!=s.hover{s.hover=a;s.progress=0.;true}else{drag_changed}});let mut tm=MouseTrack{size:std::mem::size_of::<MouseTrack>()as U,flags:2,hwnd,hover:0};TrackMouseEvent(&mut tm);if changed{SetTimer(hwnd,2,16,0);InvalidateRect(hwnd,null(),0);}0},
 0x2A3=>{STATE_BAR.with(|s|{let mut s=s.borrow_mut();s.hover=None;s.progress=0.;});KillTimer(hwnd,2);InvalidateRect(hwnd,null(),0);0},
 0x205=>{let x=l as i16 as i32;let y=(l>>16)as i16 as i32;let click=STATE_BAR.with(|s|s.borrow().hits.iter().find(|(r,_)|contains(*r,x,y)).map(|(_,a)|a.clone()));if let Some(c)=click{pin_menu(hwnd,c);}else{tray::menu();}0},WM_LBUTTONDOWN=>{let x=l as i16 as i32;let y=(l>>16)as i16 as i32;let selected=STATE_BAR.with(|s|s.borrow().hits.iter().find(|(r,_)|contains(*r,x,y)).cloned());if let Some((rect,click))=selected{STATE_BAR.with(|s|s.borrow_mut().press=Some(Press{click,rect,x,y,drag:false}));SetCapture(hwnd);}0},0x0202=>{let x=l as i16 as i32;let y=(l>>16)as i16 as i32;let pressed=STATE_BAR.with(|s|s.borrow_mut().press.take());ReleaseCapture();if let Some(p)=pressed{if p.drag{if let Some(item)=item_for(&p.click){drag_pin(hwnd,item,x,y);}}else if contains(p.rect,x,y){activate_click(hwnd,p.click);}}refresh(hwnd,true);0},0x0215=>{STATE_BAR.with(|s|s.borrow_mut().press=None);InvalidateRect(hwnd,null(),0);0},0x0233=>{let drop=w as H;let n=DragQueryFileW(drop,0xffffffff,null_mut(),0).min(8);let mut point=Point::default();DragQueryPoint(drop,&mut point);for i in 0..n{let count=DragQueryFileW(drop,i,null_mut(),0);if count>0&&count<32768{let mut buf=vec![0u16;count as usize+1];let len=DragQueryFileW(drop,i,buf.as_mut_ptr(),buf.len()as U);if len>0{let path=String::from_utf16_lossy(&buf[..len as usize]);if valid_exe(&path)&&std::path::Path::new(&path).is_file(){let mut v=pins();if reorder(&mut v,path,None){write_pins(v);}}}}}DragFinish(drop);refresh(hwnd,true);0},
 CALLBACK=>{if w==1||w==0{position(hwnd);}else if w==2{sync_visibility(hwnd);}0},
 0x7e=>{position(hwnd);0}, WM_DESTROY=>{DragAcceptFiles(hwnd,0);KillTimer(hwnd,1);KillTimer(hwnd,2);KillTimer(hwnd,4);stop_events();if STATE_BAR.with(|s|s.borrow().registered){let mut d=data(hwnd);SHAppBarMessage(1,&mut d);}BAR.store(0,Ordering::Relaxed);0},
 _=>DefWindowProcW(hwnd,msg,w,l)
}}
pub(super) unsafe fn start()->bool{
 let instance=GetModuleHandleW(null());let class=wide("DotaDeskNativeTaskbar");let title=wide("Dota Desk Dock");let wc=WndClass{style:0,proc:Some(wnd),cls:0,wnd:0,instance,icon:0,cursor:LoadCursorW(0,32512usize as *const u16),background:0,menu:null(),name:class.as_ptr()};RegisterClassW(&wc);
 let h=CreateWindowExW(0x08080088,class.as_ptr(),title.as_ptr(),0x80000000,0,0,100,66,0,0,instance,null_mut());if h==0{return false}
 BAR.store(h,Ordering::Relaxed);DragAcceptFiles(h,1);let mut d=data(h);let reg=SHAppBarMessage(0,&mut d)!=0;STATE_BAR.with(|s|s.borrow_mut().registered=reg);position(h);tasktrack::refresh();ShowWindow(h,4);let events=start_events();SetTimer(h,1,if events{2500}else{750},0);UpdateWindow(h);if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("dock-events.txt",format!("event_driven={} safety_poll_ms={}",events,if events{2500}else{750}));}
 if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("dock-status.txt",if reg{"NATIVE APPBAR REGISTERED"}else{"NATIVE DOCK - fallback"});}true
}
pub(super) unsafe fn stop(){let h=BAR.load(Ordering::Relaxed);if h!=0{DestroyWindow(h);}}
