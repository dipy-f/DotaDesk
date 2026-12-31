use super::*;
use std::path::Path;
use std::time::{Instant,Duration,SystemTime};
const BW:i32=640;const BH:i32=360;
#[repr(C)] struct Header{size:U,width:i32,height:i32,planes:u16,bits:u16,compression:U,size_image:U,x:i32,y:i32,used:U,important:U}
#[repr(C)] struct BitmapInfo{header:Header,color:U}
fn bitmap_info(w:i32,h:i32)->BitmapInfo{BitmapInfo{header:Header{size:40,width:w,height:-h,planes:1,bits:32,compression:0,size_image:(w*h*4)as U,x:0,y:0,used:0,important:0},color:0}}
#[repr(C)] struct GdiInput{version:U,debug:usize,suppress_thread:i32,suppress_codecs:i32}
#[link(name="kernel32")]extern "system"{fn LoadLibraryExW(name:*const u16,file:H,flags:U)->H;fn GetProcAddress(m:H,name:*const u8)->*const c_void;fn FreeLibrary(m:H)->i32;fn GetDriveTypeW(path:*const u16)->U;}
#[link(name="gdi32")]extern "system"{fn CreateDIBSection(dc:H,info:*const BitmapInfo,usage:U,bits:*mut *mut c_void,section:H,offset:U)->H;fn StretchDIBits(dc:H,x:i32,y:i32,w:i32,h:i32,sx:i32,sy:i32,sw:i32,sh:i32,bits:*const c_void,info:*const BitmapInfo,usage:U,rop:U)->i32;fn SaveDC(dc:H)->i32;fn SetStretchBltMode(dc:H,mode:i32)->i32;fn SetBrushOrgEx(dc:H,x:i32,y:i32,p:*mut Point)->i32;fn RestoreDC(dc:H,n:i32)->i32;fn SelectClipRgn(dc:H,r:H)->i32;fn CreateEllipticRgn(left:i32,top:i32,right:i32,bottom:i32)->H;fn CreatePen(style:i32,width:i32,color:U)->H;}
#[derive(Default)]struct Backdrop{key:String,stamp:Option<SystemTime>,pixels:Vec<u32>,palette:Vec<u32>,tinted:Vec<u32>,theme:usize,last:Option<Instant>,loaded:bool}
thread_local!{static CACHE:RefCell<Backdrop>=RefCell::new(Backdrop::default());static VERSION:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};} pub(super) fn revision()->u64{VERSION.with(|v|v.get())}
fn allowed_local(path:&str)->bool{let p=Path::new(path);let b=path.as_bytes();if b.len()<3||b[1]!=b':'||!p.is_absolute(){return false}let root=wide(&path[..3]);(unsafe{GetDriveTypeW(root.as_ptr())==3})&&p.is_file()}
fn wallpaper_engine_config()->Option<PathBuf>{
 use windows_modern::Win32::{System::{Diagnostics::ToolHelp::*,Threading::*},Foundation::CloseHandle};
 unsafe{
  let snap=CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0).ok()?;let mut e=PROCESSENTRY32W{dwSize:std::mem::size_of::<PROCESSENTRY32W>()as u32,..Default::default()};let mut found=None;
  if Process32FirstW(snap,&mut e).is_ok(){loop{let n=e.szExeFile.iter().position(|&c|c==0).unwrap_or(e.szExeFile.len());let name=String::from_utf16_lossy(&e.szExeFile[..n]).to_ascii_lowercase();
   if name=="wallpaper64.exe"||name=="wallpaper32.exe"{if let Ok(process)=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,false,e.th32ProcessID){let mut buf=vec![0u16;32768];let mut len=buf.len()as u32;if QueryFullProcessImageNameW(process,PROCESS_NAME_FORMAT(0),windows_modern::core::PWSTR(buf.as_mut_ptr()),&mut len).is_ok(){let path=PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));if let Some(dir)=path.parent(){if dir.file_name().is_some_and(|n|n.to_string_lossy().eq_ignore_ascii_case("wallpaper_engine")){let cfg=dir.join("config.json");if cfg.is_file(){found=Some(cfg);}}}}let _=CloseHandle(process);}if found.is_some(){break;}}
   if Process32NextW(snap,&mut e).is_err(){break}}
  }let _=CloseHandle(snap);found
 }
}
fn wallpaper_engine_preview()->Option<String>{
 let path=wallpaper_engine_config()?;let meta=fs::metadata(&path).ok()?;if !meta.is_file()||meta.len()>2*1024*1024{return None}
 let raw=fs::read(&path).ok()?;let v:serde_json::Value=serde_json::from_slice(&raw).ok()?;
 let selected=v.as_object()?.values().find_map(|u|u.get("general")?.get("wallpaperconfig")?.get("selectedwallpapers")?.as_object())?;
 let item=selected.iter().find(|(k,_)|k.to_ascii_lowercase().contains("display1")||*k=="0").or_else(||selected.iter().next())?.1;
 let file=PathBuf::from(item.get("file")?.as_str()?);if !file.is_absolute(){return None;}let dir=file.parent()?;
 let image=|p:&Path|{let valid=p.extension().is_some_and(|e|matches!(e.to_string_lossy().to_ascii_lowercase().as_str(),"jpg"|"jpeg"|"png"|"bmp"|"webp"|"gif"));let s=p.to_string_lossy();valid&&allowed_local(&s)&&fs::metadata(p).ok().is_some_and(|m|m.len()<=24*1024*1024)};
 if image(&file){return Some(file.to_string_lossy().into_owned());}
 for name in ["preview.jpg","preview.png","preview.jpeg","preview.webp","preview.gif"]{let p=dir.join(name);if image(&p){return Some(p.to_string_lossy().into_owned());}}
 None
}
fn wallpaper()->String{unsafe{let mut path=vec![0u16;32768];if SystemParametersInfoW(0x73,path.len()as U,path.as_mut_ptr()as*mut c_void,0)==0{return String::new()}let n=path.iter().position(|c|*c==0).unwrap_or(path.len());String::from_utf16_lossy(&path[..n])}}
unsafe fn decode(path:&str,w:i32,h:i32)->Option<Vec<u32>>{
 if !allowed_local(path){return None;}
 let module=LoadLibraryExW(wide("gdiplus.dll").as_ptr(),0,0x800);if module==0{return None;}
 macro_rules! proc {($n:literal,$t:ty)=>{{let p=GetProcAddress(module,concat!($n,"\0").as_ptr());if p.is_null(){FreeLibrary(module);return None;}std::mem::transmute::<*const c_void,$t>(p)}};}
 let startup=proc!("GdiplusStartup",unsafe extern "system" fn(*mut usize,*const GdiInput,*mut c_void)->i32);
 let shutdown=proc!("GdiplusShutdown",unsafe extern "system" fn(usize));
 let load=proc!("GdipLoadImageFromFile",unsafe extern "system" fn(*const u16,*mut H)->i32);
 let dispose=proc!("GdipDisposeImage",unsafe extern "system" fn(H)->i32);
 let width=proc!("GdipGetImageWidth",unsafe extern "system" fn(H,*mut U)->i32);
 let height=proc!("GdipGetImageHeight",unsafe extern "system" fn(H,*mut U)->i32);
 let create=proc!("GdipCreateFromHDC",unsafe extern "system" fn(H,*mut H)->i32);
 let destroy=proc!("GdipDeleteGraphics",unsafe extern "system" fn(H)->i32);
 let draw=proc!("GdipDrawImageRectI",unsafe extern "system" fn(H,H,i32,i32,i32,i32)->i32);
 let interp=proc!("GdipSetInterpolationMode",unsafe extern "system" fn(H,i32)->i32);
 let mut token=0;let input=GdiInput{version:1,debug:0,suppress_thread:0,suppress_codecs:1};
 if startup(&mut token,&input,null_mut())!=0{FreeLibrary(module);return None;}
 let mut img:H=0;let mut result=None;
 if load(wide(path).as_ptr(),&mut img)==0&&img!=0{let(mut iw,mut ih)=(0,0);width(img,&mut iw);height(img,&mut ih);if iw>0&&ih>0&&iw<=16384&&ih<=16384{
 let dc=CreateCompatibleDC(0);let info=bitmap_info(BW,BH);let mut bits:*mut c_void=null_mut();let bmp=CreateDIBSection(dc,&info,0,&mut bits,0,0);if dc!=0&&bmp!=0&&!bits.is_null(){let old=SelectObject(dc,bmp);let mut gr:H=0;if create(dc,&mut gr)==0&&gr!=0{interp(gr,7);
 // Crop the wallpaper as a fill image to the current desktop aspect ratio.
 let aspect=w.max(1)as f64/h.max(1)as f64;let image_aspect=iw as f64/ih as f64;let(sw,sh)=if image_aspect>aspect{((BW as f64*image_aspect/aspect).ceil()as i32,BH)}else{(BW,(BH as f64*aspect/image_aspect).ceil()as i32)};
 if draw(gr,img,(BW-sw)/2,(BH-sh)/2,sw,sh)==0{result=Some(std::slice::from_raw_parts(bits as*const u32,(BW*BH)as usize).to_vec());}destroy(gr);}SelectObject(dc,old);DeleteObject(bmp);}else if bmp!=0{DeleteObject(bmp);}if dc!=0{DeleteDC(dc);}
 }dispose(img);}
 shutdown(token);FreeLibrary(module);result
}
fn blur(mut a:Vec<u32>)->Vec<u32>{
 let(w,h)=(BW as usize,BH as usize);let mut b=vec![0;w*h];let rad=14isize;let n=(2*rad+1)as u32;
 fn add(s:&mut [u32;3],c:u32){s[0]+=c>>16&255;s[1]+=c>>8&255;s[2]+=c&255;}
 fn sub(s:&mut [u32;3],c:u32){s[0]-=c>>16&255;s[1]-=c>>8&255;s[2]-=c&255;}
 fn pack(s:[u32;3],n:u32)->u32{(s[0]/n)<<16|(s[1]/n)<<8|(s[2]/n)}
 for _ in 0..2{
  for y in 0..h{let row=y*w;let mut sum=[0;3];for dx in -rad..=rad{add(&mut sum,a[row+dx.clamp(0,w as isize-1)as usize]);}for x in 0..w{b[row+x]=pack(sum,n);let left=(x as isize-rad).clamp(0,w as isize-1)as usize;let right=(x as isize+rad+1).clamp(0,w as isize-1)as usize;sub(&mut sum,a[row+left]);add(&mut sum,a[row+right]);}}
  for x in 0..w{let mut sum=[0;3];for dy in -rad..=rad{add(&mut sum,b[dy.clamp(0,h as isize-1)as usize*w+x]);}for y in 0..h{a[y*w+x]=pack(sum,n);let top=(y as isize-rad).clamp(0,h as isize-1)as usize;let bottom=(y as isize+rad+1).clamp(0,h as isize-1)as usize;sub(&mut sum,b[top*w+x]);add(&mut sum,b[bottom*w+x]);}}
 }a
}
pub(super) fn blur_bench()->bool{
 let src=(0..(BW*BH)as usize).map(|i|((i.wrapping_mul(73)&255)as u32)<<16|((i.wrapping_mul(97)&255)as u32)<<8|((i.wrapping_mul(13)&255)as u32)).collect::<Vec<_>>();
 let t=Instant::now();let old=blur_reference(src.clone());let oldms=t.elapsed().as_secs_f64()*1000.;
 let t=Instant::now();let new=blur(src);let newms=t.elapsed().as_secs_f64()*1000.;
 let same=old==new;let _=fs::write("blur-bench.txt",format!("{} exact_pixel_equality={} old_ms={:.3} new_ms={:.3} speedup={:.2}x",if same{"PASS"}else{"FAIL"},same,oldms,newms,oldms/newms.max(0.0001)));same
}

