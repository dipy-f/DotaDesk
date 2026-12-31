use super::*;
#[repr(C)]struct ShInfo{icon:H,index:i32,attributes:U,display:[u16;260],type_name:[u16;80]}
#[link(name="shell32")]extern "system"{fn SHGetFileInfoW(path:*const u16,attributes:U,info:*mut ShInfo,size:U,flags:U)->usize;fn SHParseDisplayName(path:*const u16,ctx:H,pidl:*mut H,mask:U,attrs:*mut U)->i32;}
#[link(name="ole32")]extern "system"{fn CoTaskMemFree(p:*mut c_void);}
#[link(name="user32")]extern "system"{fn DrawIconEx(dc:H,x:i32,y:i32,icon:H,w:i32,h:i32,step:U,brush:H,flags:U)->i32;fn DestroyIcon(icon:H)->i32;}
pub(super) struct App{pub label:&'static str,pub target:&'static str,pub icon_id:&'static str,pub glyph:&'static str,pub color:U}
pub(super) const APPS:[App;9]=[
App{label:"Terminal",target:"shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App",icon_id:"shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App",glyph:">_",color:0x21252b},
App{label:"Claude",target:"shell:AppsFolder\\AnthropicPBC.Claude_fnn82j28hfe8t!Claude",icon_id:"shell:AppsFolder\\AnthropicPBC.Claude_fnn82j28hfe8t!Claude",glyph:"✳",color:0xc78e73},
App{label:"Ollama",target:"%LOCALAPPDATA%\\Programs\\Ollama\\ollama app.exe",icon_id:"%LOCALAPPDATA%\\Programs\\Ollama\\ollama app.exe",glyph:"O",color:0xf2f0ec},
App{label:"Spotify",target:"spotify:",icon_id:"%APPDATA%\\Spotify\\Spotify.exe",glyph:"♪",color:0x1db954},
App{label:"Discord",target:"discord://",icon_id:"shell:AppsFolder\\com.squirrel.Discord.Discord",glyph:"◉",color:0x5865f2},
App{label:"YouTube",target:"https://www.youtube.com/",icon_id:"",glyph:"▶",color:0xd83842},
App{label:"Steam",target:"shell:AppsFolder\\{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\\Steam\\Steam.exe",icon_id:"shell:AppsFolder\\{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\\Steam\\Steam.exe",glyph:"◈",color:0x304565},
App{label:"OBS Studio",target:"shell:AppsFolder\\{6D809377-6AF0-444B-8957-A3773F02200E}\\obs-studio\\bin\\64bit\\obs64.exe",icon_id:"shell:AppsFolder\\{6D809377-6AF0-444B-8957-A3773F02200E}\\obs-studio\\bin\\64bit\\obs64.exe",glyph:"◉",color:0x202020},
App{label:"Files",target:"shell:AppsFolder\\Microsoft.Windows.Explorer",icon_id:"shell:AppsFolder\\Microsoft.Windows.Explorer",glyph:"▱",color:0xe5ba65}
];
struct Icons([H;9]);impl Drop for Icons{fn drop(&mut self){for &h in &self.0{if h!=0{unsafe{DestroyIcon(h);}}}}}
thread_local!{static ICONS:RefCell<Option<Icons>>=RefCell::new(None);}
fn portable(id:&str)->String{for key in ["LOCALAPPDATA","APPDATA"]{let prefix=format!("%{}%",key);if let Some(rest)=id.strip_prefix(&prefix){if let Some(root)=std::env::var_os(key){return std::path::PathBuf::from(root).join(rest.trim_start_matches(92 as char)).to_string_lossy().into_owned();}}}id.to_owned()}unsafe fn load_icon(id:&str)->H{let resolved=portable(id);let id=resolved.as_str();if id.is_empty(){return 0;}let wide_id=wide(id);let mut info:ShInfo=zeroed();if id.starts_with("shell:"){let mut pidl=0;if SHParseDisplayName(wide_id.as_ptr(),0,&mut pidl,0,null_mut())>=0&&pidl!=0{SHGetFileInfoW(pidl as*const u16,0,&mut info,std::mem::size_of::<ShInfo>()as U,0x100|0x4000|0x8);CoTaskMemFree(pidl as*mut c_void);}}else{SHGetFileInfoW(wide_id.as_ptr(),0,&mut info,std::mem::size_of::<ShInfo>()as U,0x100|0x4000);}if info.icon!=0{if let Ok(list)=windows::Win32::UI::Shell::SHGetImageList::<windows::Win32::UI::Controls::IImageList>(4){if let Ok(icon)=list.GetIcon(info.index,1){if !icon.0.is_null(){DestroyIcon(info.icon);return icon.0 as H;}}}}info.icon}
pub(super) unsafe fn draw(dc:H,i:usize,r:Rect,sz:i32){let app=&APPS[i];let cx=(r.left+r.right)/2;let cy=(r.top+r.bottom)/2;let h=ICONS.with(|c|{let mut v=c.borrow_mut();if v.is_none(){*v=Some(Icons(std::array::from_fn(|i|load_icon(APPS[i].icon_id))));}v.as_ref().unwrap().0[i]});if h!=0{DrawIconEx(dc,cx-sz/2,cy-sz/2,h,sz,sz,0,0,3);}else{oval(dc,rr(cx-sz/2,cy-sz/2,sz,sz),from_hex(app.color));txt(dc,cx,cy-sz/3,app.glyph,(sz/2).max(12),700,rgb(255,255,255),1);}}
pub(super) fn status()->usize{ICONS.with(|c|c.borrow().as_ref().map(|v|v.0.iter().filter(|&&h|h!=0).count()).unwrap_or(0))}
pub(super) unsafe fn launch(hwnd:H,i:usize)->bool{let a=&APPS[i];open_fixed(hwnd,&portable(a.target))}



thread_local!{static EXTRA:RefCell<Vec<(String,H)>>=const{RefCell::new(Vec::new())};}
pub(super) unsafe fn draw_path(dc:H,path:&str,label:&str,r:Rect,sz:i32){let cx=(r.left+r.right)/2;let cy=(r.top+r.bottom)/2;let h=EXTRA.with(|c|{let mut c=c.borrow_mut();if let Some((_,h))=c.iter().find(|(p,_)|p.eq_ignore_ascii_case(path)){return *h}if c.len()>=24{let (_,old)=c.remove(0);if old!=0{DestroyIcon(old);}}let h=load_icon(path);c.push((path.to_string(),h));h});if h!=0{DrawIconEx(dc,cx-sz/2,cy-sz/2,h,sz,sz,0,0,3);}else{oval(dc,rr(cx-sz/2,cy-sz/2,sz,sz),rgb(38,49,76));txt(dc,cx,cy-sz/3,&label.chars().take(1).collect::<String>(),(sz/2).max(12),600,rgb(255,255,255),1);}}
