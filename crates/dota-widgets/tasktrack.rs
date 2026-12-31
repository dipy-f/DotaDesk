use super::*;
#[link(name="user32")] extern "system" {
 fn EnumWindows(cb:Option<unsafe extern "system" fn(H,L)->i32>,l:L)->i32;
 fn IsWindowVisible(h:H)->i32;fn IsWindow(h:H)->i32;fn IsIconic(h:H)->i32;
 fn GetWindow(h:H,cmd:U)->H;fn GetWindowThreadProcessId(h:H,p:*mut U)->U;
 fn GetForegroundWindow()->H;fn SetForegroundWindow(h:H)->i32;
 fn GetClassNameW(h:H,s:*mut u16,n:i32)->i32;
}
#[link(name="kernel32")] extern "system" {
 fn OpenProcess(access:U,inherit:i32,pid:U)->H;
 fn QueryFullProcessImageNameW(h:H,flags:U,s:*mut u16,len:*mut U)->i32;
 fn CloseHandle(h:H)->i32;fn GetCurrentProcessId()->U;
}

#[derive(Clone,PartialEq,Eq)]
pub(super) struct Task {pub path:String,pub label:String,pub pinned:Option<usize>,pub handles:Vec<H>}
thread_local! {static TASKS:RefCell<Vec<Task>>=const{RefCell::new(Vec::new())};static ACTIVE:RefCell<H>=const{RefCell::new(0)};}
fn pin(name:&str)->Option<usize>{match name.to_ascii_lowercase().as_str(){"windowsterminal.exe"=>Some(0),"claude.exe"=>Some(1),"ollama app.exe"|"ollama.exe"=>Some(2),"spotify.exe"=>Some(3),"discord.exe"|"discordcanary.exe"|"discordptb.exe"=>Some(4),"steam.exe"=>Some(6),"obs64.exe"|"obs32.exe"=>Some(7),"explorer.exe"=>Some(8),_=>None}}
unsafe fn executable(hwnd:H)->Option<String>{
 let mut pid=0;GetWindowThreadProcessId(hwnd,&mut pid);if pid==0||pid==GetCurrentProcessId(){return None}
 let p=OpenProcess(0x1000,0,pid);if p==0{return None}let mut buf=[0u16;2048];let mut n=buf.len()as U;let ok=QueryFullProcessImageNameW(p,0,buf.as_mut_ptr(),&mut n)!=0;CloseHandle(p);
 if ok&&n>0{Some(String::from_utf16_lossy(&buf[..n as usize]))}else{None}
}
unsafe extern "system" fn collect(h:H,l:L)->i32{
 if IsWindowVisible(h)==0{return 1}
 let ex=GetWindowLongPtrW(h,-20);if ex&0x80!=0||ex&0x08000000!=0{return 1}if GetWindow(h,4)!=0&&ex&0x40000==0{return 1}
 let mut cloaked=0u32;if windows::Win32::Graphics::Dwm::DwmGetWindowAttribute(windows::Win32::Foundation::HWND(h as *mut c_void), windows::Win32::Graphics::Dwm::DWMWA_CLOAKED,&mut cloaked as *mut _ as *mut c_void,4).is_ok()&&cloaked!=0{return 1}
 let mut cls=[0u16;128];let n=GetClassNameW(h,cls.as_mut_ptr(),128).max(0)as usize;let cls=String::from_utf16_lossy(&cls[..n]);if matches!(cls.as_str(),"Progman"|"WorkerW"|"Shell_TrayWnd"|"Shell_SecondaryTrayWnd"|"Windows.UI.Core.CoreWindow"|"ApplicationFrameWindow"|"MultitaskingViewFrame"|"TaskListThumbnailWnd"|"XamlExplorerHostIslandWindow"){return 1}
 let mut r=Rect::default();if GetWindowRect(h,&mut r)==0||((r.right-r.left)<80||(r.bottom-r.top)<60)&&IsIconic(h)==0{return 1}
 let Some(path)=executable(h) else{return 1};
 let file=std::path::Path::new(&path).file_name().and_then(|s|s.to_str()).unwrap_or("").to_string();if file.is_empty(){return 1}
 let pinned=pin(&file);if matches!(file.to_ascii_lowercase().as_str(),"searchhost.exe"|"startmenuexperiencehost.exe"|"shellexperiencehost.exe"|"textinputhost.exe"|"widgets.exe"|"applicationframehost.exe"|"lockapp.exe"){return 1}
 let tasks=&mut *(l as *mut Vec<Task>);if let Some(t)=tasks.iter_mut().find(|t|if pinned.is_some(){t.pinned==pinned}else{t.path.eq_ignore_ascii_case(&path)}){t.handles.push(h);}else{let label=pinned.map(|i|dockapps::APPS[i].label.to_owned()).unwrap_or_else(||file.trim_end_matches(".exe").to_string());tasks.push(Task{path,label,pinned,handles:vec![h]});}1
}
pub(super) unsafe fn refresh()->bool{let mut new=Vec::<Task>::new();EnumWindows(Some(collect),&mut new as *mut _ as L);new.sort_by(|a,b|a.pinned.unwrap_or(usize::MAX).cmp(&b.pinned.unwrap_or(usize::MAX)).then_with(||a.path.to_ascii_lowercase().cmp(&b.path.to_ascii_lowercase())));for t in &mut new{t.handles.sort_unstable();}
 let foreground=GetForegroundWindow();let changed=TASKS.with(|c|{let mut old=c.borrow_mut();if *old!=new{*old=new;true}else{false}});let changed_focus=ACTIVE.with(|c|{let mut old=c.borrow_mut();let changed=*old!=foreground;*old=foreground;changed});changed||changed_focus
}
pub(super) fn tasks()->Vec<Task>{TASKS.with(|c|c.borrow().clone())}
pub(super) fn active(t:&Task)->bool{ACTIVE.with(|a|t.handles.contains(&*a.borrow()))}
pub(super) unsafe fn activate(t:&Task)->bool{let foreground=GetForegroundWindow();let usable=t.handles.iter().copied().filter(|&h|IsWindow(h)!=0).collect::<Vec<_>>();if usable.is_empty(){return false}
 let h=if let Some(i)=usable.iter().position(|&h|h==foreground){if usable.len()==1{ShowWindow(usable[i],6);return true}else{usable[(i+1)%usable.len()]}}else{usable[0]};if IsIconic(h)!=0{ShowWindow(h,9);}else{ShowWindow(h,5);}SetForegroundWindow(h)!=0
}
unsafe fn discord_voice_toggle(h:H,key:u8)->Option<bool>{use windows::{core::{BSTR,VARIANT},Win32::{Foundation::HWND,System::Com::{CoCreateInstance,CLSCTX_INPROC_SERVER},UI::Accessibility::*}};let a:IUIAutomation=CoCreateInstance(&CUIAutomation,None,CLSCTX_INPROC_SERVER).ok()?;let root=a.ElementFromHandle(HWND(h as *mut core::ffi::c_void)).ok()?;let labels=if key==b'M'{["Mute","Unmute"]}else{["Deafen","Undeafen"]};let mut controls:Vec<IUIAutomationTogglePattern>=Vec::new();for name in labels{let condition=a.CreatePropertyCondition(UIA_NamePropertyId,&VARIANT::from(BSTR::from(name))).ok()?;let list=root.FindAll(TreeScope_Descendants,&condition).ok()?;for index in 0..list.Length().ok()?.min(16){let Ok(el)=list.GetElement(index)else{continue};if el.CurrentIsEnabled().map(|b|b.as_bool()).unwrap_or(false)&&el.CurrentControlType().ok()==Some(UIA_ButtonControlTypeId){if let Ok(pattern)=el.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId){controls.push(pattern);}}}}if controls.len()!=1{return None;}Some(controls[0].Toggle().is_ok())}
pub(super) unsafe fn discord_shortcut(key:u8)->bool{if key!=b'M'&&key!=b'D'{return false}refresh();let Some(t)=pinned(4)else{return false};let current=GetForegroundWindow();let usable=t.handles.iter().copied().filter(|&h|IsWindow(h)!=0).collect::<Vec<_>>();let Some(h)=usable.iter().copied().find(|h|*h==current).or_else(||usable.first().copied())else{return false};if let Some(result)=discord_voice_toggle(h,key){return result;}let was_minimized=IsIconic(h)!=0;if current!=h{if was_minimized{ShowWindow(h,9);}else{ShowWindow(h,5);}SetForegroundWindow(h);for _ in 0..8{if GetForegroundWindow()==h{break}std::thread::sleep(std::time::Duration::from_millis(20));}}if GetForegroundWindow()!=h{return false}super::keybd_event(0x11,0,0,0);super::keybd_event(0x10,0,0,0);super::keybd_event(key,0,0,0);super::keybd_event(key,0,2,0);super::keybd_event(0x10,0,2,0);super::keybd_event(0x11,0,2,0);if current!=h{std::thread::sleep(std::time::Duration::from_millis(70));if GetForegroundWindow()==h{if current!=0&&IsWindow(current)!=0&&!was_minimized{SetForegroundWindow(current);}}}true}
pub(super) fn pinned(i:usize)->Option<Task>{TASKS.with(|t|t.borrow().iter().find(|x|x.pinned==Some(i)).cloned())}
