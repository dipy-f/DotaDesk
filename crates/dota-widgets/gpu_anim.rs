use super::*;
use windows::{core::{Interface,Result},Win32::{Foundation::{HWND,HMODULE,POINT},Graphics::{Direct3D::{D3D_DRIVER_TYPE_HARDWARE,D3D_DRIVER_TYPE_WARP},Direct3D11::{D3D11CreateDevice,D3D11_CREATE_DEVICE_BGRA_SUPPORT,D3D11_SDK_VERSION,ID3D11Device,ID3D11DeviceContext,ID3D11Texture2D,D3D11_BOX},DirectComposition::{DCompositionCreateDevice,IDCompositionDevice,IDCompositionTarget,IDCompositionVisual,IDCompositionAnimation,IDCompositionSurface,DCOMPOSITION_BITMAP_INTERPOLATION_MODE_LINEAR},Dxgi::{IDXGIDevice,IDXGISurface,Common::{DXGI_FORMAT_B8G8R8A8_UNORM,DXGI_ALPHA_MODE_PREMULTIPLIED}}}}};
struct Endpoint{surface:IDCompositionSurface,w:i32,h:i32}struct Cache{key:u64,closed_key:u64,closed:Endpoint,open:Endpoint}struct Gpu{device:IDCompositionDevice,ctx:ID3D11DeviceContext,_d3d:ID3D11Device,hwnd:H,target:IDCompositionTarget,root:IDCompositionVisual,active:bool,cache:Option<Cache>,last_touch:std::time::Instant}
impl Drop for Gpu{fn drop(&mut self){unsafe{let _=self.target.SetRoot(None::<&IDCompositionVisual>);let _=self.device.Commit();if self.hwnd!=0{DestroyWindow(self.hwnd);}}}}
thread_local!{static GPU:RefCell<Option<Gpu>>=const{RefCell::new(None)};}
unsafe extern "system" fn wnd(hwnd:H,msg:U,w:usize,l:isize)->isize{if msg==0x84{return -1}DefWindowProcW(hwnd,msg,w,l)}
fn fail(s:&str)->windows::core::Error{windows::core::Error::new(windows::core::HRESULT(0x80004005u32 as i32),s)}
unsafe fn create(owner:H)->Result<Gpu>{
 let instance=GetModuleHandleW(null());let class=wide("DotaDeskGpuTransition");let title=wide("Dota Desk transition");let wc=WndClass{style:0,proc:Some(wnd),cls:0,wnd:0,instance,icon:0,cursor:0,background:0,menu:null(),name:class.as_ptr()};
 RegisterClassW(&wc);
 let hwnd=CreateWindowExW(0x082000a0,class.as_ptr(),title.as_ptr(),0x80000000,0,0,8,8,owner,0,instance,null_mut());if hwnd==0{return Err(fail("GPU popup creation failed"))}
 let result=(||->Result<Gpu>{
 let mut device=None;let mut ctx=None;if D3D11CreateDevice(None,D3D_DRIVER_TYPE_WARP,HMODULE::default(),D3D11_CREATE_DEVICE_BGRA_SUPPORT,None,D3D11_SDK_VERSION,Some(&mut device),None,Some(&mut ctx)).is_err(){D3D11CreateDevice(None,D3D_DRIVER_TYPE_HARDWARE,HMODULE::default(),D3D11_CREATE_DEVICE_BGRA_SUPPORT,None,D3D11_SDK_VERSION,Some(&mut device),None,Some(&mut ctx))?;}
 let d3d=device.ok_or_else(||fail("No hardware device"))?;let ctx=ctx.ok_or_else(||fail("No hardware context"))?;let dx:IDXGIDevice=d3d.cast()?;let device:IDCompositionDevice=DCompositionCreateDevice(&dx)?;let target=device.CreateTargetForHwnd(HWND(hwnd as *mut c_void),true)?;let root=device.CreateVisual()?;target.SetRoot(&root)?;device.Commit()?;Ok(Gpu{device,ctx,_d3d:d3d,hwnd,target,root,active:false,cache:None,last_touch:std::time::Instant::now()})
 })();if result.is_err(){DestroyWindow(hwnd);}result
}
unsafe fn upload(g:&Gpu,tex:&crystal::PanelPixels)->Result<IDCompositionSurface>{
 let sw=tex.w as u32;let sh=tex.h as u32;
 let surface=g.device.CreateSurface(sw,sh,DXGI_FORMAT_B8G8R8A8_UNORM,DXGI_ALPHA_MODE_PREMULTIPLIED)?;
 let mut offset=POINT::default();let dx:IDXGISurface=surface.BeginDraw(None,&mut offset)?;
 let result=(||->Result<()>{let dst:ID3D11Texture2D=dx.cast()?;let b=D3D11_BOX{left:offset.x as u32,top:offset.y as u32,front:0,right:offset.x as u32+sw,bottom:offset.y as u32+sh,back:1};g.ctx.UpdateSubresource(&dst,0,Some(&b),tex.pixels.as_ptr()as*const c_void,sw*4,0);Ok(())})();let end=surface.EndDraw();result?;end?;Ok(surface)
}
unsafe fn anim(d:&IDCompositionDevice,from:f32,to:f32,t:f64)->Result<IDCompositionAnimation>{let a=d.CreateAnimation()?;let q=(to-from)as f64;a.AddCubic(0.,from,0.,(3.*q/(t*t))as f32,(-2.*q/(t*t*t))as f32)?;a.End(t,to)?;Ok(a)}
unsafe fn visual_endpoint(g:&Gpu,img:&Endpoint,from:Rect,to:Rect,base:Rect,alpha_from:f32,show:bool)->Result<IDCompositionVisual>{
 let v=g.device.CreateVisual()?;v.SetContent(&img.surface)?;v.SetBitmapInterpolationMode(DCOMPOSITION_BITMAP_INTERPOLATION_MODE_LINEAR)?;
 let ts=g.device.CreateScaleTransform()?;let secs=0.25;ts.SetScaleX(&anim(&g.device,(from.right-from.left)as f32/img.w as f32,(to.right-to.left)as f32/img.w as f32,secs)?)?;ts.SetScaleY(&anim(&g.device,(from.bottom-from.top)as f32/img.h as f32,(to.bottom-to.top)as f32/img.h as f32,secs)?)?;v.SetTransform(&ts)?;
 v.SetOffsetX(&anim(&g.device,(from.left-base.left)as f32,(to.left-base.left)as f32,secs)?)?;v.SetOffsetY(&anim(&g.device,(from.top-base.top)as f32,(to.top-base.top)as f32,secs)?)?;
 let fx=g.device.CreateEffectGroup()?;fx.SetOpacity(&anim(&g.device,alpha_from,if show{1.}else{0.},secs)?)?;v.SetEffect(&fx)?;Ok(v)
}

