# DotaDesk / Smooth Uninstaller 1.1

A standalone Windows tool for removing the current-user installed or portable copies of DotaDesk and Smooth. The original program is not required to be registered in Control Panel. Download `DotaDesk-Uninstaller.exe` from the DotaDesk release assets, open it, select the exact paths, and confirm **Uninstall selected**. Version 1.1 detects active, installed and common portable copies automatically on local fixed drives. If one is missing it searches accessible folders in the background (up to 25 seconds), and reports how many matching copies were found. Known installed copies are shown immediately. If a portable copy is still not detected, use Find DotaDesk.exe or Find smooth.exe. You can select both products. No additional software is needed on normal Windows 11 installations (.NET Framework 4.x).

The tool asks a selected running copy to quit gracefully, moves selected executables to the Recycle Bin, clears only matching current-user startup and uninstall entries and Start menu shortcuts, and shows the Windows taskbar after both customization apps are closed. User settings, credentials, notes, source folders and unrelated files are not deleted. Locked files and inaccessible process paths are not force-deleted; close the app and try again. If another customization app is running, taskbar restoration is left to it. The tool does not remove files belonging to another Windows user, bypass security prompts or request admin access. A portable executable might have supporting files in its folder; these are preserved intentionally. The executable is not Authenticode-signed; do not disable Windows protections. Source is provided under GPL-3.0-only, see the repository LICENSE.

Build on Windows with the .NET Framework 4.x compiler (`csc.exe`):

```
csc /nologo /target:winexe /platform:anycpu /optimize+ /reference:System.Windows.Forms.dll /reference:System.Drawing.dll /reference:Microsoft.VisualBasic.dll /reference:Microsoft.CSharp.dll /out:DotaDesk-Uninstaller.exe Uninstaller.cs
```

Run `DotaDesk-Uninstaller.exe --self-test safety-report.txt` to exercise path restrictions and isolated disposable-file deletion. This does not alter installed applications or registry entries.

## بالعربي
حمّل DotaDesk-Uninstaller.exe، افتحه واختر البرنامج أو البرنامجين، ثم اضغط Uninstall selected. إذا ما ظهر البرنامج اضغط Find واختر ملف EXE الصحيح. الأداة تحفظ الإعدادات والملفات الشخصية، وما تحذف أي مجلد كامل. استرجاع شريط ويندوز متاح من Restore taskbar only بعد إغلاق التطبيقين.