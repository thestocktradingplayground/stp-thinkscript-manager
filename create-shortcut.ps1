$ws = New-Object -ComObject WScript.Shell
$sc = $ws.CreateShortcut("$env:USERPROFILE\Desktop\STP ThinkScript Manager.lnk")
$sc.TargetPath = "C:\TheScanner\tsm\src-tauri\target\release\tsm.exe"
$sc.WorkingDirectory = "C:\TheScanner\tsm"
$sc.Description = "STP ThinkScript Manager - Free Community Edition"
$sc.Save()
Write-Host "Shortcut created on Desktop"
