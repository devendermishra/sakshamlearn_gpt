$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$work = Join-Path $root ('target/android-identity-test-' + [guid]::NewGuid().ToString('N'))
$main = Join-Path $work 'src/main'
$resources = Join-Path $main 'res/values'
[void][IO.Directory]::CreateDirectory($resources)
$gradlePath = Join-Path $work 'build.gradle.kts'
$manifest = Join-Path $main 'AndroidManifest.xml'
$configure = Join-Path $root 'android/configure-identity.ps1'
$baseline = @'
android {
    namespace="org.saksham.learn"
    defaultConfig {
        applicationId = "org.saksham.learn"
        versionCode = 1
        versionName = "0.1.0"
    }
    buildTypes {
        getByName("debug") { isDebuggable = true }
        getByName("release") { isDebuggable = false }
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}
'@
$baselineManifest = @'
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
  <application android:label="@string/app_name">
    <activity android:name="dev.dioxus.main.MainActivity" android:label="@string/app_name" />
  </application>
</manifest>
'@
function Fixture([string]$GradleSource = $baseline, [string]$ManifestSource = $baselineManifest) {
    Set-Content -LiteralPath $gradlePath -Value $GradleSource -NoNewline
    Set-Content -LiteralPath $manifest -Value $ManifestSource -NoNewline
    Set-Content -LiteralPath (Join-Path $resources 'strings.xml') -Value '<resources><string name="app_name">Saksham</string></resources>'
}
function Require([bool]$Condition, [string]$Message) { if (!$Condition) { throw $Message } }
function Snapshot {
    return ((Get-FileHash -LiteralPath $gradlePath).Hash + (Get-FileHash -LiteralPath $manifest).Hash)
}
function Labels {
    [xml]$xml = Get-Content -LiteralPath $manifest -Raw
    $ns = 'http://schemas.android.com/apk/res/android'
    return @($xml.manifest.application.GetAttribute('label', $ns), $xml.manifest.application.activity.GetAttribute('label', $ns)) -join '|'
}
Fixture
$normal = & $configure -Main $main -GradlePath $gradlePath
Require ($normal.ApplicationId -eq 'org.saksham.learn') 'Normal application ID changed.'
Require ($normal.DisplayName -eq 'Saksham') 'Normal display name changed.'
Require ((Labels) -eq '@string/app_name|@string/app_name') 'Normal labels changed.'
$release = Get-Content -LiteralPath (Join-Path $root 'android/release.json') -Raw | ConvertFrom-Json
Require ($normal.VersionName -eq $release.versionName) 'Release version name differs from the configured release.'
Require ($normal.VersionCode -eq $release.versionCode) 'Release version code differs from the configured release.'
$patched = Get-Content -LiteralPath $gradlePath -Raw
Require ($patched.Contains(('versionCode = ' + $release.versionCode))) 'Generated version code was not updated.'
Require ($patched.Contains(('versionName = "' + $release.versionName + '"'))) 'Generated version name was not updated.'
Require ([regex]::Matches($patched, 'applicationIdSuffix = null').Count -eq 2) 'Both build types must clear inherited suffixes.'
Require ($patched.Contains('namespace="org.saksham.learn"')) 'BuildConfig/JNI namespace changed.'
Require ([regex]::Matches($patched, '        getByName\("release"\) \{').Count -eq 1) 'Identity configuration changed the unique release-signing anchor.'
Require ($patched.Contains('applicationId = "org.saksham.learn"')) 'Base application ID changed.'
$once = Snapshot
$null = & $configure -Main $main -GradlePath $gradlePath
Require ((Snapshot) -eq $once) 'Identity configuration is not idempotent.'
# Older generated projects may still contain the retired managed suffix and labels.
$legacyGradle = $patched.Replace('applicationIdSuffix = null', 'applicationIdSuffix = ".verify"')
$legacyManifest = $baselineManifest.Replace('@string/app_name', 'Saksham Verify')
Fixture -GradleSource $legacyGradle -ManifestSource $legacyManifest
$null = & $configure -Main $main -GradlePath $gradlePath
$restored = Get-Content -LiteralPath $gradlePath -Raw
Require (!$restored.Contains('".verify"')) 'Retired suffix leaked into mainline packaging.'
Require ([regex]::Matches($restored, 'applicationIdSuffix = null').Count -eq 2) 'Mainline build must reset both suffixes.'
Require ((Labels) -eq '@string/app_name|@string/app_name') 'Retired labels leaked into mainline packaging.'
# Drift must fail before either generated file is changed.
$invalidGradle = @(
    $baseline.Replace('namespace="org.saksham.learn"', 'namespace="unexpected.app"'),
    $baseline.Replace('applicationId = "org.saksham.learn"', 'applicationId = "unexpected.app"'),
    $baseline.Replace('    kotlinOptions {', '    changedOptions {'),
    $baseline.Replace('versionCode = 1', 'versionCode = calculateVersion()'),
    $baseline.Replace('versionName = "0.1.0"', 'otherVersionName = "0.1.0"'),
    ($baseline + [Environment]::NewLine + 'versionCode = 3'),
    ($baseline + "`napplicationIdSuffix = `".other`""),
    ($baseline + "`n    // Saksham build identity begin`n")
)
foreach ($invalid in $invalidGradle) {
    Fixture -GradleSource $invalid
    $before = Snapshot
    $rejected = $false
    try { $null = & $configure -Main $main -GradlePath $gradlePath } catch { $rejected = $true }
    Require $rejected 'Unreviewed Gradle identity drift was accepted.'
    Require ((Snapshot) -eq $before) 'Failed identity validation modified generated files.'
}
foreach ($invalid in @(
    $baselineManifest.Replace('dev.dioxus.main.MainActivity', 'unexpected.Activity'),
    $baselineManifest.Replace('<manifest ', '<manifest android:sharedUserId="shared.user" ')
)) {
    Fixture -ManifestSource $invalid
    $before = Snapshot
    $rejected = $false
    try { $null = & $configure -Main $main -GradlePath $gradlePath } catch { $rejected = $true }
    Require $rejected 'Unexpected manifest identity was accepted.'
    Require ((Snapshot) -eq $before) 'Failed manifest validation modified generated files.'
}
# Resource drift must also fail before changing either generated file.
Fixture
Set-Content -LiteralPath (Join-Path $resources 'strings.xml') -Value '<resources><string name="app_name">Unexpected</string></resources>'
$before = Snapshot
$rejected = $false
try { $null = & $configure -Main $main -GradlePath $gradlePath } catch { $rejected = $true }
Require $rejected 'Unexpected app label resource was accepted.'
Require ((Snapshot) -eq $before) 'Resource validation failure modified generated identity.'
# Removed switches must fail parameter binding before any build or filesystem work.
foreach ($script in @($configure, (Join-Path $root 'build-android.ps1'), (Join-Path $root 'tools/verify-android.ps1'))) {
    $arguments = if ($script -eq $configure) { @{ Main = $main; GradlePath = $gradlePath } } else { @{} }
    $before = Snapshot
    $rejected = $false
    try { & $script @arguments -VerificationBuild } catch { $rejected = $_.FullyQualifiedErrorId -like 'NamedParameterNotFound*' }
    Require $rejected ('Retired build switch was accepted: ' + $script)
    Require ((Snapshot) -eq $before) 'Rejected build switch modified generated identity.'
}
Write-Output 'Android identity checks passed: one mainline package/labels, configured version metadata, stable namespace, repeatability, stale generated identity reset, template/resource drift, shared-user rejection, and retired-switch rejection.'