fn blur_reference(mut a:Vec<u32>)->Vec<u32>{let w=BW as usize;let h=BH as usize;let mut b=vec![0;w*h];let rad=14i32;for _ in 0..2{for y in 0..h{for x in 0..w{let(mut r,mut g,mut bl,n)=(0u32,0u32,0u32,(2*rad+1)as u32);for dx in -rad..=rad{let xx=(x as i32+dx).clamp(0,BW-1)as usize;let c=a[y*w+xx];r+=c>>16&255;g+=c>>8&255;bl+=c&255;}b[y*w+x]=(r/n)<<16|(g/n)<<8|(bl/n);}}
for y in 0..h{for x in 0..w{let(mut r,mut g,mut bl,n)=(0u32,0u32,0u32,(2*rad+1)as u32);for dy in -rad..=rad{let yy=(y as i32+dy).clamp(0,BH-1)as usize;let c=b[yy*w+x];r+=c>>16&255;g+=c>>8&255;bl+=c&255;}a[y*w+x]=(r/n)<<16|(g/n)<<8|(bl/n);}}}a}
pub(super) fn refresh(w:i32,h:i32,theme:usize,force:bool)->bool{CACHE.with(|c|{let mut s=c.borrow_mut();let first=s.last.is_none();let changed_theme=s.theme!=theme;if !force&&!changed_theme&&s.last.map(|t|t.elapsed()<Duration::from_secs(4)).unwrap_or(false){return false}s.last=Some(Instant::now());let preview=wallpaper_engine_preview();let engine=preview.is_some();let path=preview.unwrap_or_else(wallpaper);let stamp=if allowed_local(&path){fs::metadata(&path).ok().and_then(|m|m.modified().ok())}else{None};let change=path!=s.key||stamp!=s.stamp||first;
if change{s.key=path.clone();s.stamp=stamp;let raw=unsafe{decode(&path,w,h)}.unwrap_or_default();s.palette=raw.iter().step_by(113).copied().collect();s.pixels=if raw.is_empty(){raw}else{blur(raw)};s.loaded=!s.pixels.is_empty();}
if (change||changed_theme)&&s.loaded{s.theme=theme;let hue=THEMES[theme].accent;let mut tinted=Vec::with_capacity(s.pixels.len());for &c in &s.pixels{let r=((c>>16&255)as f32*0.27+(hue>>16&255)as f32*0.035+8.)as U;let g=((c>>8&255)as f32*0.27+(hue>>8&255)as f32*0.035+8.)as U;let b=((c&255)as f32*0.27+(hue&255)as f32*0.035+8.)as U;tinted.push((r.min(255)<<16)|(g.min(255)<<8)|b.min(255));}s.tinted=tinted;}else{s.theme=theme;}if change||changed_theme{VERSION.with(|v|v.set(v.get().wrapping_add(1)));if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("wallpaper-source-status.txt",format!("source={} loaded={}",if engine{"Wallpaper Engine preview"}else{"Windows wallpaper"},s.loaded));}}change||changed_theme})}
pub(super) unsafe fn draw(dc:H,r:Rect,w:i32,h:i32,fallback:U,radius:i32){draw_crop(dc,r,r,w,h,fallback,radius);} pub(super) unsafe fn draw_crop(dc:H,r:Rect,screen:Rect,w:i32,h:i32,fallback:U,radius:i32){
 let loaded=CACHE.with(|c|{let s=c.borrow();if !s.loaded||s.tinted.is_empty(){return false;}
 let saved=SaveDC(dc);let region=CreateRoundRectRgn(r.left,r.top,r.right,r.bottom,radius,radius);if region==0{if saved!=0{RestoreDC(dc,saved);}return false}SelectClipRgn(dc,region);DeleteObject(region);
 // Wallpaper itself is sampled; no screen or app content is captured.
 SetStretchBltMode(dc,4);SetBrushOrgEx(dc,0,0,null_mut());let info=bitmap_info(BW,BH);StretchDIBits(dc,r.left-screen.left,r.top-screen.top,w,h,0,0,BW,BH,s.tinted.as_ptr()as*const c_void,&info,0,0x00CC0020);
 if saved!=0{RestoreDC(dc,saved);}true});if !loaded{fill(dc,r,fallback,radius);}

}


