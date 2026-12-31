
use super::*;
use std::os::windows::process::CommandExt;
use std::process::Child;
#[link(name="kernel32")]extern "system"{fn OpenProcess(access:U,inherit:i32,pid:U)->H;fn WaitForSingleObject(h:H,ms:U)->U;fn GetCurrentProcessId()->U;}
thread_local!{static CHILD:RefCell<Option<Child>>=const{RefCell::new(None)};}
fn dir()->Option<PathBuf>{std::env::current_exe().ok()?.parent().map(|p|p.to_owned())}
fn ready_file(d:&std::path::Path,pid:u32)->PathBuf{d.join(format!("taskbar-guard-ready-{}.txt",pid))}
pub(super) fn owner_file(d:&std::path::Path)->PathBuf{d.join("taskbar-owner.txt")}
pub(super) fn parent_pid()->u32{unsafe{GetCurrentProcessId()}}
pub(super) fn protected()->bool{
 let Some(d)=dir()else{return false};let pid=parent_pid();let ready=ready_file(&d,pid);
 CHILD.with(|c|{let mut c=c.borrow_mut();if let Some(child)=c.as_mut(){if matches!(child.try_wait(),Ok(None))&&ready.is_file(){return true}}
 let _=fs::remove_file(&ready);let Ok(exe)=std::env::current_exe()else{return false};
 let Ok(child)=std::process::Command::new(exe).arg("--taskbar-guard").arg(pid.to_string()).creation_flags(0x08000000).spawn()else{return false};*c=Some(child);
 for _ in 0..40{if ready.is_file(){return true}if c.as_mut().and_then(|x|x.try_wait().ok()).flatten().is_some(){break}std::thread::sleep(std::time::Duration::from_millis(10));}false})
}
pub(super) fn alive()->bool{CHILD.with(|c|c.borrow_mut().as_mut().map(|x|matches!(x.try_wait(),Ok(None))).unwrap_or(false))}
pub(super) unsafe fn run(pid:u32){
 let Some(d)=dir()else{return};if pid==0||pid==parent_pid(){return}
 let h=OpenProcess(0x00100000,0,pid);if h==0{return}
 let ready=ready_file(&d,pid);if fs::write(&ready,"ready").is_err(){CloseHandle(h);return}
 WaitForSingleObject(h,0xffffffff);CloseHandle(h);let _=fs::remove_file(ready);
 let owner=owner_file(&d);if fs::read_to_string(&owner).ok().and_then(|x|x.trim().parse::<u32>().ok())!=Some(pid){return}
 // Only restore the saved native taskbar state. No app restarts.
 let _=tray::restore_saved(&d);
}
