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
    defaultConfig { applicationId = "org.saksham.learn" }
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
$verify = & $configure -Main $main -GradlePath $gradlePath -VerificationBuild
Require ($verify.ApplicationId -eq 'org.saksham.learn.verify') 'Verification application ID missing.'
Require ((Labels) -eq 'Saksham Verify|Saksham Verify') 'Verification launcher/application labels disagree.'
$patched = Get-Content -LiteralPath $gradlePath -Raw
Require ([regex]::Matches($patched, 'applicationIdSuffix = "\.verify"').Count -eq 2) 'Both build types must use the verification suffix.'
Require ($patched.Contains('namespace="org.saksham.learn"')) 'BuildConfig/JNI namespace changed.'
Require ([regex]::Matches($patched, '        getByName\("release"\) \{').Count -eq 1) 'Identity configuration changed the unique release-signing anchor.'
Require ($patched.Contains('applicationId = "org.saksham.learn"')) 'Base application ID changed.'
$once = Snapshot
$null = & $configure -Main $main -GradlePath $gradlePath -VerificationBuild
Require ((Snapshot) -eq $once) 'Identity configuration is not idempotent.'
$null = & $configure -Main $main -GradlePath $gradlePath
$restored = Get-Content -LiteralPath $gradlePath -Raw
Require (!$restored.Contains('".verify"')) 'Verification suffix leaked into normal packaging.'
Require ([regex]::Matches($restored, 'applicationIdSuffix = null').Count -eq 2) 'Normal build must reset both suffixes.'
Require ((Labels) -eq '@string/app_name|@string/app_name') 'Verification labels leaked into normal packaging.'
# Drift must fail before either generated file is changed.
$invalidGradle = @(
    $baseline.Replace('namespace="org.saksham.learn"', 'namespace="unexpected.app"'),
    $baseline.Replace('applicationId = "org.saksham.learn"', 'applicationId = "unexpected.app"'),
    $baseline.Replace('    kotlinOptions {', '    changedOptions {'),
    ($baseline + "`napplicationIdSuffix = `".other`""),
    ($baseline + "`n    // Saksham build identity begin`n")
)
foreach ($invalid in $invalidGradle) {
    Fixture -GradleSource $invalid
    $before = Snapshot
    $rejected = $false
    try { $null = & $configure -Main $main -GradlePath $gradlePath -VerificationBuild } catch { $rejected = $true }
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
    try { $null = & $configure -Main $main -GradlePath $gradlePath -VerificationBuild } catch { $rejected = $true }
    Require $rejected 'Unexpected manifest identity was accepted.'
    Require ((Snapshot) -eq $before) 'Failed manifest validation modified generated files.'
}
$rejected = $false
try {
    & (Join-Path $root 'build-android.ps1') -VerificationBuild -Output (Join-Path $root 'target/Saksham-Android.apk')
} catch { $rejected = $_.ToString().Contains('must not overwrite the normal distribution APK') }
Require $rejected 'Verification output accepted the normal distribution destination.'
Write-Output 'Android identity checks passed: separate package/labels, stable namespace, repeatability, normal reset, template drift, shared-user rejection, and protected output.'
