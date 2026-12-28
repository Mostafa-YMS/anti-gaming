# The helper the browser starts: read one message, ask the stand-in app over a named pipe, reply.
param([string]$Browser)
$in = [Console]::OpenStandardInput(); $out = [Console]::OpenStandardOutput()
$b = New-Object byte[] 4; [void]$in.Read($b, 0, 4)
$len = [BitConverter]::ToInt32($b, 0); $m = New-Object byte[] $len; [void]$in.Read($m, 0, $len)
try {
  $p = New-Object IO.Pipes.NamedPipeClientStream '.', 'antigaming-spike', 'In'; $p.Connect(3000)
  $service = (New-Object IO.StreamReader $p).ReadToEnd().Trim(); $p.Dispose()
} catch { $service = "unreachable: $($_.Exception.Message)" }
"$(Get-Date -Format s) extension link | started through: $Browser | app says: $service" | Add-Content (Join-Path $PSScriptRoot 'results.txt')
$r = [Text.Encoding]::UTF8.GetBytes((@{ service = $service; startedFrom = $Browser } | ConvertTo-Json -Compress))
$out.Write([BitConverter]::GetBytes($r.Length), 0, 4); $out.Write($r, 0, $r.Length); $out.Flush()
