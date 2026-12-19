# Builds PhoneAudioLink.apk with the Java / Android SDK / Gradle that KURU's build already downloaded
$ErrorActionPreference = 'Continue'
$proj  = $PSScriptRoot
$tools = Join-Path $env:LOCALAPPDATA 'KURU-build'
$jdk = Get-ChildItem -Directory $tools -Filter 'jdk-21*' | Select-Object -First 1
$env:JAVA_HOME = $jdk.FullName
$env:Path = "$($jdk.FullName)\bin;$env:Path"
$sdk = Join-Path $tools 'sdk'
$env:ANDROID_HOME = $sdk; $env:ANDROID_SDK_ROOT = $sdk
"sdk.dir=$($sdk.Replace('\', '\\').Replace(':', '\:'))" | Set-Content -Encoding ASCII (Join-Path $proj 'local.properties')

# own signing key; keep it, updates must be signed with the same key
$ksProps = Join-Path $proj 'keystore.properties'
$ks = Join-Path $proj 'link-release.jks'
if (-not (Test-Path $ksProps)) {
  Remove-Item $ks -ErrorAction SilentlyContinue
  $chars = 'abcdefghijkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789'
  $pw = -join (1..24 | ForEach-Object { $chars[(Get-Random -Maximum $chars.Length)] })
  & (Join-Path $jdk.FullName 'bin\keytool.exe') -genkeypair -keystore $ks -alias link -keyalg RSA -keysize 2048 -validity 10000 -storepass $pw -keypass $pw -dname "CN=Phone Audio Link, C=CA" 2>&1 | Out-Null
  @("storeFile=link-release.jks", "storePassword=$pw", "keyAlias=link", "keyPassword=$pw") | Set-Content -Encoding ASCII $ksProps
}
$vc = [int]([DateTimeOffset]::UtcNow.ToUnixTimeSeconds() / 60)
$log = Join-Path $proj 'build-log.txt'
cmd /c "`"$tools\gradle-8.9\bin\gradle.bat`" -p `"$proj`" assembleRelease --no-daemon --console=plain --offline -PappVersionCode=$vc > `"$log`" 2>&1"
Get-Content $log | Select-String -Pattern 'error:|went wrong|BUILD' -Context 0,4
$apk = Join-Path $proj 'app\build\outputs\apk\release\app-release.apk'
if (-not (Test-Path $apk)) { throw "build failed" }
Copy-Item -Force $apk (Join-Path $proj 'PhoneAudioLink.apk')
"APK OK " + (Get-Item (Join-Path $proj 'PhoneAudioLink.apk')).Length