pub(super) fn loaded()->bool{CACHE.with(|c|c.borrow().loaded)}



pub(super) unsafe fn album(dc:H,r:Rect,bytes:&[u8])->bool{album_shape(dc,r,bytes,false)}
struct AvatarBitmap{key:(u64,i32,i32),dc:H,bm:H,old:H}
impl Drop for AvatarBitmap{fn drop(&mut self){unsafe{SelectObject(self.dc,self.old);DeleteObject(self.bm);DeleteDC(self.dc);}}}
thread_local!{static AVATARS:RefCell<std::collections::VecDeque<AvatarBitmap>>=const{RefCell::new(std::collections::VecDeque::new())};}
pub(super) unsafe fn avatar(dc:H,r:Rect,bytes:&[u8])->bool{
 if bytes.is_empty(){return false}use std::hash::{Hash,Hasher};let w=(r.right-r.left).max(1);let h=(r.bottom-r.top).max(1);let mut hash=std::collections::hash_map::DefaultHasher::new();(bytes.as_ptr() as usize).hash(&mut hash);bytes.len().hash(&mut hash);bytes[..bytes.len().min(48)].hash(&mut hash);bytes[bytes.len().saturating_sub(48)..].hash(&mut hash);let key=(hash.finish(),w,h);
 AVATARS.with(|cell|{let mut c=cell.borrow_mut();let hit=c.iter().position(|e|e.key==key);if let Some(i)=hit{if let Some(entry)=c.remove(i){c.push_back(entry)}}else{let tmp=CreateCompatibleDC(dc);let bm=CreateCompatibleBitmap(dc,w,h);if tmp==0||bm==0{if tmp!=0{DeleteDC(tmp);}if bm!=0{DeleteObject(bm);}return false}let old=SelectObject(tmp,bm);fill(tmp,rr(0,0,w,h),rgb(57,68,90),0);let entry=AvatarBitmap{key,dc:tmp,bm,old};if !album_shape(tmp,rr(0,0,w,h),bytes,false){return false}c.push_back(entry);while c.len()>24{c.pop_front();}}
 let Some(e)=c.back()else{return false};let old=SaveDC(dc);let reg=CreateEllipticRgn(r.left,r.top,r.right,r.bottom);if reg!=0{SelectClipRgn(dc,reg);DeleteObject(reg);StretchBlt(dc,r.left,r.top,w,h,e.dc,0,0,w,h,0x00CC0020);}if old!=0{RestoreDC(dc,old);}true})
}
// Retain decoded local album/avatar images under a small pixel budget.
// The COM stream lives as long as GDI+ requires it.
struct ImageApi{
 load:unsafe extern "system" fn(*mut c_void,*mut H)->i32,
 dispose:unsafe extern "system" fn(H)->i32,
 width:unsafe extern "system" fn(H,*mut U)->i32,
 height:unsafe extern "system" fn(H,*mut U)->i32,
 create:unsafe extern "system" fn(H,*mut H)->i32,
 destroy:unsafe extern "system" fn(H)->i32,
 draw:unsafe extern "system" fn(H,H,i32,i32,i32,i32)->i32,
 interp:unsafe extern "system" fn(H,i32)->i32,
}
static IMAGE_API:std::sync::OnceLock<Option<ImageApi>>=std::sync::OnceLock::new();
unsafe fn image_api()->Option<&'static ImageApi>{IMAGE_API.get_or_init(||{
 let m=LoadLibraryExW(wide("gdiplus.dll").as_ptr(),0,0x800);if m==0{return None}
 macro_rules! proc{($n:literal,$t:ty)=>{{let p=GetProcAddress(m,concat!($n,"\0").as_ptr());if p.is_null(){FreeLibrary(m);return None;}std::mem::transmute::<*const c_void,$t>(p)}};}
 let startup=proc!("GdiplusStartup",unsafe extern "system" fn(*mut usize,*const GdiInput,*mut c_void)->i32);
 let a=ImageApi{load:proc!("GdipLoadImageFromStream",unsafe extern "system" fn(*mut c_void,*mut H)->i32),dispose:proc!("GdipDisposeImage",unsafe extern "system" fn(H)->i32),width:proc!("GdipGetImageWidth",unsafe extern "system" fn(H,*mut U)->i32),height:proc!("GdipGetImageHeight",unsafe extern "system" fn(H,*mut U)->i32),create:proc!("GdipCreateFromHDC",unsafe extern "system" fn(H,*mut H)->i32),destroy:proc!("GdipDeleteGraphics",unsafe extern "system" fn(H)->i32),draw:proc!("GdipDrawImageRectI",unsafe extern "system" fn(H,H,i32,i32,i32,i32)->i32),interp:proc!("GdipSetInterpolationMode",unsafe extern "system" fn(H,i32)->i32)};
 let mut token=0;let input=GdiInput{version:1,debug:0,suppress_thread:0,suppress_codecs:1};if startup(&mut token,&input,null_mut())!=0{FreeLibrary(m);return None}Some(a)
 }).as_ref()}
