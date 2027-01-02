param([switch]$Remove)
$ErrorActionPreference = 'Stop'
$path = $PROFILE.CurrentUserCurrentHost
$exe = Join-Path $PSScriptRoot 'cf-unwrapper-mcp.exe'
$marker = '# cf-unwrapper-mcp startup'
$exists = Test-Path -LiteralPath $path -PathType Leaf
$encoding = [Text.UTF8Encoding]::new($true, $true)
$text = ''
if ($exists) {
    $reader = [IO.StreamReader]::new($path, $encoding, $true)
    try {
        $text = $reader.ReadToEnd()
        $encoding = $reader.CurrentEncoding
    } finally { $reader.Dispose() }
}
$pattern = '(?m)^# cf-unwrapper-mcp startup\r?\n[^\r\n]*\r?\n# end cf-unwrapper-mcp\r?\n?'
$next = $text -replace $pattern, ''
if ($next.Contains($marker)) { throw "Check the existing startup block in $path" }
if (!$Remove) {
    if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Missing $exe" }
    $quoted = "'" + $exe.Replace("'", "''") + "'"
    $line = 'if ($Host.Name -eq "ConsoleHost" -and [Environment]::GetCommandLineArgs().Length -eq 1 -and ![Console]::IsInputRedirected -and ![Console]::IsOutputRedirected -and (Test-Path -LiteralPath {0} -PathType Leaf)) {{ & {0} shell }}' -f $quoted
    if ($next.Length -and !$next.EndsWith("`n")) { $next += "`r`n" }
    $next += "$marker`r`n$line`r`n# end cf-unwrapper-mcp`r`n"
}
if ($next -ceq $text) { return }
if ($exists) { [IO.File]::Copy($path, "$path.$([Guid]::NewGuid()).bak") }
[void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($path))
[IO.File]::WriteAllText($path,$next,$encoding)
Write-Output $path
