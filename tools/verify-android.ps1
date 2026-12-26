param(
    [ValidateSet('Patch', 'Lifecycle', 'Build', 'All')][string]$Mode = 'All',
    [switch]$VerificationBuild,
    [string]$JavaHome = $env:JAVA_HOME,
    [string]$AndroidHome = $env:ANDROID_HOME,
    [string]$NdkHome = $env:ANDROID_NDK_HOME,
    [string]$SigningKey = (Join-Path $env:USERPROFILE '.android/debug.keystore')
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$oldJava = $env:JAVA_HOME
$oldSdk = $env:ANDROID_HOME
$oldNdk = $env:ANDROID_NDK_HOME
Push-Location $root
try {
    if ($JavaHome) { $env:JAVA_HOME = $JavaHome }
    if ($AndroidHome) { $env:ANDROID_HOME = $AndroidHome }
    if ($NdkHome) { $env:ANDROID_NDK_HOME = $NdkHome }
    if ($Mode -in @('Patch', 'All')) {
        & ./tests/patch-android.ps1
        & ./tests/android-identity.ps1
    }
    if ($Mode -in @('Build', 'All')) { & ./build-android.ps1 -SigningKey $SigningKey -VerificationBuild:$VerificationBuild }
    if ($Mode -in @('Lifecycle', 'All')) { & ./tests/android-startup.ps1 }
} finally {
    Pop-Location
    $env:JAVA_HOME = $oldJava
    $env:ANDROID_HOME = $oldSdk
    $env:ANDROID_NDK_HOME = $oldNdk
}