unsafe fn endpoint(g:&Gpu,img:&crystal::PanelPixels)->Result<Endpoint>{Ok(Endpoint{surface:upload(g,img)?,w:img.w,h:img.h})}
unsafe fn visual(g:&Gpu,img:&crystal::PanelPixels,from:Rect,to:Rect,base:Rect,show:bool)->Result<IDCompositionVisual>{let tex=endpoint(g,img)?;visual_endpoint(g,&tex,from,to,base,if show{0.}else{1.},show)}
fn closed_key(w:i32,h:i32)->u64{use std::hash::{Hash,Hasher};let mut key=std::collections::hash_map::DefaultHasher::new();w.hash(&mut key);h.hash(&mut key);glass::revision().hash(&mut key);STATE.with(|s|{let s=s.borrow();s.theme.hash(&mut key);s.control_tab.hash(&mut key);s.top_tabs.hash(&mut key);});key.finish()}
fn state_key(w:i32,h:i32)->u64{use std::hash::{Hash,Hasher};let mut key=std::collections::hash_map::DefaultHasher::new();w.hash(&mut key);h.hash(&mut key);glass::revision().hash(&mut key);STATE.with(|s|{let s=s.borrow();s.theme.hash(&mut key);s.control_tab.hash(&mut key);s.top_tabs.hash(&mut key);match s.control_tab{0=>discord::revision().hash(&mut key),1=>media::revision().hash(&mut key),2=>audio::key().hash(&mut key),3=>{s.focus_end.is_some().hash(&mut key);},4=>{for t in &s.todos{t.text.hash(&mut key);t.done.hash(&mut key);}s.edit.hash(&mut key);},_=>{}}});key.finish()}
unsafe fn cache_endpoints(g:&mut Gpu,w:i32,h:i32)->Result<()>{
 let key=state_key(w,h);let ck=closed_key(w,h);if g.cache.as_ref().map(|c|c.key==key).unwrap_or(false){return Ok(())}let b=crystal::panel_pixels(w,h,1.).ok_or_else(||fail("No expanded surface"))?;let open=endpoint(g,&b)?;let closed=if let Some(c)=g.cache.as_ref().filter(|c|c.closed_key==ck){Endpoint{surface:c.closed.surface.clone(),w:c.closed.w,h:c.closed.h}}else{let a=crystal::panel_pixels(w,h,0.).ok_or_else(||fail("No collapsed surface"))?;endpoint(g,&a)?};g.cache=Some(Cache{key,closed_key:ck,closed,open});Ok(())
}
pub(super) unsafe fn start(hwnd:H)->bool{let began=std::time::Instant::now();
 let mut r=Rect::default();GetClientRect(hwnd,&mut r);let w=r.right;let h=r.bottom;if w<=0||h<=0{return false}
 let target=STATE.with(|s|s.borrow().control);let fromp=STATE.with(|s|s.borrow().control_anim);let from=desklook::rects(w,h,fromp)[9];let to=desklook::rects(w,h,if target{1.}else{0.})[9];let expanded=desklook::rects(w,h,1.)[9];let collapsed=desklook::rects(w,h,0.)[9];
 let base=Rect{left:expanded.left.min(collapsed.left),top:expanded.top.min(collapsed.top),right:expanded.right.max(collapsed.right),bottom:expanded.bottom.max(collapsed.bottom)};
 let result=GPU.with(|c|->Result<()>{let mut g=c.borrow_mut();if g.is_none(){*g=Some(create(hwnd)?);}let g=g.as_mut().unwrap();cache_endpoints(g,w,h)?;let c=g.cache.as_ref().unwrap();let closed=visual_endpoint(g,&c.closed,from,to,base,1.-fromp,!target)?;let opened=visual_endpoint(g,&c.open,from,to,base,fromp,target)?;let root=g.device.CreateVisual()?;root.AddVisual(&closed,false,None::<&IDCompositionVisual>)?;root.AddVisual(&opened,true,&closed)?;g.target.SetRoot(&root)?;g.root=root;
 let mut wr=Rect::default();GetWindowRect(hwnd,&mut wr);SetWindowPos(g.hwnd,0,wr.left+base.left,wr.top+base.top,base.right-base.left,base.bottom-base.top,0x0010);
 g.device.Commit()?;g.active=true;g.last_touch=std::time::Instant::now();Ok(())});if result.is_err(){return false}
 // Only erase island after upload and commit succeeded; fallback remains unchanged.
 if !crystal::erase_island(hwnd){stop();return false}GPU.with(|c|{if let Some(g)=c.borrow().as_ref(){ShowWindow(g.hwnd,4);}});if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){STATE.with(|c|{let _=fs::write(c.borrow().dir.join("gpu-transition.txt"),format!("{} preparation_ms={}",if target{"HARDWARE OPEN"}else{"HARDWARE CLOSE"},began.elapsed().as_millis()));});}true
}
pub(super) fn finish(){GPU.with(|c|{if let Some(g)=c.borrow_mut().as_mut(){g.active=false;}});} pub(super) fn active()->bool{GPU.with(|c|c.borrow().as_ref().map(|g|g.active).unwrap_or(false))}
pub(super) unsafe fn stop(){GPU.with(|c|{if let Some(g)=c.borrow_mut().as_mut(){ShowWindow(g.hwnd,0);g.active=false;g.last_touch=std::time::Instant::now();}})}
pub(super) unsafe fn probe()->Result<()>{let mut g=create(0)?;let t=crystal::PanelPixels{w:32,h:32,pixels:vec![0xff203060;1024]};let r=rr(0,0,32,32);let v=visual(&g,&t,r,r,r,true)?;g.target.SetRoot(&v)?;g.device.Commit()?;g.device.WaitForCommitCompletion()?;g.active=false;Ok(())}



pub(super) fn trim_idle(){GPU.with(|c|{let mut slot=c.borrow_mut();if slot.as_ref().is_some_and(|g|!g.active&&g.last_touch.elapsed()>=std::time::Duration::from_secs(12)){*slot=None;}});}
pub(super) unsafe fn warm_on_hover(hwnd:H){let cold=GPU.with(|c|c.borrow().is_none());if cold{prewarm(hwnd);}else{GPU.with(|c|{if let Some(g)=c.borrow_mut().as_mut(){g.last_touch=std::time::Instant::now();}});}}
pub(super) unsafe fn prewarm(hwnd:H){let mut r=Rect::default();GetClientRect(hwnd,&mut r);if r.right<=0||r.bottom<=0{return}GPU.with(|c|{let mut c=c.borrow_mut();if c.is_none(){if let Ok(g)=create(hwnd){*c=Some(g);}}if let Some(g)=c.as_mut(){if !g.active{let _=cache_endpoints(g,r.right,r.bottom);}}});}