struct Decoded{key:u64,image:H,_stream:windows::Win32::System::Com::IStream,pixels:u64,bytes:usize}
impl Drop for Decoded{fn drop(&mut self){if let Some(a)=IMAGE_API.get().and_then(|v|v.as_ref()){unsafe{(a.dispose)(self.image);}}}}
thread_local!{static IMAGES:RefCell<std::collections::VecDeque<Decoded>>=const{RefCell::new(std::collections::VecDeque::new())};}
unsafe fn load_art(a:&ImageApi,key:u64,bytes:&[u8])->Option<Decoded>{
 let stream=windows::Win32::UI::Shell::SHCreateMemStream(Some(bytes))?;let mut img=0;if (a.load)(windows::core::Interface::as_raw(&stream),&mut img)!=0||img==0{return None}
 let(mut w,mut h)=(0,0);if (a.width)(img,&mut w)!=0||(a.height)(img,&mut h)!=0||w==0||h==0||w>4096||h>4096||(w as u64*h as u64)>8_000_000{(a.dispose)(img);return None}
 Some(Decoded{key,image:img,_stream:stream,pixels:w as u64*h as u64,bytes:bytes.len()})
}
unsafe fn draw_art(a:&ImageApi,dc:H,r:Rect,img:H,circle:bool)->bool{
 let saved=SaveDC(dc);let region=if circle{CreateEllipticRgn(r.left,r.top,r.right,r.bottom)}else{CreateRoundRectRgn(r.left,r.top,r.right,r.bottom,10,10)};
 if region!=0{SelectClipRgn(dc,region);DeleteObject(region);}let mut graphics:H=0;let mut ok=false;
 if (a.create)(dc,&mut graphics)==0&&graphics!=0{(a.interp)(graphics,7);ok=(a.draw)(graphics,img,r.left,r.top,r.right-r.left,r.bottom-r.top)==0;(a.destroy)(graphics);}
 if saved!=0{RestoreDC(dc,saved);}ok
}
pub(super) unsafe fn avatar_transient(dc:H,r:Rect,bytes:&[u8])->bool{let Some(a)=image_api()else{return false};let Some(img)=load_art(a,0,bytes)else{return false};if img.pixels>2_000_000{return false;}draw_art(a,dc,r,img.image,true)}
unsafe fn album_shape(dc:H,r:Rect,bytes:&[u8],circle:bool)->bool{
 if bytes.is_empty()||bytes.len()>4*1024*1024{return false}let Some(a)=image_api()else{return false};
 use std::hash::{Hash,Hasher};let mut hasher=std::collections::hash_map::DefaultHasher::new();bytes.hash(&mut hasher);let key=hasher.finish();
 IMAGES.with(|cache|{let mut cache=cache.borrow_mut();if let Some(i)=cache.iter().position(|e|e.key==key){let img=cache.remove(i).unwrap();let ok=draw_art(a,dc,r,img.image,circle);cache.push_back(img);return ok}
 let Some(img)=load_art(a,key,bytes)else{return false};let ok=draw_art(a,dc,r,img.image,circle);if ok&&img.pixels<=2_000_000&&img.bytes<=4*1024*1024{
 cache.push_back(img);while cache.len()>7||cache.iter().map(|e|e.pixels).sum::<u64>()>2_000_000||cache.iter().map(|e|e.bytes).sum::<usize>()>6*1024*1024{cache.pop_front();}}
 ok})
}

