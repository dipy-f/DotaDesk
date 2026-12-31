// Native Explorer desktop icons only. The menu's toggle is forwarded to the
// desktop SHELLDLL_DefView; actual visibility is checked, not just preference.
use super::*;
use windows::Win32::UI::Shell::{SHGetSetSettings,SHELLSTATEA,SSF_HIDEICONS};
const HIDE_BIT:i32=1<<12;
#[link(name="user32")]extern "system"{
 fn FindWindowW(class:*const u16,title:*const u16)->H;
 fn FindWindowExW(parent:H,after:H,class:*const u16,title:*const u16)->H;
 fn IsWindowVisible(h:H)->i32;
 fn SendMessageTimeoutW(h:H,msg:U,w:usize,l:L,flags:U,timeout:U,result:*mut usize)->L;
}
unsafe fn desktop_view()->Option<(H,H)>{
 let prog=FindWindowW(wide("Progman").as_ptr(),null());
 let def=wide("SHELLDLL_DefView");let list=wide("SysListView32");
 let locate=|parent|{if parent==0{return None}let view=FindWindowExW(parent,0,def.as_ptr(),null());if view==0{return None}let icons=FindWindowExW(view,0,list.as_ptr(),null());if icons==0{None}else{Some((view,icons))}};
 if let Some(v)=locate(prog){return Some(v)}
 let worker=wide("WorkerW");let mut after=0;for _ in 0..128{let next=FindWindowExW(0,after,worker.as_ptr(),null());if next==0{break}if let Some(v)=locate(next){return Some(v)}after=next}None
}
fn pref()->bool{unsafe{let mut state=SHELLSTATEA::default();SHGetSetSettings(Some(&mut state),SSF_HIDEICONS,false);state._bitfield1&HIDE_BIT!=0}}
unsafe fn set_pref(hide:bool){let mut state=SHELLSTATEA::default();SHGetSetSettings(Some(&mut state),SSF_HIDEICONS,false);if hide{state._bitfield1|=HIDE_BIT;}else{state._bitfield1&=!HIDE_BIT;}SHGetSetSettings(Some(&mut state),SSF_HIDEICONS,true);}
pub(super) fn hidden()->bool{unsafe{desktop_view().map(|(_,icons)|IsWindowVisible(icons)==0).unwrap_or_else(pref)}}
pub(super) unsafe fn set_hidden(hide:bool)->bool{
 let Some((view,icons))=desktop_view()else{return false};let before=IsWindowVisible(icons)==0;
 if before!=hide{
 // Explorer's desktop View / Show desktop icons command. Only the exact
 // desktop view is targeted; if unavailable, use its known icons child.
 let mut result=0;let _=SendMessageTimeoutW(view,0x0111,0x7402,0,2,300,&mut result);
 if (IsWindowVisible(icons)==0)!=hide{ShowWindow(icons,if hide{0}else{5});}
 }
 if (IsWindowVisible(icons)==0)==hide&&pref()!=hide{set_pref(hide);}
 let after=IsWindowVisible(icons)==0;let ok=after==hide;
 if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("desktop-icons-diagnostic.txt",format!("actual_before={before} requested={hide} actual_after={after} preference={} verified={ok}",pref()));}
 ok
}
pub(super) unsafe fn toggle()->bool{set_hidden(!hidden())}
