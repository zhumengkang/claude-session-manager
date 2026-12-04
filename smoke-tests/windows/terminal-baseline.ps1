param(
  [Parameter(Mandatory = $true)][string]$OutputPath
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class CsmTerminalBaselineConsole {
  [DllImport("kernel32.dll")] public static extern IntPtr GetConsoleWindow();
  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr hwnd, uint flags);
}
'@
$consoleHwnd = [CsmTerminalBaselineConsole]::GetConsoleWindow().ToInt64()
$consoleOwnerHwnd = if ($consoleHwnd -ne 0) {
  [CsmTerminalBaselineConsole]::GetAncestor([IntPtr]$consoleHwnd, 3).ToInt64()
} else { 0 }
if ($consoleHwnd -ne 0 -and $consoleOwnerHwnd -eq 0) { throw 'Console exists but its root owner is unavailable' }
$exclusionSource = 'console'
$excludedHwnd = $consoleOwnerHwnd
$overrideText = [Environment]::GetEnvironmentVariable('CSM_TEST_EXCLUDE_TERMINAL_HWND')
if (-not [string]::IsNullOrWhiteSpace($overrideText)) {
  $parsedOverride = [long]0
  if (-not [long]::TryParse($overrideText, [ref]$parsedOverride) -or $parsedOverride -le 0) {
    throw 'CSM_TEST_EXCLUDE_TERMINAL_HWND must be a positive HWND integer'
  }
  if ($consoleOwnerHwnd -ne 0 -and $consoleOwnerHwnd -ne $parsedOverride) {
    throw 'Environment exclusion does not match the inherited console owner'
  }
  $excludedHwnd = $parsedOverride
  $exclusionSource = 'environment'
}
$root = [System.Windows.Automation.AutomationElement]::RootElement
if ($null -eq $root) { throw 'UIA root unavailable' }
$windowCondition = New-Object System.Windows.Automation.PropertyCondition(
  [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
  [System.Windows.Automation.ControlType]::Window
)
$tabCondition = New-Object System.Windows.Automation.PropertyCondition(
  [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
  [System.Windows.Automation.ControlType]::TabItem
)
$processes = @(Get-CimInstance Win32_Process)
$terminalProcesses = @($processes | Where-Object Name -eq 'WindowsTerminal.exe')
$windows = @()
$excludedTerminalWindow = $false
foreach ($window in @($root.FindAll([System.Windows.Automation.TreeScope]::Children, $windowCondition))) {
  $windowPid = $window.Current.ProcessId
  $process = $terminalProcesses | Where-Object ProcessId -eq $windowPid | Select-Object -First 1
  if (-not $process) { continue }
  $hwnd = $window.Current.NativeWindowHandle
  if ($excludedHwnd -ne 0 -and $hwnd -eq $excludedHwnd) {
    $excludedTerminalWindow = $true
    continue
  }
  $tabs = @($window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $tabCondition))
  $tabIds = @($tabs | ForEach-Object { (@($_.GetRuntimeId()) | ForEach-Object ToString) -join '.' } | Sort-Object)
  $windows += [ordered]@{
    hwnd = $hwnd
    pid = $windowPid
    process_started_at = $process.CreationDate.ToUniversalTime().ToString('o')
    executable = $process.ExecutablePath
    is_offscreen = $window.Current.IsOffscreen
    tab_count = $tabs.Count
    tab_runtime_ids = $tabIds
  }
}
$windows = @($windows | Sort-Object hwnd)
$result = [ordered]@{
  captured_at = [DateTime]::UtcNow.ToString('o')
  console_attached = $consoleHwnd -ne 0
  exclusion_source = $exclusionSource
  excluded_console_owner_hwnd = $excludedHwnd
  excluded_terminal_window = $excludedTerminalWindow
  external_windows = $windows
}
$json = $result | ConvertTo-Json -Depth 8
Set-Content -LiteralPath $OutputPath -Value $json -Encoding UTF8
Write-Output $json
