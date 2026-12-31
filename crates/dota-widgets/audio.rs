use windows::Win32::{Media::Audio::{IMMDeviceEnumerator,MMDeviceEnumerator,eRender,eMultimedia,Endpoints::IAudioEndpointVolume},System::Com::{CoCreateInstance,CLSCTX_ALL}};
use std::sync::atomic::{AtomicU32,Ordering};
static VALUE:AtomicU32=AtomicU32::new(0);
unsafe fn endpoint()->windows::core::Result<IAudioEndpointVolume>{let e:IMMDeviceEnumerator=CoCreateInstance(&MMDeviceEnumerator,None,CLSCTX_ALL)?;let d=e.GetDefaultAudioEndpoint(eRender,eMultimedia)?;d.Activate(CLSCTX_ALL,None)}
pub(super) fn key()->u32{VALUE.load(Ordering::Relaxed)}
pub(super) fn state()->Option<(u8,bool)>{let v=key();if v&0x10000==0{None}else{Some(((v&255)as u8,v&0x100!=0))}}
pub(super) fn refresh()->bool{let result=unsafe{endpoint().ok().and_then(|d|Some(((d.GetMasterVolumeLevelScalar().ok()?.clamp(0.,1.)*100.).round()as u8,d.GetMute().ok()?.as_bool())))};let v=result.map(|(n,m)|0x10000|n as u32|if m{0x100}else{0}).unwrap_or(0);VALUE.swap(v,Ordering::Relaxed)!=v}
pub(super) fn set(v:u8)->bool{let ok=unsafe{endpoint().and_then(|d|d.SetMasterVolumeLevelScalar(v.min(100)as f32/100.,std::ptr::null())).is_ok()};refresh();ok}
pub(super) fn toggle()->bool{let ok=unsafe{endpoint().and_then(|d|{let m=d.GetMute()?.as_bool();d.SetMute(!m,std::ptr::null())}).is_ok()};refresh();ok}