#[derive(Clone,Copy,PartialEq,Eq)]struct GradientKey{kind:u8,theme:usize,rev:u64,w:i32,h:i32,rect:[i32;4]}
thread_local!{static GRADIENTS:RefCell<std::collections::VecDeque<(GradientKey,std::sync::Arc<Vec<u32>>)>>=const{RefCell::new(std::collections::VecDeque::new())};}
fn gradient_key(kind:u8,theme:usize,screen:Rect,w:i32,h:i32)->GradientKey{GradientKey{kind,theme,rev:revision(),w,h,rect:[screen.left,screen.top,screen.right,screen.bottom]}}
fn cached_gradient(key:GradientKey,make:impl FnOnce()->Vec<u32>)->std::sync::Arc<Vec<u32>>{
 GRADIENTS.with(|cache|{let mut cache=cache.borrow_mut();if let Some(i)=cache.iter().position(|v|v.0==key){let (k,p)=cache.remove(i).unwrap();let out=p.clone();cache.push_back((k,p));return out}let out=std::sync::Arc::new(make());cache.push_back((key,out.clone()));while cache.len()>4{cache.pop_front();}out})
}
pub(super) unsafe fn voice_glass_at(dc:H,r:Rect,screen:Rect,w:i32,h:i32,radius:i32){
 const GW:i32=480;const GH:i32=192;let pixels=cached_gradient(gradient_key(0,0,screen,w,h),||{let mut pixels=vec![0u32;(GW*GH)as usize];
 CACHE.with(|cache|{let c=cache.borrow();for y in 0..GH{let fy=y as f32/(GH-1)as f32;let fall=fy.powf(1.15);let l=[6.+30.*fall,8.+46.*fall,15.+106.*fall];let right=[5.+23.*fall,8.+42.*fall,14.+90.*fall];for x in 0..GW{let fx=x as f32/(GW-1)as f32;let px=(screen.left+((screen.right-screen.left)*x/GW))*BW/w.max(1);let py=(screen.top+((screen.bottom-screen.top)*y/GH))*BH/h.max(1);let sample=c.pixels.get((py.clamp(0,BH-1)*BW+px.clamp(0,BW-1))as usize).copied().unwrap_or(0x202738);
 let extract=[(sample>>16&255)as f32,(sample>>8&255)as f32,(sample&255)as f32];let blend=|i:usize|((l[i]*(1.-fx)+right[i]*fx)*(0.94-0.12*fall)+extract[i]*(0.06+0.12*fall)).round().clamp(0.,255.)as u32;pixels[(y*GW+x)as usize]=blend(0)<<16|blend(1)<<8|blend(2);}}});pixels});
 let saved=SaveDC(dc);let region=CreateRoundRectRgn(r.left,r.top,r.right,r.bottom,radius,radius);if region!=0{SelectClipRgn(dc,region);DeleteObject(region);}SetStretchBltMode(dc,4);SetBrushOrgEx(dc,0,0,null_mut());let info=bitmap_info(GW,GH);StretchDIBits(dc,r.left,r.top,r.right-r.left,r.bottom-r.top,0,0,GW,GH,pixels.as_ptr()as*const c_void,&info,0,0x00CC0020);if saved!=0{RestoreDC(dc,saved);}
}


