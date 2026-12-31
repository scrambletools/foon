$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force shots | Out-Null
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type -ReferencedAssemblies System.Drawing, System.Drawing.Common, System.Drawing.Primitives, System.Collections, System.Console, System.Runtime.InteropServices, System.Diagnostics.Process, System.ComponentModel.Primitives @'
using System;
using System.Runtime.InteropServices;
public static class Win {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct DEVMODE {
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmDeviceName;
        public short dmSpecVersion, dmDriverVersion, dmSize, dmDriverExtra; public int dmFields;
        public int dmPositionX, dmPositionY, dmDisplayOrientation, dmDisplayFixedOutput;
        public short dmColor, dmDuplex, dmYResolution, dmTTOption, dmCollate;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmFormName;
        public short dmLogPixels; public int dmBitsPerPel, dmPelsWidth, dmPelsHeight, dmDisplayFlags, dmDisplayFrequency;
        public int a, b, c, d, e, f, g, h;
    }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern bool EnumDisplaySettingsW(string device, int mode, ref DEVMODE dm);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int ChangeDisplaySettingsW(ref DEVMODE dm, int flags);
    public static string Biggest(int width, int height) {
        var dm = new DEVMODE(); dm.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE));
        var all = "";
        for (int i = 0; EnumDisplaySettingsW(null, i, ref dm); i++) {
            all += dm.dmPelsWidth + "x" + dm.dmPelsHeight + " ";
        }
        EnumDisplaySettingsW(null, -1, ref dm);
        dm.dmPelsWidth = width; dm.dmPelsHeight = height; dm.dmFields = 0x180000;
        return all + "-> " + ChangeDisplaySettingsW(ref dm, 0);
    }
    [StructLayout(LayoutKind.Sequential)] public struct SetDpi { public int type, size; public uint low; public int high; public uint id; public int scale; }
    [StructLayout(LayoutKind.Sequential)] public struct GetDpi { public int type, size; public uint low; public int high; public uint id; public int min, cur, max; }
    [DllImport("user32.dll")] static extern int GetDisplayConfigBufferSizes(uint flags, out uint paths, out uint modes);
    [DllImport("user32.dll")] static extern int QueryDisplayConfig(uint flags, ref uint paths, byte[] path, ref uint modes, byte[] mode, IntPtr topology);
    [DllImport("user32.dll")] static extern int DisplayConfigSetDeviceInfo(ref SetDpi info);
    [DllImport("user32.dll")] static extern int DisplayConfigGetDeviceInfo(ref GetDpi info);
    public static string Scale(int steps) {
        uint p, m; GetDisplayConfigBufferSizes(2, out p, out m);
        var paths = new byte[p * 72]; var modes = new byte[m * 64];
        int q = QueryDisplayConfig(2, ref p, paths, ref m, modes, IntPtr.Zero);
        var g = new GetDpi { type = -3, size = Marshal.SizeOf(typeof(GetDpi)), low = BitConverter.ToUInt32(paths, 0), high = BitConverter.ToInt32(paths, 4), id = BitConverter.ToUInt32(paths, 8) };
        int r = DisplayConfigGetDeviceInfo(ref g);
        var s = new SetDpi { type = -4, size = Marshal.SizeOf(typeof(SetDpi)), low = g.low, high = g.high, id = g.id, scale = Math.Min(steps, g.max) };
        return "query " + q + " get " + r + " min " + g.min + " cur " + g.cur + " max " + g.max + " set " + DisplayConfigSetDeviceInfo(ref s);
    }
    public struct RECT { public int l, t, r, b; }
    public delegate bool Each(IntPtr w, IntPtr p);
    [DllImport("user32.dll")] public static extern bool EnumWindows(Each e, IntPtr p);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr w, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr w, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr w, int how);
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, int d, IntPtr e);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
    public static IntPtr Of(uint pid) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((w, p) => { uint o; GetWindowThreadProcessId(w, out o); RECT r; GetWindowRect(w, out r);
            if (o == pid && IsWindowVisible(w) && r.r - r.l > 200) { found = w; return false; } return true; }, IntPtr.Zero);
        return found;
    }
}
'@
[Win]::SetProcessDpiAwarenessContext([IntPtr]-4) | Out-Null
[Win]::Biggest(1920, 1080)
Start-Sleep 2
[Win]::Scale(9)
Start-Sleep 2

$config = Join-Path $env:APPDATA 'foon'
New-Item -ItemType Directory -Force $config | Out-Null
@'
call-name = "Studio"
appearance = "dark"
system-accent = false
animations = false
'@ | Set-Content (Join-Path $config 'foon.toml')

$area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
"screen $($area.Width)x$($area.Height)"
function Shot([string] $name) {
    $bitmap = [System.Drawing.Bitmap]::new($area.Width, $area.Height)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen(0, 0, 0, 0, $bitmap.Size)
    $bitmap.Save((Join-Path $PWD "shots/$name.png"))
    $graphics.Dispose(); $bitmap.Dispose()
}
Shot '0-desktop'

$foon = Join-Path $env:LOCALAPPDATA 'Programs\foon\foon.exe'
$run = Start-Process $foon -PassThru -RedirectStandardError shots/foon.log
foreach ($i in 1..30) { Start-Sleep 1; $window = [Win]::Of($run.Id); if ($window -ne [IntPtr]::Zero) { break } }
Start-Sleep 5
Shot '1-started'
$r = [Win+RECT]::new(); [Win]::GetWindowRect($window, [ref] $r) | Out-Null
$scale = [Win]::GetDpiForWindow($window) / 96
"window $($r.l),$($r.t) $($r.r - $r.l)x$($r.b - $r.t) scale $scale exited $($run.HasExited)"
function Click([double] $x, [double] $y) {
    $r = [Win+RECT]::new(); [Win]::GetWindowRect($window, [ref] $r) | Out-Null
    [Win]::SetCursorPos($r.l + $x * $scale, $r.t + $y * $scale) | Out-Null
    Start-Sleep -Milliseconds 300
    [Win]::mouse_event(2, 0, 0, 0, 0); Start-Sleep -Milliseconds 80; [Win]::mouse_event(4, 0, 0, 0, 0)
    Start-Sleep 2
}
[Win]::SetForegroundWindow($window) | Out-Null
Click 344 36
Shot '2-settings'
