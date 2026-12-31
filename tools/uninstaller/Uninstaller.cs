// SPDX-License-Identifier: GPL-3.0-only
using System;
using System.IO;
using System.Linq;
using System.Collections.Generic;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using Microsoft.Win32;
using Microsoft.VisualBasic.FileIO;
internal static class Uninstaller {
 const string RunKey=@"Software\Microsoft\Windows\CurrentVersion\Run", Approval=@"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run", Uninstall=@"Software\Microsoft\Windows\CurrentVersion\Uninstall";
 static readonly string[] Apps={"DotaDesk","Smooth"};
 static readonly StringComparer CI=StringComparer.OrdinalIgnoreCase;
 static string FileName(string app){return app=="Smooth"?"smooth.exe":"DotaDesk.exe";}
 sealed class Item {public string App,Path;public Item(string a,string p){App=a;Path=p;}public override string ToString(){return App+"  |  "+Path;}}
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr FindWindow(string cls,string title);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string cls,string title);
 [DllImport("user32.dll")]static extern bool ShowWindow(IntPtr h,int n);
 static string CommandPath(string s){if(String.IsNullOrWhiteSpace(s))return null;s=Environment.ExpandEnvironmentVariables(s.Trim());if(s[0]=='"'){int q=s.IndexOf('"',1);return q>1?s.Substring(1,q-1):null;}int e=s.IndexOf(".exe",StringComparison.OrdinalIgnoreCase);return e>=0&&(e+4==s.Length||Char.IsWhiteSpace(s[e+4]))?s.Substring(0,e+4):null;}
 static bool Safe(string app,string p,bool exists){
  try{if(String.IsNullOrWhiteSpace(p)||p.StartsWith(@"\\")||!Path.IsPathRooted(p))return false;string f=Path.GetFullPath(p);
  if(f.Length<4||f[1]!=':'||f.Substring(2).Contains(":")||!CI.Equals(Path.GetFileName(f),FileName(app)))return false;
  if(f.StartsWith(Environment.GetFolderPath(Environment.SpecialFolder.Windows).TrimEnd('\\')+"\\",StringComparison.OrdinalIgnoreCase))return false;
  if(!File.Exists(f))return !exists;
  if((File.GetAttributes(f)&FileAttributes.ReparsePoint)!=0)return false;
  for(var d=new FileInfo(f).Directory;d!=null;d=d.Parent)if((d.Attributes&FileAttributes.ReparsePoint)!=0)return false;
  return true;}catch{return false;}}
 static string Reg(string key,string name){try{using(var k=Registry.CurrentUser.OpenSubKey(key))return k==null?null:k.GetValue(name) as string;}catch{return null;}}
 static List<string> Live(string app){var l=new List<string>();foreach(var p in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(FileName(app))))using(p)try{string f=p.MainModule.FileName;if(Safe(app,f,true))l.Add(f);}catch{}return l.Distinct(CI).ToList();}
 static bool Running(string app){var p=Process.GetProcessesByName(Path.GetFileNameWithoutExtension(FileName(app)));bool any=p.Length>0;foreach(var q in p)q.Dispose();return any;}

 static IEnumerable<string> FixedRoots(){
  foreach(var d in DriveInfo.GetDrives()) {bool ok=false;try{ok=d.IsReady&&d.DriveType==DriveType.Fixed;}catch{}if(ok)yield return d.RootDirectory.FullName;}
 }
 static IEnumerable<string> SearchRoots(){
  yield return Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
  yield return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),"Downloads");
  yield return Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments);
  yield return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs");
  foreach(string r in FixedRoots())yield return r;
 }
 static IEnumerable<Item> Scan(IEnumerable<string> roots,int maxDirs,int maxMs){
  var queue=new Queue<string>();var seen=new HashSet<string>(CI);
  var skip=new HashSet<string>(new[]{"Windows","$Recycle.Bin","System Volume Information","Recovery","Users","AppData","ProgramData","WindowsApps","node_modules",".git",".cache","Temp","Windows.old","MSOCache"},CI);
  foreach(string root in roots)if(!String.IsNullOrWhiteSpace(root)&&Directory.Exists(root))queue.Enqueue(root);
  var clock=Stopwatch.StartNew();int checkedDirs=0;
  while(queue.Count>0&&checkedDirs<maxDirs&&clock.ElapsedMilliseconds<maxMs){
   string dir=queue.Dequeue();if(!seen.Add(dir))continue;
   try{if((File.GetAttributes(dir)&FileAttributes.ReparsePoint)!=0)continue;}catch{continue;}
   checkedDirs++;
   foreach(string app in Apps){string p=Path.Combine(dir,FileName(app));if(Safe(app,p,true))yield return new Item(app,Path.GetFullPath(p));}
   string[] children;try{children=Directory.GetDirectories(dir);}catch{continue;}
   foreach(string child in children){string name=Path.GetFileName(child);if(!skip.Contains(name)&&!name.StartsWith("$",StringComparison.Ordinal))queue.Enqueue(child);}
  }
 }
 static string Counts(IEnumerable<Item> rows){var l=rows.ToList();return Apps[0]+": "+l.Count(x=>x.App==Apps[0])+"  |  "+Apps[1]+": "+l.Count(x=>x.App==Apps[1]);}
 static IEnumerable<Item> Detect(){foreach(string app in Apps){var paths=new HashSet<string>(CI);
  paths.Add(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs",app,FileName(app)));
  paths.Add(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,FileName(app)));
  paths.Add(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory),FileName(app)));
  paths.Add(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),"Downloads",FileName(app)));
  paths.Add(CommandPath(Reg(RunKey,app)));paths.Add(CommandPath(Reg(Uninstall+"\\"+app,"UninstallString")));
  string dir=Reg(Uninstall+"\\"+app,"InstallLocation");if(!String.IsNullOrWhiteSpace(dir))paths.Add(Path.Combine(dir,FileName(app)));
  foreach(string drive in FixedRoots()){
   paths.Add(Path.Combine(drive,FileName(app)));
   paths.Add(Path.Combine(drive,app,FileName(app)));
   paths.Add(Path.Combine(drive,"Apps",app,FileName(app)));
   paths.Add(Path.Combine(drive,"Programs",app,FileName(app)));
   paths.Add(Path.Combine(drive,"Program Files",app,FileName(app)));
   paths.Add(Path.Combine(drive,"Program Files (x86)",app,FileName(app)));
  }
  foreach(string p in Live(app))paths.Add(p);
  foreach(string p in paths)if(Safe(app,p,true))yield return new Item(app,Path.GetFullPath(p));
 }}
 static bool Recycle(string app,string p,List<string> log){if(!File.Exists(p))return true;if(!Safe(app,p,true)){log.Add("Skipped unsafe path: "+p);return false;}try{FileSystem.DeleteFile(p,UIOption.OnlyErrorDialogs,RecycleOption.SendToRecycleBin,UICancelOption.ThrowException);if(File.Exists(p)){log.Add("File not removed: "+p);return false;}log.Add("Moved to Recycle Bin: "+p);return true;}catch(Exception e){log.Add("Could not remove "+p+": "+e.Message);return false;}}
 static bool Removed(string app,string command,HashSet<string> gone){string p=CommandPath(command);return Safe(app,p,false)&&(gone.Contains(Path.GetFullPath(p))||!File.Exists(p));}
 static void RegCleanup(string app,HashSet<string> gone,List<string> log){try{
  using(var run=Registry.CurrentUser.OpenSubKey(RunKey,true)){string entry=run==null?null:run.GetValue(app) as string;bool clear=entry==null||Removed(app,entry,gone);if(entry!=null&&clear){run.DeleteValue(app,false);log.Add("Startup removed: "+app);}if(clear)using(var a=Registry.CurrentUser.OpenSubKey(Approval,true))if(a!=null)a.DeleteValue(app,false);}
  string key=Uninstall+"\\"+app;if(CI.Equals(Reg(key,"DisplayName"),app)&&Removed(app,Reg(key,"UninstallString"),gone)){Registry.CurrentUser.DeleteSubKeyTree(key,false);log.Add("Installed apps entry removed: "+app);}
 }catch(Exception e){log.Add("Registry cleanup incomplete: "+e.Message);}
  string shortcut=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs),app+".lnk");
  try{if(File.Exists(shortcut)){Type t=Type.GetTypeFromProgID("WScript.Shell");if(t!=null){dynamic w=Activator.CreateInstance(t);dynamic l=w.CreateShortcut(shortcut);string target=l.TargetPath;if(Removed(app,"\""+target+"\"",gone)){FileSystem.DeleteFile(shortcut,UIOption.OnlyErrorDialogs,RecycleOption.SendToRecycleBin,UICancelOption.ThrowException);log.Add("Start shortcut removed: "+app);}Marshal.FinalReleaseComObject(l);Marshal.FinalReleaseComObject(w);}}}catch(Exception e){log.Add("Shortcut cleanup incomplete: "+e.Message);}
 }
 static void Restore(List<string> log){if(Apps.Any(Running)){log.Add("Another customization process is still running; taskbar left alone.");return;}IntPtr h=FindWindow("Shell_TrayWnd",null);if(h!=IntPtr.Zero)ShowWindow(h,5);IntPtr next=IntPtr.Zero;while((next=FindWindowEx(IntPtr.Zero,next,"Shell_SecondaryTrayWnd",null))!=IntPtr.Zero)ShowWindow(next,5);log.Add("Windows taskbar shown (Explorer not restarted).");}
 static List<string> Remove(List<Item> chosen){var log=new List<string>();var gone=new HashSet<string>(CI);foreach(var group in chosen.GroupBy(x=>x.App)){
  var live=Live(group.Key);var active=group.FirstOrDefault(c=>live.Contains(c.Path,CI));
  if(active!=null){try{using(var p=Process.Start(new ProcessStartInfo(active.Path,"--quit"){UseShellExecute=false,CreateNoWindow=true,WorkingDirectory=Path.GetDirectoryName(active.Path)}))if(p!=null)p.WaitForExit(12000);}catch(Exception e){log.Add("Graceful quit: "+e.Message);}for(int i=0;i<60&&Live(group.Key).Any(p=>group.Any(c=>CI.Equals(c.Path,p)));i++)Thread.Sleep(150);}
  foreach(var c in group){if(Live(c.App).Contains(c.Path,CI)||Running(c.App)&&Live(c.App).Count==0){log.Add("App may still be running; close it then retry: "+c.Path);continue;}if(Recycle(c.App,c.Path,log))gone.Add(c.Path);}
  RegCleanup(group.Key,gone,log);
 }Restore(log);log.Add("Settings, notes, credentials, source folders and other files are kept.");return log;}
 static int Test(string report){int n=0;Action<bool,string> check=(ok,label)=>{if(!ok)throw new Exception(label);n++;};string root=Path.Combine(Path.GetTempPath(),"DotaDesk-uninstaller-test-"+Guid.NewGuid().ToString("N"));Directory.CreateDirectory(root);string a=Path.Combine(root,"DotaDesk.exe"),b=Path.Combine(root,"smooth.exe"),c=Path.Combine(root,"keep.txt");File.WriteAllText(a,"test");File.WriteAllText(b,"test");File.WriteAllText(c,"keep");try{
  check(Safe("DotaDesk",a,true),"dota path");check(Safe("Smooth",b,true),"smooth path");check(!Safe("DotaDesk",b,true),"wrong app");check(!Safe("Smooth",c,true),"unrelated");check(!Safe("DotaDesk","DotaDesk.exe",true),"relative");check(!Safe("Smooth",@"\\server\share\smooth.exe",false),"UNC");check(!Safe("DotaDesk",Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),"DotaDesk.exe"),false),"system file");check(CommandPath("\""+a+"\" --uninstall")==a,"quote");check(CommandPath(b+" --quit")==b,"unquoted");check(CommandPath("noexe")==null,"malformed");var l=new List<string>();check(!Recycle("DotaDesk",b,l)&&File.Exists(b),"other app retained");check(!Recycle("Smooth",c,l)&&File.Exists(c),"other file retained");check(File.ReadAllText(c)=="keep","settings retained");check(Scan(new[]{root},20,2000).Any(x=>x.App=="DotaDesk"&&CI.Equals(x.Path,a)),"automatic search finds DotaDesk");check(Scan(new[]{root},20,2000).Any(x=>x.App=="Smooth"&&CI.Equals(x.Path,b)),"automatic search finds Smooth");check(Recycle("DotaDesk",a,l)&&!File.Exists(a),"selected fixture recycled");check(File.Exists(b)&&File.Exists(c),"nonselected fixtures remain");File.WriteAllText(report,"PASS "+n+" safety checks; no installed app or registry changed.");return 0;
 }catch(Exception e){File.WriteAllText(report,"FAIL "+e.Message);return 1;}finally{File.Delete(a);File.Delete(b);File.Delete(c);Directory.Delete(root,false);}}
 [STAThread]static int Main(string[] args){if(args.Length==2&&args[0]=="--self-test")return Test(args[1]);if(args.Length==2&&args[0]=="--detect-report"){var fast=Detect().ToList();var missing=new HashSet<string>(Apps.Where(app=>!fast.Any(c=>c.App==app)),CI);var rows=fast.Concat(missing.Count==0?Enumerable.Empty<Item>():Scan(SearchRoots(),20000,25000).Where(x=>missing.Contains(x.App))).GroupBy(x=>x.Path,CI).Select(g=>g.First()).ToList();File.WriteAllLines(args[1],new[]{Counts(rows)}.Concat(rows.Select(x=>x.ToString())));return 0;}Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);
  var f=new Form{Text="DotaDesk / Smooth Uninstaller 1.1",Width=790,Height=520,MinimumSize=new System.Drawing.Size(670,440),StartPosition=FormStartPosition.CenterScreen};
  var head=new Label{Text="Remove DotaDesk or Smooth",Font=new System.Drawing.Font("Segoe UI",18,System.Drawing.FontStyle.Bold),AutoSize=true,Location=new System.Drawing.Point(16,14)};
  var info=new Label{Text="Choose the exact copies to remove, including portable copies.\r\nPersonal settings are kept. Executables go to the Recycle Bin.",AutoSize=true,Location=new System.Drawing.Point(18,58)};
  var list=new CheckedListBox{Left=18,Top=106,Width=735,Height=220,Anchor=AnchorStyles.Top|AnchorStyles.Bottom|AnchorStyles.Left|AnchorStyles.Right,CheckOnClick=true,HorizontalScrollbar=true};
  var status=new Label{Text="Detecting installed and portable copies...",AutoSize=true,Left=18,Top=310,Anchor=AnchorStyles.Bottom|AnchorStyles.Left};
  list.Height=198;
  var scanBusy=false;
  Action<Item> add=(c)=>{if(!list.Items.Cast<Item>().Any(x=>CI.Equals(x.Path,c.Path)))list.Items.Add(c,false);};
  Action refresh=()=>{
   if(scanBusy)return;
   scanBusy=true;list.Items.Clear();foreach(var c in Detect())add(c);var missing=new HashSet<string>(Apps.Where(app=>!list.Items.Cast<Item>().Any(c=>c.App==app)),CI);if(missing.Count==0){scanBusy=false;status.Text=Counts(list.Items.Cast<Item>())+"  |  Detected automatically.";return;}
   status.Text=Counts(list.Items.Cast<Item>())+"  |  Searching local drives...";
   ThreadPool.QueueUserWorkItem(state=>{
    try{foreach(var c in Scan(SearchRoots(),20000,25000).Where(x=>missing.Contains(x.App))){var result=c;if(f.IsDisposed||!f.IsHandleCreated)return;f.BeginInvoke((Action)(()=>{add(result);status.Text=Counts(list.Items.Cast<Item>())+"  |  Searching...";}));}}
    catch{}finally{try{if(!f.IsDisposed&&f.IsHandleCreated)f.BeginInvoke((Action)(()=>{scanBusy=false;status.Text=Counts(list.Items.Cast<Item>())+"  |  Search finished. Use Find for unusual locations.";}));}catch{}}
   });
  };
  var scan=new Button{Text="Refresh",Left=18,Top=340,Width=105,Height=34,Anchor=AnchorStyles.Bottom|AnchorStyles.Left};
  var d=new Button{Text="Find DotaDesk.exe",Left=131,Top=340,Width=160,Height=34,Anchor=AnchorStyles.Bottom|AnchorStyles.Left};
  var s=new Button{Text="Find smooth.exe",Left=300,Top=340,Width=153,Height=34,Anchor=AnchorStyles.Bottom|AnchorStyles.Left};
  Action<string> browse=(app)=>{using(var b=new OpenFileDialog{Title="Select "+FileName(app),Filter=FileName(app)+"|"+FileName(app),CheckFileExists=true})if(b.ShowDialog(f)==DialogResult.OK){if(!Safe(app,b.FileName,true)){MessageBox.Show(f,"Not a supported local executable.");return;}for(int i=0;i<list.Items.Count;i++)if(CI.Equals(((Item)list.Items[i]).Path,b.FileName)){list.SetItemChecked(i,true);return;}list.Items.Add(new Item(app,Path.GetFullPath(b.FileName)),true);}};
  scan.Click+=(o,e)=>refresh();d.Click+=(o,e)=>browse("DotaDesk");s.Click+=(o,e)=>browse("Smooth");
  var remove=new Button{Text="Uninstall selected",Left=18,Top=390,Width=180,Height=40,Anchor=AnchorStyles.Bottom|AnchorStyles.Left};
  var restore=new Button{Text="Restore taskbar only",Left=206,Top=390,Width=180,Height=40,Anchor=AnchorStyles.Bottom|AnchorStyles.Left};
  restore.Click+=(o,e)=>{var l=new List<string>();Restore(l);MessageBox.Show(f,String.Join("\n",l),"Taskbar");};
  remove.Click+=(o,e)=>{var selected=list.CheckedItems.Cast<Item>().ToList();if(selected.Count==0){MessageBox.Show(f,"Select a copy, or use Find for a portable file.");return;}if(MessageBox.Show(f,"Close and remove ONLY these copies?\n\n"+String.Join("\n",selected.Select(x=>x.Path))+"\n\nMatching startup and Installed apps entries will be removed when safe. Personal data is kept.","Confirm uninstall",MessageBoxButtons.YesNo,MessageBoxIcon.Warning,MessageBoxDefaultButton.Button2)!=DialogResult.Yes)return;f.UseWaitCursor=true;remove.Enabled=false;try{MessageBox.Show(f,String.Join("\n",Remove(selected)),"Uninstall result");}finally{f.UseWaitCursor=false;remove.Enabled=true;refresh();}};
  var footer=new Label{Text="Current-user removal | No administrator privileges required for normal installations",AutoSize=true,Left=18,Top=446,Anchor=AnchorStyles.Bottom|AnchorStyles.Left};
  f.Controls.AddRange(new Control[]{head,info,list,status,scan,d,s,remove,restore,footer});f.Shown+=(o,e)=>refresh();Application.Run(f);return 0;
 }
}