pub(super) unsafe fn glass_pill(dc:H,r:Rect,col:U){
 const PW:i32=96;const PH:i32=48;let mut pix=vec![0u32;(PW*PH)as usize];let rr=(col&255)as f32;let gg=((col>>8)&255)as f32;let bb=((col>>16)&255)as f32;
 for y in 0..PH{let f=y as f32/(PH-1)as f32;let upper=(1.-f).powf(4.)*0.12;let edge=(1.-(f.min(1.-f)*18.).clamp(0.,1.))*0.035;let sheen=upper+edge;let shade=0.98-0.12*f;let c=|v:f32|(v*shade*(1.-sheen)+255.*sheen).round().clamp(0.,255.)as u32;pix[(y*PW)as usize..((y+1)*PW)as usize].fill(c(rr)<<16|c(gg)<<8|c(bb));}
 let old=SaveDC(dc);let hh=r.bottom-r.top;let region=CreateRoundRectRgn(r.left,r.top,r.right,r.bottom,hh,hh);if region!=0{SelectClipRgn(dc,region);DeleteObject(region);}SetStretchBltMode(dc,4);SetBrushOrgEx(dc,0,0,null_mut());let info=bitmap_info(PW,PH);StretchDIBits(dc,r.left,r.top,r.right-r.left,hh,0,0,PW,PH,pix.as_ptr()as*const c_void,&info,0,0x00CC0020);if old!=0{RestoreDC(dc,old);}
}



