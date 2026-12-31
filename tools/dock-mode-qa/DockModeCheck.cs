using System;
using System.Drawing;
using System.Windows.Forms;
using System.IO;
using System.Linq;
using System.Threading;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
internal static class DockModeCheck {
 [StructLayout(LayoutKind.Sequential)] struct RECT {public int L,T,R,B;public override string ToString(){return L+","+T+","+R+","+B;}}
 [StructLayout(LayoutKind.Sequential)] struct MI {public int size;public RECT mon,work;public uint flags;}
 [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] static extern bool IsWindow(IntPtr h);
 [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")] static extern bool IsZoomed(IntPtr h);
 [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr h,uint flags);
 [DllImport("user32.dll")] static extern bool GetMonitorInfo(IntPtr h,ref MI mi);
 [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out RECT r);
 [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h,int attr,out RECT r,int size);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr FindWindow(string cls,string title);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern uint RegisterWindowMessage(string name);
 [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder b,int size);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h,StringBuilder b,int size);
 [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc proc,IntPtr l);
 delegate bool EnumProc(IntPtr h,IntPtr l);
 static readonly string Data=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"DotaDesk");
 static bool Mode(){var p=File.ReadLines(Path.Combine(Data,"config.toml")).FirstOrDefault(l=>l.TrimStart().StartsWith("reserve_space ="));if(p==null)throw new Exception("Mode not found");return p.TrimEnd().EndsWith("true");}
 static void Pump(int ms){var sw=Stopwatch.StartNew();while(sw.ElapsedMilliseconds<ms){Application.DoEvents();Thread.Sleep(20);}}
 static string Class(IntPtr h){var b=new StringBuilder(128);GetClassName(h,b,b.Capacity);return b.ToString();}
 static uint Pid(IntPtr h){uint p;GetWindowThreadProcessId(h,out p);return p;}
 static IntPtr Host(){var h=FindWindow("SmoothShellHost",Data);if(h==IntPtr.Zero||Process.GetProcessById((int)Pid(h)).ProcessName!="DotaDesk")throw new Exception("DotaDesk host not verified");return h;}
 static void Toggle(){if(!PostMessage(Host(),RegisterWindowMessage("SmoothShellCall"),new IntPtr(6),IntPtr.Zero))throw new Exception("Toggle failed");}
 static bool WaitMode(bool expected){for(int i=0;i<35;i++){Pump(150);if(Mode()==expected)return true;}return false;}
 static bool VisualAbove(IntPtr sample, Rectangle screen){uint pid=Pid(Host());bool seen=false;EnumWindows(delegate(IntPtr h,IntPtr l){if(h==sample)return false;if(Pid(h)!=pid||Class(h)!="SmoothShell"||!IsWindowVisible(h))return true;var title=new StringBuilder(32);GetWindowText(h,title,title.Capacity);if(title.Length!=0)return true;RECT r;if(GetWindowRect(h,out r)&&r.L<screen.Right&&r.R>screen.Left&&r.B>screen.Bottom-150&&r.T<screen.Bottom){seen=true;return false;}return true;},IntPtr.Zero);return seen;}
 static bool Observe(Form f,Rectangle b,string label,bool reserved) {
   Pump(2600);var info=new MI(){size=Marshal.SizeOf(typeof(MI))};GetMonitorInfo(MonitorFromWindow(f.Handle,2),ref info);RECT frame; if(DwmGetWindowAttribute(f.Handle,9,out frame,Marshal.SizeOf(typeof(RECT)))!=0)GetWindowRect(f.Handle,out frame);
   int gap=info.mon.B-info.work.B;int windowGap=info.mon.B-frame.B;bool above=VisualAbove(f.Handle,b);
   bool expected=reserved?gap>4:Math.Abs(gap)<=2;
   bool match=Math.Abs(frame.B-info.work.B)<=3;
   Console.WriteLine(label+": modeReserve="+Mode()+", monitor="+info.mon+", work="+info.work+", frame="+frame+", workgap="+gap+", framegap="+windowGap+", maximized="+IsZoomed(f.Handle)+", dockAbove="+above+", valid="+(expected&&match&&above&&IsZoomed(f.Handle)));
   return expected&&match&&above&&IsZoomed(f.Handle);
 }
 [STAThread] static int Main(){
   SetProcessDPIAware();Application.EnableVisualStyles();if(Screen.AllScreens.Length<2){Console.WriteLine("Two monitors required");return 4;}
   var right=Screen.AllScreens.OrderByDescending(s=>s.Bounds.Left).First();Rectangle b=right.Bounds;bool originalMode=Mode();IntPtr prior=GetForegroundWindow();
   using(var f=new Form()){f.Text="DotaDesk temporary right-screen dock mode test";f.StartPosition=FormStartPosition.Manual;f.Bounds=new Rectangle(b.Left+70,b.Top+70,Math.Min(900,b.Width-140),Math.Min(600,b.Height-140));f.BackColor=Color.FromArgb(33,53,73);f.Controls.Add(new Label(){Text="DotaDesk right-screen dock-mode QA\nTemporary test — closes automatically",ForeColor=Color.White,TextAlign=ContentAlignment.MiddleCenter,Dock=DockStyle.Fill,Font=new Font("Segoe UI",24)});f.Show();f.WindowState=FormWindowState.Maximized;f.Activate();
    try{
      bool a=Observe(f,b,"Original",originalMode);Toggle();if(!WaitMode(!originalMode))throw new Exception("Mode did not change");bool c=Observe(f,b,"Switched",!originalMode);Toggle();if(!WaitMode(originalMode))throw new Exception("Restore failed");bool d=Observe(f,b,"Returned",originalMode);Console.WriteLine("All mode transitions pass: "+(a&&c&&d));return a&&c&&d?0:2;
    }finally{if(Mode()!=originalMode){Toggle();WaitMode(originalMode);}bool own=GetForegroundWindow()==f.Handle;f.Close();if(own&&IsWindow(prior))SetForegroundWindow(prior);}
   }
 }
}