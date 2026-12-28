# Removes everything the tests added. Delete this folder afterwards.
foreach ($k in 'Google\Chrome', 'Microsoft\Edge', 'BraveSoftware\Brave-Browser', 'Mozilla') {
  Remove-Item "HKCU:\Software\$k\NativeMessagingHosts\local.antigaming.spike" -ErrorAction SilentlyContinue
}
Remove-Item -Recurse (Join-Path $env:ProgramData 'AntiGamingTest') -ErrorAction SilentlyContinue
Remove-Item (Join-Path $PSScriptRoot 'host-*.bat'), (Join-Path $PSScriptRoot 'host-*.json') -ErrorAction SilentlyContinue
Write-Host "Removed. Take the test extension out of each browser, then delete this folder."
