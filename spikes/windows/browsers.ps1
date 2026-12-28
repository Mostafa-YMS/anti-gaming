# Tells each browser where the helper is (your user only), then plays the part of the app until you close the window.
$name = 'local.antigaming.spike'
$keys = @{ chrome = 'Google\Chrome'; edge = 'Microsoft\Edge'; brave = 'BraveSoftware\Brave-Browser'; firefox = 'Mozilla' }
foreach ($k in $keys.Keys) {
  $bat = Join-Path $PSScriptRoot "host-$k.bat"
  "@echo off`r`npowershell -NoProfile -ExecutionPolicy Bypass -File `"%~dp0host.ps1`" -Browser $k" | Set-Content -Encoding Ascii $bat
  $m = @{ name = $name; description = 'Anti Gaming test'; path = $bat; type = 'stdio' }
  if ($k -eq 'firefox') { $m.allowed_extensions = @('spike@antigaming.local') } else { $m.allowed_origins = @('chrome-extension://lfdmpfpjjdjfphfnpeabgmkepknkljjm/') }
  $json = Join-Path $PSScriptRoot "host-$k.json"; [IO.File]::WriteAllText($json, ($m | ConvertTo-Json))
  $reg = "HKCU:\Software\$($keys[$k])\NativeMessagingHosts\$name"
  [void](New-Item -Force $reg); Set-ItemProperty $reg '(default)' $json
}
Write-Host "Ready. Now add the extension in each browser (see README). Close this window when you are done."
while ($true) {
  $p = New-Object IO.Pipes.NamedPipeServerStream 'antigaming-spike', 'Out'
  $p.WaitForConnection(); $w = New-Object IO.StreamWriter $p
  try { $w.Write('ok'); $w.Flush(); $p.WaitForPipeDrain() } catch {} finally { $p.Dispose() }
  Write-Host "$(Get-Date -Format T) a browser reached the app"
}
