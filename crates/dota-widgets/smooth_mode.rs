use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool,AtomicIsize,AtomicU32,Ordering};
static SHOW:OnceLock<fn()>=OnceLock::new();
static QUIT:OnceLock<fn()>=OnceLock::new();
static REFRESH:OnceLock<fn()>=OnceLock::new();
static DOCK_TOGGLE:OnceLock<fn()>=OnceLock::new();
static INTEGRATED_TOGGLE:OnceLock<fn()>=OnceLock::new();
static INTEGRATED:AtomicBool=AtomicBool::new(true);
static NOTICE_TOGGLE:OnceLock<fn()>=OnceLock::new();
static NOTICE_DISPLAYED:OnceLock<fn()>=OnceLock::new();
static PALETTE_LAST:AtomicU32=AtomicU32::new(u32::MAX);static PALETTE_PENDING:AtomicU32=AtomicU32::new(u32::MAX);
pub(super) fn publish_palette(rgb:u32){if PALETTE_LAST.swap(rgb,Ordering::SeqCst)!=rgb{PALETTE_PENDING.store(rgb,Ordering::Release);refresh();}} pub(crate) fn take_palette()->Option<u32>{let v=PALETTE_PENDING.swap(u32::MAX,Ordering::SeqCst);(v!=u32::MAX).then_some(v)}
static ROOT:AtomicIsize=AtomicIsize::new(0);
static DOCK:AtomicBool=AtomicBool::new(true);
static NOTICE:AtomicBool=AtomicBool::new(false);
static NOTICE_READY:AtomicBool=AtomicBool::new(false);
static AUTO:AtomicBool=AtomicBool::new(true);
static MANUAL:AtomicBool=AtomicBool::new(false);
static IMMERSED:AtomicBool=AtomicBool::new(false);
#[link(name="user32")]extern "system"{fn PostMessageW(hwnd:isize,msg:u32,w:usize,l:isize)->i32;}
pub(crate) fn install(show:fn(),quit:fn(),refresh:fn(),dock:fn(),notice:fn(),integrated:fn(),displayed:fn()){let _=SHOW.set(show);let _=QUIT.set(quit);let _=REFRESH.set(refresh);let _=DOCK_TOGGLE.set(dock);let _=NOTICE_TOGGLE.set(notice);let _=INTEGRATED_TOGGLE.set(integrated);let _=NOTICE_DISPLAYED.set(displayed);}
pub(super) fn enabled()->bool{true}
pub(super) fn running()->bool{true}
pub(super) fn start(show_settings:bool){if show_settings{if let Some(f)=SHOW.get(){f();}}}
pub(super) fn stop(){if let Some(f)=QUIT.get(){f();}}
pub(super) fn bind(hwnd:isize){ROOT.store(hwnd,Ordering::Relaxed);if immersed(){unsafe{PostMessageW(hwnd,0x800C,1,0);}}}
pub(super) fn refresh(){if let Some(f)=REFRESH.get(){f();}}
pub(super) fn toggle_manual(){MANUAL.fetch_xor(true,Ordering::SeqCst);refresh();}
pub(super) fn manual()->bool{MANUAL.load(Ordering::Relaxed)}
pub(super) fn set_auto(on:bool){AUTO.store(on,Ordering::SeqCst);let h=ROOT.load(Ordering::Relaxed);if h!=0{unsafe{PostMessageW(h,0x800D,0,0);}}refresh();}
pub(super) fn auto()->bool{AUTO.load(Ordering::Relaxed)}
pub(super) fn dock()->bool{DOCK.load(Ordering::Relaxed)}
pub(super) fn notices()->bool{NOTICE.load(Ordering::Relaxed)} pub(crate) fn notifications_ready()->bool{NOTICE_READY.load(Ordering::Acquire)&&ROOT.load(Ordering::Relaxed)!=0} pub(super) fn set_notice_permission(allowed:bool){NOTICE_READY.store(allowed,Ordering::Release);if !allowed{clear_notice();}} fn clear_notice(){let h=ROOT.load(Ordering::Relaxed);if h!=0{unsafe{PostMessageW(h,0x8010,0,0);}}}
pub(super) fn toggle_dock(){if let Some(f)=DOCK_TOGGLE.get(){f();}}
pub(super) fn toggle_notice(){if let Some(f)=NOTICE_TOGGLE.get(){f();}}
pub(super) fn notice_displayed(){if let Some(f)=NOTICE_DISPLAYED.get(){f();}}
pub(super) fn integrated()->bool{INTEGRATED.load(Ordering::Relaxed)} pub(super) fn toggle_integrated(){if let Some(f)=INTEGRATED_TOGGLE.get(){f();}} pub(crate) fn set_shell_options(dock:bool,notice:bool,integrated:bool){DOCK.store(dock,Ordering::Relaxed);if NOTICE.swap(notice,Ordering::SeqCst)!=notice&&!notice{clear_notice();}if INTEGRATED.swap(integrated,Ordering::SeqCst)!=integrated{let h=ROOT.load(Ordering::Relaxed);if h!=0{unsafe{PostMessageW(h,0x800F,0,0);}}}}
pub(crate) fn sync_immersive(fullscreen:bool)->bool{let hidden=manual()||auto()&&fullscreen;let was=IMMERSED.swap(hidden,Ordering::SeqCst);if was!=hidden{let h=ROOT.load(Ordering::Relaxed);if h!=0{unsafe{PostMessageW(h,0x800C,hidden as usize,0);}}}hidden}
pub(super) fn immersed()->bool{IMMERSED.load(Ordering::Relaxed)}
