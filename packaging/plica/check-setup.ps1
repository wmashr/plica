$ErrorActionPreference = 'Stop'
$compiler = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (!(Test-Path $compiler)) {
    choco install innosetup --no-progress -y --version=6.4.3
}
& $compiler /Qp packaging\plica\setup.iss
if ($LASTEXITCODE -ne 0) { throw "Wizard compilation failed" }
$dest = Join-Path $env:RUNNER_TEMP 'Plica Wizard Test'
$setup = Start-Process -FilePath .\Plica-Setup.exe -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=`"$dest`" /TASKS=desktopicon,studioicon,openwith" -PassThru -Wait
if ($setup.ExitCode -ne 0) { throw "Setup failed" }
if ((Get-FileHash "$dest\Plica.exe").Hash -ne (Get-FileHash .\Plica.exe).Hash) {throw "Wrong binary installed"}
if (!(Test-Path "$dest\Paperbat-LICENSE.txt")) {throw "Missing attribution"}
if (!(Test-Path 'HKCU:\Software\Classes\Plica.Reader\shell\open\command')) {throw "Open With registration failed"}
$uninstall = Start-Process -FilePath "$dest\unins000.exe" -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' -Wait -PassThru
if ($uninstall.ExitCode -ne 0 -or (Test-Path "$dest\Plica.exe") -or (Test-Path 'HKCU:\Software\Classes\Plica.Reader')) {throw "Uninstall failed"}
Write-Host 'Install, binary comparison, PDF registration and uninstallation passed.'
