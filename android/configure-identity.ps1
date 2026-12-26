[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Main,
    [Parameter(Mandatory)][string]$GradlePath
)
$ErrorActionPreference = 'Stop'
$androidNamespace = 'http://schemas.android.com/apk/res/android'
$gradle = (Get-Content -LiteralPath $GradlePath -Raw).Replace("`r`n", "`n")
$begin = '    // Saksham build identity begin'
$end = '    // Saksham build identity end'
$hasBegin = $gradle.Contains($begin)
$hasEnd = $gradle.Contains($end)
$managed = '(?ms)^    // Saksham build identity begin\n.*?^    // Saksham build identity end\n'
if ($hasBegin -or $hasEnd) {
    if ([regex]::Matches($gradle, [regex]::Escape($begin)).Count -ne 1 -or
        [regex]::Matches($gradle, [regex]::Escape($end)).Count -ne 1 -or
        [regex]::Matches($gradle, $managed).Count -ne 1) {
        throw 'Gradle identity markers changed; review the generated template.'
    }
    $gradle = [regex]::Replace($gradle, $managed, '')
}
if ([regex]::Matches($gradle, 'namespace\s*=\s*"org\.saksham\.learn"').Count -ne 1 -or
    [regex]::Matches($gradle, 'applicationId\s*=\s*"org\.saksham\.learn"').Count -ne 1 -or
    $gradle -match '\bapplicationIdSuffix\b') {
    throw 'Gradle application identity changed; review the generated template.'
}
$anchor = '    kotlinOptions {'
if ([regex]::Matches($gradle, [regex]::Escape($anchor)).Count -ne 1) {
    throw 'Gradle Kotlin options template changed; cannot place build identity.'
}
$block = @"
$begin
    buildTypes {
        named("debug") { applicationIdSuffix = null }
        named("release") { applicationIdSuffix = null }
    }
$end

"@
$gradle = $gradle.Replace($anchor, $block + $anchor)
$release = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'release.json') -Raw | ConvertFrom-Json
$versionCode = 0
if ($release.versionName -notmatch '^\d+\.\d+\.\d+$' -or
    ![int]::TryParse([string]$release.versionCode, [ref]$versionCode) -or $versionCode -lt 1 -or $versionCode -gt 2100000000) {
    throw 'Expected a semantic release version and a positive Android version code.'
}
$cargo = Get-Content -LiteralPath (Join-Path (Split-Path $PSScriptRoot) 'Cargo.toml') -Raw
$packageVersion = [regex]::Match($cargo, '(?ms)^\[package\][^\[]*?^version\s*=\s*"([^"\r\n]+)"')
if (!$packageVersion.Success -or $packageVersion.Groups[1].Value -ne $release.versionName) {
    throw 'Android release version must match the Cargo package version.'
}
$versionCodePattern = '(?m)^([ \t]*versionCode[ \t]*=[ \t]*)[0-9]+[ \t]*$'
$versionNamePattern = '(?m)^([ \t]*versionName[ \t]*=[ \t]*)"[^"\r\n]*"[ \t]*$'
if ([regex]::Matches($gradle, $versionCodePattern).Count -ne 1 -or
    [regex]::Matches($gradle, $versionNamePattern).Count -ne 1) {
    throw 'Gradle version template changed; expected one literal version code and name.'
}
$gradle = [regex]::Replace($gradle, $versionCodePattern, [System.Text.RegularExpressions.MatchEvaluator]{ param($match) $match.Groups[1].Value + $versionCode })
$gradle = [regex]::Replace($gradle, $versionNamePattern, [System.Text.RegularExpressions.MatchEvaluator]{ param($match) $match.Groups[1].Value + '"' + $release.versionName + '"' })
$manifest = Join-Path $Main 'AndroidManifest.xml'
[xml]$xml = Get-Content -LiteralPath $manifest -Raw
$application = $xml.manifest.application
$activities = @($application.activity | Where-Object { $_.GetAttribute('name', $androidNamespace) -eq 'dev.dioxus.main.MainActivity' })
if (!$application -or $activities.Count -ne 1 -or $xml.manifest.HasAttribute('sharedUserId', $androidNamespace)) {
    throw 'Android manifest identity changed; expected one launcher and no shared user.'
}
[xml]$strings = Get-Content -LiteralPath (Join-Path $Main 'res/values/strings.xml') -Raw
$names = @($strings.resources.string | Where-Object { $_.GetAttribute('name') -eq 'app_name' })
if ($names.Count -ne 1 -or $names[0].InnerText -ne 'Saksham') {
    throw 'Expected exactly one mainline Saksham app_name resource.'
}
$displayName = 'Saksham'
$label = '@string/app_name'
[void]$application.SetAttribute('label', $androidNamespace, $label)
[void]$activities[0].SetAttribute('label', $androidNamespace, $label)
# Validate both inputs before writing either generated file.
Set-Content -LiteralPath $GradlePath -Value $gradle -NoNewline
$xml.Save($manifest)
[pscustomobject]@{
    ApplicationId = 'org.saksham.learn'
    DisplayName = $displayName
    VersionName = $release.versionName
    VersionCode = $versionCode
}
