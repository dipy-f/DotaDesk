# Right-display dock-mode regression tests

These development-only C# harnesses use the existing local DotaDesk control interface and temporary Windows test forms. Build each file separately using the .NET Framework x64 C# compiler with System.Windows.Forms and System.Drawing.

DockModeCheck creates a maximized form on the rightmost display, temporarily toggles Integrated screen / floating dock through the DotaDesk host, compares the monitor work area and visible maximized frame in both modes, and restores the original setting.

MultiScreenCheck uses a borderless test form on the rightmost display. Run without arguments for the current Hide configuration, or with the argument overlay after selecting the Overlay preference. It checks the DotaDesk visual and input windows per display, and checks their z-order above the right fullscreen window in Overlay mode. The form closes automatically. An exit code 4 means the controlled form did not acquire the expected foreground or top position, not an application failure. These tests do not run a real game or inspect other applications' content.