pub(super) unsafe fn island_gradient(dc:H,r:Rect,screen:Rect,w:i32,h:i32,theme:usize,radius:i32){
 const GW:i32=480;const GH:i32=192;let pixels=cached_gradient(gradient_key(1,theme,screen,w,h),||{let mut pixels=vec![0u32;(GW*GH)as usize];let accent=THEMES[theme].accent;
 CACHE.with(|cache|{let c=cache.borrow();for y in 0..GH{let fy=y as f32/(GH-1)as f32;let fall=fy.powf(1.6);for x in 0..GW{let px=(screen.left+(screen.right-screen.left)*x/GW)*BW/w.max(1);let py=(screen.top+(screen.bottom-screen.top)*y/GH)*BH/h.max(1);let sample=c.pixels.get((py.clamp(0,BH-1)*BW+px.clamp(0,BW-1))as usize).copied().unwrap_or(accent);
 let channel=|shift:u32|{let a=(sample>>shift&255)as f32;let b=(accent>>shift&255)as f32;(7.+fall*(a*0.37+b*0.13+12.)).clamp(0.,255.).round()as u32};pixels[(y*GW+x)as usize]=channel(16)<<16|channel(8)<<8|channel(0);}}});pixels});
 let saved=SaveDC(dc);let reg=CreateRoundRectRgn(r.left,r.top,r.right,r.bottom,radius,radius);if reg!=0{SelectClipRgn(dc,reg);DeleteObject(reg);}SetStretchBltMode(dc,4);SetBrushOrgEx(dc,0,0,null_mut());let bi=bitmap_info(GW,GH);StretchDIBits(dc,r.left,r.top,r.right-r.left,r.bottom-r.top,0,0,GW,GH,pixels.as_ptr()as*const c_void,&bi,0,0x00CC0020);if saved!=0{RestoreDC(dc,saved);}
}

