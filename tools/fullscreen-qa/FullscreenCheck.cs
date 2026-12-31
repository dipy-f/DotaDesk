using System;
using System.Drawing;
using System.Linq;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;
using System.Windows.Automation;

internal static class FullscreenCheck {
  const byte VK_LWIN=0x5B, VK_ESCAPE=0x1B;
  const uint EXTENDED=1, UP=2;
  [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] static extern bool IsWindow(IntPtr h);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder b,int n);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h,StringBuilder b,int n);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc proc,IntPtr param);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out RECT rect);
  [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  delegate bool EnumProc(IntPtr h,IntPtr l);
  [StructLayout(LayoutKind.Sequential)] struct RECT { public int L,T,R,B; }
  static string Class(IntPtr h) { var b=new StringBuilder(128);GetClassName(h,b,b.Capacity);return b.ToString(); }
  static uint Pid(IntPtr h) {uint p;GetWindowThreadProcessId(h,out p);return p;}
  static bool IsDota(IntPtr h) { if(h==IntPtr.Zero || Class(h)!="SmoothShell")return false;try{return Process.GetProcessById((int)Pid(h)).ProcessName.Equals("DotaDesk",StringComparison.OrdinalIgnoreCase);}catch{return false;} }
  static bool DotaVisualVisible(IntPtr root, Rectangle screen) {
    uint pid=Pid(root);bool seen=false;
    EnumWindows(delegate(IntPtr h,IntPtr l){
      if(Pid(h)!=pid||Class(h)!="SmoothShell"||!IsWindowVisible(h))return true;
      var b=new StringBuilder(32);GetWindowText(h,b,b.Capacity); if(b.Length!=0)return true;
      RECT r;if(!GetWindowRect(h,out r))return true;
      if(r.R>screen.Left&&r.L<screen.Right&&r.B>screen.Top&&r.T<screen.Bottom)seen=true;return true;
    },IntPtr.Zero);return seen;
  }
  static bool StartVisible(IntPtr h, Rectangle screen) {
    if(!IsDota(h)||!DotaVisualVisible(h,screen))return false;
    try {
      var root=AutomationElement.FromHandle(h);
      if(root==null)return false;
      var start=root.FindFirst(TreeScope.Children,new OrCondition(new PropertyCondition(AutomationElement.NameProperty,"Start"),new PropertyCondition(AutomationElement.NameProperty,"ابدأ"),new PropertyCondition(AutomationElement.NameProperty,"بدء")));
      if(start==null)return false;
      var rect=start.Current.BoundingRectangle;
      return rect.Width>100 && rect.Height>100 && !start.Current.IsOffscreen;
    }catch{return false;}
  }
  static void Pump(int ms) {var sw=Stopwatch.StartNew();while(sw.ElapsedMilliseconds<ms){Application.DoEvents();Thread.Sleep(20);}}
  static void WinTap(){keybd_event(VK_LWIN,0,EXTENDED,UIntPtr.Zero);Pump(60);keybd_event(VK_LWIN,0,EXTENDED|UP,UIntPtr.Zero);}
  static bool NativeStart(IntPtr h){try{return Process.GetProcessById((int)Pid(h)).ProcessName.Equals("StartMenuExperienceHost",StringComparison.OrdinalIgnoreCase);}catch{return false;}}
  [STAThread] static int Main(){
    SetProcessDPIAware();Application.EnableVisualStyles();
    IntPtr original=GetForegroundWindow();Point mouse=Cursor.Position;
    var chosen=Screen.AllScreens.OrderBy(s=>s.Bounds.Left).ThenBy(s=>s.Bounds.Top).First();
    Rectangle b=chosen.Bounds;Point center=new Point(b.Left+b.Width/2,b.Top+b.Height/2);
    using(var f=new Form()){f.Text="DotaDesk temporary borderless fullscreen test";f.FormBorderStyle=FormBorderStyle.None;f.StartPosition=FormStartPosition.Manual;f.Bounds=b;f.BackColor=Color.FromArgb(27,35,54);f.ShowInTaskbar=true;f.TopMost=false;
      var label=new Label(){Text="DotaDesk • Borderless Fullscreen QA\nTemporary test — closes automatically",ForeColor=Color.White,TextAlign=ContentAlignment.MiddleCenter,Dock=DockStyle.Fill,Font=new Font("Segoe UI",24)};
      f.Controls.Add(label);f.Show();f.Bounds=b;f.Activate();SetForegroundWindow(f.Handle);Cursor.Position=center;
      try{
        Pump(1800);RECT wr;GetWindowRect(f.Handle,out wr);
        bool bounds=wr.L==b.Left&&wr.T==b.Top&&wr.R==b.Right&&wr.B==b.Bottom;
        Console.WriteLine("Borderless bounds match monitor: "+bounds+" "+b.Width+"x"+b.Height);
        if(!bounds||GetForegroundWindow()!=f.Handle){Console.WriteLine("ABORT: controlled fullscreen is not foreground.");return 4;}
        WinTap();IntPtr shown=IntPtr.Zero;bool opened=false;for(int i=0;i<45;i++){Pump(60);var h=GetForegroundWindow();if(IsDota(h)){shown=h;if(StartVisible(h,b)){opened=true;break;}}}
        Console.WriteLine("DotaDesk Start visible after Win: "+opened+"; shell foreground="+IsDota(GetForegroundWindow()));
        if(!opened){var h=GetForegroundWindow();if(NativeStart(h)){Console.WriteLine("Native Start appeared; custom Start not proven.");keybd_event(VK_ESCAPE,0,0,UIntPtr.Zero);keybd_event(VK_ESCAPE,0,UP,UIntPtr.Zero);}else if(IsDota(h)){WinTap();Pump(400);}return 2;}
        if(GetForegroundWindow()!=shown){Console.WriteLine("ABORT: focus changed unexpectedly.");return 4;}
        WinTap();Pump(1200);bool focusBack=GetForegroundWindow()==f.Handle;bool still=StartVisible(shown,b);
        Console.WriteLine("Second Win: Start closed="+(!still)+"; fullscreen regained focus="+focusBack);
        return !still&&focusBack?0:3;
      }finally{
        bool own=GetForegroundWindow()==f.Handle||IsDota(GetForegroundWindow());
        if(Cursor.Position==center)Cursor.Position=mouse;
        f.Close();if(own&&IsWindow(original))SetForegroundWindow(original);
      }
    }
  }
}