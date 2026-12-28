# Shows a test popup 3 times while you play. It never touches the game.
Add-Type -AssemblyName PresentationFramework
Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices;
public static class Win {
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("shell32.dll")] public static extern int SHQueryUserNotificationState(out int state);
}
"@
$log = Join-Path $PSScriptRoot 'results.txt'
function Front { $s = New-Object Text.StringBuilder 256; [void][Win]::GetWindowText([Win]::GetForegroundWindow(), $s, 256); $s.ToString() }
Write-Host "Start your game now and keep it full screen."
Write-Host "Popups come after 45, 75 and 105 seconds. Each stays for 10 seconds."
foreach ($n in 1..3) {
  Start-Sleep -Seconds $(if ($n -eq 1) { 45 } else { 20 })
  $state = 0; [void][Win]::SHQueryUserNotificationState([ref]$state)   # 3 means exclusive full screen
  $before = Front
  $w = New-Object Windows.Window
  $w.Title = "Anti Gaming popup test"; $w.Width = 460; $w.Height = 220; $w.WindowStyle = 'None'
  $w.Topmost = $true; $w.WindowStartupLocation = 'CenterScreen'; $w.ShowInTaskbar = $false
  $w.ShowActivated = ($n -ne 1)      # popup 1 stays quietly on top, popups 2 and 3 also ask for the keyboard
  $t = New-Object Windows.Controls.TextBlock
  $t.Text = "Popup $n of 3`nCan you see this over the game?"; $t.FontSize = 22; $t.TextAlignment = 'Center'; $t.VerticalAlignment = 'Center'
  $w.Content = $t
  $w.Add_ContentRendered({
    if ($n -ne 1) { [void][Win]::SetForegroundWindow((New-Object Windows.Interop.WindowInteropHelper $w).Handle) }
    [Media.SystemSounds]::Exclamation.Play()
  })
  $timer = New-Object Windows.Threading.DispatcherTimer; $timer.Interval = [TimeSpan]::FromSeconds(10)
  $script:after = ''
  $timer.Add_Tick({ $script:after = Front; $timer.Stop(); $w.Close() }); $timer.Start()
  [void]$w.ShowDialog()
  "$(Get-Date -Format s) popup $n | screen state $state | in front before: $before | in front after: $script:after" | Add-Content $log
}
Write-Host "Done. Which popups did you see: 1, 2, 3? Did the game minimise?"
