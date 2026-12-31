#Requires -Version 7
# Test dark and light backing windows without writing the system wallpaper or its history.
[CmdletBinding()]
param(
    [string]$Example = "$PSScriptRoot/../target/debug/examples/material_probe.exe"
)
$ErrorActionPreference = 'Stop'
$probe = (Resolve-Path -LiteralPath $Example).Path
$folder = (New-Item -ItemType Directory -Force -Path "$PSScriptRoot/../target/visual/desktop").FullName

Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class ElegantDesktop {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int L,T,R,B; }
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X,Y; }
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref Point pt);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out Rect rect);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point pt);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out int pid);
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr ctx);
    public static Rect Client(IntPtr h) {
        Point origin = new Point();
        if (GetForegroundWindow() != h || !GetClientRect(h,out var area) ||
            !ClientToScreen(h,ref origin) || area.R < 100 || area.B < 100)
            throw new InvalidOperationException("Keep the test window in the foreground");
        foreach(int x in new int[]{24,area.R/2,area.R-24})
            foreach(int y in new int[]{24,area.B/2,area.B-24})
                if (WindowFromPoint(new Point { X = x+origin.X, Y = y+origin.Y }) != h)
                    throw new InvalidOperationException("An unrelated window occludes the probe");
        area.L = origin.X; area.T = origin.Y;
        return area;
    }
}
'@

function Save-ProbeClient([IntPtr]$Handle, [string]$File) {
    $ownerId = 0
    [void][ElegantDesktop]::GetWindowThreadProcessId($Handle, [ref]$ownerId)
    if ((Get-Process -Id $ownerId).Path -ne $probe) { throw 'Unexpected window owner' }
    $r = [ElegantDesktop]::Client($Handle)
    $bitmap = [Drawing.Bitmap]::new($r.R, $r.B)
    try {
        $g = [Drawing.Graphics]::FromImage($bitmap)
        try {
            $g.CopyFromScreen($r.L, $r.T, 0, 0, $bitmap.Size)
        } finally { $g.Dispose() }
        $after = [ElegantDesktop]::Client($Handle)
        if (!$r.Equals($after)) { throw 'Window moved during capture' }
        $bitmap.Save($File, [Drawing.Imaging.ImageFormat]::Png)
    } finally { $bitmap.Dispose() }
}

function Invoke-Probe([string]$Tag) {
    $flags = if ($Tag -eq 'backing-dark') { @('--dark-backing') } else { @() }
    $captures = @{}
    & $probe @flags | ForEach-Object {
        if ($_ -match '^SAMPLE ((?:light|dark)-(?:Solid|Mica|MicaAlt|Acrylic)) (\d+)$') {
            $sample = $Matches[1]
            Save-ProbeClient ([IntPtr]::new([long]$Matches[2])) (Join-Path $folder "$Tag-$sample.png")
            $captures[$sample] = $true
        }
    }
    if ($LASTEXITCODE -or $captures.Count -ne 8) { throw "Incomplete $Tag material run" }
    Write-Output "$Tag backing, 8 native captures"
}

$previousDpi = [ElegantDesktop]::SetThreadDpiAwarenessContext([IntPtr]::new(-4))
try {
    Invoke-Probe backing-light
    Invoke-Probe backing-dark
} finally {
    [void][ElegantDesktop]::SetThreadDpiAwarenessContext($previousDpi)
}