fn palette_hue(c:[f64;3])->[f64;3]{let lo=c[0].min(c[1]).min(c[2]);let hi=c[0].max(c[1]).max(c[2]);let d=(hi-lo).max(1.);[(c[0]-lo)/d,(c[1]-lo)/d,(c[2]-lo)/d]}
fn pick_palette(pixels:&[u32])->Option<usize>{
 if pixels.is_empty(){return None}let mut bins=[(0f64,[0f64;3]);24];let mut light=0.;let mut count=0.;let mut colorful=0.;
 for &c in pixels{let r=(c>>16&255)as f64;let g=(c>>8&255)as f64;let b=(c&255)as f64;let hi=r.max(g).max(b);let lo=r.min(g).min(b);let d=hi-lo;light+=(r+g+b)/3.;count+=1.;if d<8.||hi<20.{continue}colorful+=1.;
 let sector=if hi==r{((g-b)/d).rem_euclid(6.)}else if hi==g{(b-r)/d+2.}else{(r-g)/d+4.};let ix=((sector*4.).floor()as usize).min(23);let wt=d*(0.45+hi/255.);let entry=&mut bins[ix];entry.0+=wt;entry.1[0]+=r*wt;entry.1[1]+=g*wt;entry.1[2]+=b*wt;
 }
 if colorful/count<0.05{return Some(if light/count>115.{9}else{13});}
 let chosen=bins.iter().enumerate().max_by(|(i,_),(j,_)|{let score=|k:usize|bins[k].0+0.45*(bins[(k+23)%24].0+bins[(k+1)%24].0);score(*i).total_cmp(&score(*j))})?.0;
 let mut q=[0.;3];let mut total=0.;for(i,f)in[(chosen,1.),((chosen+23)%24,0.45),((chosen+1)%24,0.45)]{total+=bins[i].0*f;for k in 0..3{q[k]+=bins[i].1[k]*f;}}
 if total<=0.{return Some(if light/count>115.{9}else{13});}for x in &mut q{*x/=total;}let target=palette_hue(q);
 THEMES.iter().enumerate().min_by(|(_,a),(_,b)|{let score=|t:&Theme|{let c=t.accent;let p=palette_hue([(c>>16&255)as f64,(c>>8&255)as f64,(c&255)as f64]);(p[0]-target[0]).powi(2)+(p[1]-target[1]).powi(2)+(p[2]-target[2]).powi(2)};score(a).total_cmp(&score(b))}).map(|(i,_)|i)
}
pub(super) fn recommended_theme()->Option<usize>{CACHE.with(|c|{let s=c.borrow();if !s.loaded{return None}pick_palette(&s.palette)})}
#[cfg(test)]mod palette_tests{use super::*;#[test]fn white_and_dark(){assert_eq!(pick_palette(&[0xf8f8f8;32]),Some(9));assert_eq!(pick_palette(&[0x161616;32]),Some(13));}#[test]fn colored_wallpapers_differ(){assert_ne!(pick_palette(&[0x9865d4;32]),pick_palette(&[0xf8f8f8;32]));assert_ne!(pick_palette(&[0x365a53;32]),Some(13));}}
pub(super) fn wallpaper_source_test()->bool{
 let config=wallpaper_engine_config().is_some();let preview=wallpaper_engine_preview().is_some();
 let _=refresh(1920,1080,0,true);let chosen=recommended_theme();
 let _=fs::write("wallpaper-source-test.txt",format!("engine_config_found={} engine_preview_found={} loaded={} recommended={}",config,preview,loaded(),chosen.map(|n|THEMES[n].name).unwrap_or("unavailable")));loaded()
}