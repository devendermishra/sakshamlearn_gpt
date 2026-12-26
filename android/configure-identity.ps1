param(
    [Parameter(Mandatory)][string]$Main,
    [Parameter(Mandatory)][string]$GradlePath,
    [switch]$VerificationBuild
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
$suffix = if ($VerificationBuild) { '".verify"' } else { 'null' }
$block = @"
$begin
    buildTypes {
        named("debug") { applicationIdSuffix = $suffix }
        named("release") { applicationIdSuffix = $suffix }
    }
$end

"@
$gradle = $gradle.Replace($anchor, $block + $anchor)
$manifest = Join-Path $Main 'AndroidManifest.xml'
[xml]$xml = Get-Content -LiteralPath $manifest -Raw
$application = $xml.manifest.application
$activities = @($application.activity | Where-Object { $_.GetAttribute('name', $androidNamespace) -eq 'dev.dioxus.main.MainActivity' })
if (!$application -or $activities.Count -ne 1 -or $xml.manifest.HasAttribute('sharedUserId', $androidNamespace)) {
    throw 'Android manifest identity changed; expected one launcher and no shared user.'
}
[xml]$strings = Get-Content -LiteralPath (Join-Path $Main 'res/values/strings.xml') -Raw
$names = @($strings.resources.string | Where-Object { $_.GetAttribute('name') -eq 'app_name' })
if ($names.Count -ne 1 -or [string]::IsNullOrWhiteSpace($names[0].InnerText)) {
    throw 'Expected exactly one nonempty app_name resource.'
}
$displayName = if ($VerificationBuild) { 'Saksham Verify' } else { $names[0].InnerText }
$label = if ($VerificationBuild) { $displayName } else { '@string/app_name' }
[void]$application.SetAttribute('label', $androidNamespace, $label)
[void]$activities[0].SetAttribute('label', $androidNamespace, $label)
# Validate both inputs before writing either generated file.
Set-Content -LiteralPath $GradlePath -Value $gradle -NoNewline
$xml.Save($manifest)
[pscustomobject]@{
    ApplicationId = if ($VerificationBuild) { 'org.saksham.learn.verify' } else { 'org.saksham.learn' }
    DisplayName = $displayName
}
