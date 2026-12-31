using System;
using System.Drawing;
using System.Diagnostics;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;
class MultiScreenCheck {
 [StructLayout(LayoutKind.Sequential)]struct R{public int L,T,Rt,B;}
 [DllImport("user32.dll")]static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")]static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")]static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")]static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int w,int height,uint flags);
 [DllImport("user32.dll")]static extern bool IsWindow(IntPtr h);
 [DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")]static extern bool GetWindowRect(IntPtr h,out R r);
 [DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder b,int n);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetWindowText(IntPtr h,StringBuilder b,int n);
 [DllImport("user32.dll")]static extern bool EnumWindows(EnumProc proc,IntPtr l);
 delegate bool EnumProc(IntPtr h,IntPtr l);
 static void Pump(int ms){var sw=Stopwatch.StartNew();while(sw.ElapsedMilliseconds<ms){Application.DoEvents();Thread.Sleep(20);}}
 static string Txt(IntPtr h,bool cls){var b=new StringBuilder(64);if(cls)GetClassName(h,b,b.Capacity);else GetWindowText(h,b,b.Capacity);return b.ToString();}
 static Tuple<bool,bool> Status(Rectangle b){bool show=false,input=false;EnumWindows(delegate(IntPtr h,IntPtr l){if(Txt(h,true)!="SmoothShell"||!IsWindowVisible(h))return true;uint pid;GetWindowThreadProcessId(h,out pid);try{if(Process.GetProcessById((int)pid).ProcessName!="DotaDesk")return true;}catch{return true;} R r;if(!GetWindowRect(h,out r))return true;var x=(r.L+r.Rt)/2;if(x<b.Left||x>=b.Right)return true;string t=Txt(h,false);if(t=="")show=true;else if(t=="DotaDesk")input=true;return true;},IntPtr.Zero);return Tuple.Create(show,input);}
 static bool Above(IntPtr sample,Rectangle bounds){bool show=false,input=false;EnumWindows(delegate(IntPtr h,IntPtr l){if(h==sample)return false;if(Txt(h,true)!="SmoothShell"||!IsWindowVisible(h))return true;uint pid;GetWindowThreadProcessId(h,out pid);try{if(Process.GetProcessById((int)pid).ProcessName!="DotaDesk")return true;}catch{return true;}R r;if(!GetWindowRect(h,out r))return true;var x=(r.L+r.Rt)/2;if(x<bounds.Left||x>=bounds.Right)return true;var t=Txt(h,false);if(t=="")show=true;else if(t=="DotaDesk")input=true;return true;},IntPtr.Zero);Console.WriteLine("Right dock above borderless: visual="+show+", input="+input);return show&&input;}
 static bool TopApplicationOnScreen(IntPtr sample, Rectangle bounds){IntPtr first=IntPtr.Zero;EnumWindows(delegate(IntPtr h,IntPtr l){if(!IsWindowVisible(h))return true;if(Txt(h,true)=="SmoothShell")return true;R r;if(!GetWindowRect(h,out r))return true;int w=Math.Min(r.Rt,bounds.Right)-Math.Max(r.L,bounds.Left),height=Math.Min(r.B,bounds.Bottom)-Math.Max(r.T,bounds.Top);if(w<bounds.Width/2||height<bounds.Height/2)return true;first=h;return false;},IntPtr.Zero);return first==sample;}
 static void Report(string tag,Rectangle left,Rectangle right){var a=Status(left);var b=Status(right);Console.WriteLine(tag+": left visual="+a.Item1+", input="+a.Item2+"; right visual="+b.Item1+", input="+b.Item2);}
 [STAThread]static int Main(string[] args){bool overlay=args.Length>0&&args[0]=="overlay";SetProcessDPIAware();Application.EnableVisualStyles();var screens=Screen.AllScreens.OrderBy(s=>s.Bounds.X).ToArray();if(screens.Length<2)return 4;var left=screens[0].Bounds;var right=screens[screens.Length-1].Bounds;var previous=GetForegroundWindow();Report("Before",left,right);
 using(var f=new Form()){f.Text="DotaDesk right fullscreen QA";f.StartPosition=FormStartPosition.Manual;f.FormBorderStyle=FormBorderStyle.None;f.Bounds=right;f.BackColor=Color.FromArgb(27,35,54);f.Controls.Add(new Label(){Dock=DockStyle.Fill,Text="DotaDesk right-screen borderless QA",ForeColor=Color.White,Font=new Font("Segoe UI",24),TextAlign=ContentAlignment.MiddleCenter});f.TopMost=overlay;f.Show();f.Bounds=right;SetWindowPos(f.Handle,overlay?new IntPtr(-1):IntPtr.Zero,0,0,0,0,0x0013);f.Activate();SetForegroundWindow(f.Handle);Pump(2600);try{R rr;GetWindowRect(f.Handle,out rr);bool bounds=rr.L==right.Left&&rr.T==right.Top&&rr.Rt==right.Right&&rr.B==right.Bottom;bool top=TopApplicationOnScreen(f.Handle,right);Console.WriteLine("Right fullscreen geometry matches="+bounds+", foreground="+(GetForegroundWindow()==f.Handle)+", top right application="+top);Report("During",left,right);if(!bounds||!(top||GetForegroundWindow()==f.Handle))return 4;var a=Status(left);var b=Status(right);bool pass=a.Item1&&a.Item2&&(overlay?(b.Item1&&b.Item2&&Above(f.Handle,right)):(!b.Item1&&!b.Item2));Console.WriteLine("Mode="+(overlay?"Overlay":"Hide")+"; other screen stays usable and fullscreen screen matches mode="+pass);return pass?0:2;}finally{bool own=GetForegroundWindow()==f.Handle;f.Close();if(own&&IsWindow(previous))SetForegroundWindow(previous);Pump(1500);Report("After",left,right);}}}
}