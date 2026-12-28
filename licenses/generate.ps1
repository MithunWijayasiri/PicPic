#Requires -Version 7.4
# Rewrites the part of THIRD-PARTY-NOTICES.txt below its "generated" line from Cargo.lock. CI fails when the result
# differs from the committed file. The text above that line is written by hand.
#   cargo install cargo-about --locked --version 0.9.3
#   pwsh licenses/generate.ps1
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-StrictMode -Version Latest

$aboutVersion = '0.9.3' # Also in .github/workflows/ci.yml.
$marker = '----- generated -----'
# The crates that carry C code or libraries. Skia's licenses are in the hand-written part, AWS-LC's and libwebp's are
# added below, windows_x86_64_msvc holds only import libraries.
$nativeCrates = 'aws-lc-sys', 'libwebp-sys', 'skia-bindings', 'windows_x86_64_msvc'

Set-Location (Split-Path $PSScriptRoot -Parent)
$notices = Join-Path $PWD 'THIRD-PARTY-NOTICES.txt'

function Format-Text([string]$text) {
    (($text -replace "`r", '' -replace "`f", '' -split "`n" | ForEach-Object TrimEnd) -join "`n").Trim("`n")
}

# Ordinal order everywhere: culture order differs between machines.
function New-Map { , [Collections.Generic.SortedDictionary[string, object]]::new([StringComparer]::Ordinal) }

function Add-User($map, [string]$key, [string]$user) {
    if (-not $map.ContainsKey($key)) { $map[$key] = [Collections.Generic.SortedSet[string]]::new([StringComparer]::Ordinal) }
    $null = $map[$key].Add($user)
}

$found = cargo about --version
if ($found -ne "cargo-about $aboutVersion") { throw "cargo-about $aboutVersion is needed, found: $found" }

# Fetch once, then stay offline: the text comes from the crates' own files, the same on every machine.
cargo fetch --locked

# What is linked into the exe: no dev or build dependencies, and no proc macros, which only run in the compiler.
$shipped = New-Map
cargo tree --frozen -p picpic --target x86_64-pc-windows-msvc -e 'normal,no-proc-macro' --prefix none -f '{p}' |
    ForEach-Object {
        $name, $version = ($_ -split ' ')[0, 1]
        if ($name -and $name -notin 'picpic', 'viewer-core') { $shipped["$name $($version.TrimStart('v'))"] = $null }
    }

$json = New-TemporaryFile
cargo about generate --format json --frozen --fail -c licenses/about.toml -m app/Cargo.toml -o $json
$about = Get-Content $json -Raw | ConvertFrom-Json -Depth 100
Remove-Item $json

$crates = New-Map
foreach ($entry in $about.crates) {
    $key = "$($entry.package.name) $($entry.package.version)"
    if ($shipped.ContainsKey($key)) { $crates[$key] = $entry.package }
}
$missing = $shipped.Keys | Where-Object { -not $crates.ContainsKey($_) }
if ($missing) { throw "cargo-about does not list: $missing" }

function Get-CrateDir([string]$name) {
    $package = @($crates.Values | Where-Object name -EQ $name)
    if ($package.Count -ne 1) { throw "expected one version of $name, found $($package.Count): update generate.ps1" }
    Split-Path $package[0].manifest_path
}

foreach ($package in $crates.Values) {
    if ($package.name -in $nativeCrates) { continue }
    $code = Get-ChildItem (Split-Path $package.manifest_path) -Recurse -File |
        Where-Object Extension -In '.c', '.cc', '.cpp', '.asm', '.s', '.lib', '.a' | Select-Object -First 1
    if ($code) { throw "$($package.name) carries C code ($($code.Name)): add its licenses, then list it in `$nativeCrates" }
}

# Updating Skia can change the libraries inside it and their versions: section 6 is by hand.
$hand = (Get-Content $notices -Raw) -replace "`r", ''
$end = $hand.IndexOf("`n$marker`n")
if ($end -lt 0) { throw "no '$marker' line in $notices" }
$hand = $hand.Substring(0, $end + $marker.Length + 2)
$skia = @($crates.Values | Where-Object name -EQ 'skia-bindings').version
if (-not $hand.Contains("skia-bindings $skia")) {
    throw "Skia is now skia-bindings $skia`: check section 6 of $notices against its libraries"
}

# Where cargo-about only has a license's standard text, the crate's own license files take its place, if it has any:
# they name the copyright holders. AWS-LC's file is added whole below.
$texts = New-Map
$files = New-Map
$covered = @{}
foreach ($license in $about.licenses) {
    foreach ($use in $license.used_by) {
        $key = "$($use.crate.name) $($use.crate.version)"
        if (-not $crates.ContainsKey($key)) { continue }
        $covered[$key] = $true
        $own = @()
        if (-not $license.source_path) {
            if ($use.crate.name -eq 'aws-lc-sys') { continue }
            $own = @(Get-ChildItem (Split-Path $use.crate.manifest_path) -File |
                    Where-Object Name -Match '^(licen[cs]e|copying|notice|copyright|unlicense)')
        }
        if (@($own | Where-Object Name -Match '^(licen[cs]e|copying|unlicense)')) {
            foreach ($file in $own) { Add-User $files (Format-Text (Get-Content $file.FullName -Raw)) $key }
        } else {
            Add-User $texts "$($license.name)`n$(Format-Text $license.text)" $key
        }
    }
}
$uncovered = $crates.Keys | Where-Object { -not $covered[$_] -and $crates[$_].license -notmatch 'LicenseRef-Slint' }
if ($uncovered) { throw "no license text for: $uncovered" }

$out = [Text.StringBuilder]::new($hand)
function Add-Line([string]$line = '') { $null = $out.Append($line).Append("`n") }
function Add-Section([string]$title, $users, [string]$text) {
    Add-Line
    Add-Line ('-' * 80)
    Add-Line $title
    if ($users) { Add-Line "Used by: $($users -join ', ')" }
    Add-Line ('-' * 80)
    Add-Line
    Add-Line $text
}

Add-Line
Add-Line 'Crates: name and version, license, authors'
Add-Line
foreach ($key in $crates.Keys) {
    $package = $crates[$key]
    $license = if ($package.license) { $package.license } else { 'see the license texts' }
    $authors = ($package.authors -replace '\s*<[^>]*>') -join ', '
    Add-Line (@($key, $license, $authors).Where({ $_ }) -join ' | ')
}

foreach ($key in $texts.Keys) {
    $name, $text = $key -split "`n", 2
    Add-Section $name $texts[$key] $text
}
foreach ($text in $files.Keys) { Add-Section 'License file of the crate' $files[$text] $text }

$slint = Join-Path (Get-CrateDir 'i-slint-common') 'LICENSES/LicenseRef-Slint-Royalty-free-2.0.md'
Add-Section 'Slint Royalty-free Desktop, Mobile, and Web Applications License' $null (Format-Text (Get-Content $slint -Raw))

$awsLc = Get-CrateDir 'aws-lc-sys'
Add-Section 'AWS-LC, compiled by aws-lc-sys' $null (Format-Text (Get-Content (Join-Path $awsLc 'LICENSE') -Raw))
$webp = Join-Path (Get-CrateDir 'libwebp-sys') 'vendor'
foreach ($file in 'COPYING', 'PATENTS') {
    Add-Section "libwebp, compiled by libwebp-sys: $file" $null (Format-Text (Get-Content (Join-Path $webp $file) -Raw))
}

[IO.File]::WriteAllText($notices, $out.ToString())
"wrote $($crates.Count) crates to $notices"
