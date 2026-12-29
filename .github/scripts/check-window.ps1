# Launches the app, asks Windows whether its window is open, and saves a screenshot.
# Usage: check-window.ps1 <binary> <screenshot.png>
param([string]$Binary, [string]$Screenshot)
$ErrorActionPreference = 'Stop'

$app = Start-Process -FilePath $Binary -PassThru
try {
    $deadline = (Get-Date).AddSeconds(30)
    do {
        Start-Sleep -Milliseconds 250
        $app.Refresh()
        if ($app.HasExited) { throw "app exited with code $($app.ExitCode) before opening a window" }
    } until ($app.MainWindowTitle -eq 'File Manager' -or (Get-Date) -gt $deadline)
    if ($app.MainWindowTitle -ne 'File Manager') { throw 'no window appeared within 30s' }
    Write-Host "window $($app.MainWindowHandle) is on screen"

    Start-Sleep -Seconds 2 # let the first frame land, and catch a crash right after opening
    $app.Refresh()
    if ($app.HasExited) { throw 'app exited after opening its window' }

    try {
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $bitmap = New-Object System.Drawing.Bitmap $screen.Width, $screen.Height
        [System.Drawing.Graphics]::FromImage($bitmap).CopyFromScreen($screen.Location, [System.Drawing.Point]::Empty, $screen.Size)
        $bitmap.Save($Screenshot, [System.Drawing.Imaging.ImageFormat]::Png)
    } catch {
        Write-Warning "could not take a screenshot: $_"
    }
} finally {
    if (-not $app.HasExited) { $app.Kill() }
}
