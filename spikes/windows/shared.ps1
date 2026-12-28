# Adds 1 to Windows' number in the shared file and keeps Ubuntu's number.
$dir = Join-Path $env:ProgramData 'AntiGamingTest'; $file = Join-Path $dir 'shared.json'
[void](New-Item -ItemType Directory -Force $dir)
$d = if (Test-Path $file) { Get-Content $file -Raw | ConvertFrom-Json } else { [pscustomobject]@{ windows = 0; ubuntu = 0; last = '' } }
$d.windows++; $d | Add-Member -Force last ("windows " + (Get-Date -Format s))
[IO.File]::WriteAllText("$file.new", ($d | ConvertTo-Json -Compress))
Move-Item -Force "$file.new" $file
$fast = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power' -ErrorAction SilentlyContinue).HiberbootEnabled
$drives = Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' | ForEach-Object { "$($_.DeviceID) $($_.VolumeName) $($_.FileSystem) $([math]::Round($_.Size/1GB)) GB" }
$out = "$(Get-Date -Format s) shared file: $(Get-Content $file -Raw) | Fast Startup setting: $fast | drives: $($drives -join '; ')"
$out | Add-Content (Join-Path $PSScriptRoot 'results.txt'); Write-Host $out
