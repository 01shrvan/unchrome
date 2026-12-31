param(
  [Parameter(Mandatory)] [string]$App,
  [Parameter(Mandatory)] [string]$Results,
  [int]$FirstRound = 1,
  [int]$LastRound = 5,
  [int]$Top = 0,
  [int]$UseSeconds = 60,
  [int]$SettleSeconds = 30
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\processes.ps1"
Add-Type -AssemblyName System.Drawing
Add-Type -Path "$PSScriptRoot\control.cs" -ReferencedAssemblies System.Drawing

$states = 'sample', 'many', 'used'
$keys = @{ End = 0x23; Home = 0x24; PageDown = 0x22; Filters = 0x46; Settings = 0x53 }

function Open-State($state, $slot, $round) {
  $env:GITIFY_NATIVE_SETTINGS = "$env:TEMP\gitify-native-measure\$PID-$round-$state.json"
  $scenario = if ($state -eq 'sample') { 'sample' } else { 'many' }
  $process = Start-Process $App -ArgumentList $scenario -PassThru
  $window = Wait-Window $process
  [Windows]::MoveTo($window.Handle, 640 * $slot, $Top)
  return @{ State = $state; Process = $process; Window = $window }
}

function Use-App($window) {
  $finish = (Get-Date).AddSeconds($UseSeconds)
  Start-Sleep -Seconds 1
  for ($count = 0; $count -lt 10; $count++) {
    [Control]::Click($window, 454, 55)
    Start-Sleep -Milliseconds 400
  }
  while ((Get-Date) -lt $finish) {
    for ($page = 0; $page -lt 20; $page++) { [Control]::Key($window, $keys.PageDown) }
    foreach ($key in 'End', 'Home', 'Filters', 'Filters', 'Settings', 'Settings') {
      [Control]::Key($window, $keys[$key])
      Start-Sleep -Milliseconds 400
    }
  }
}

function Read-State($open, $round) {
  $tree = @(Get-ProcessTree $open.Process)
  $memory = Read-AppMemory $tree
  return [pscustomobject]@{
    state = $open.State
    round = $round
    startup_ms = $open.Window.Milliseconds
    private_working_set_mb = $memory.WorkingSet
    commit_mb = $memory.Commit
    processes = $tree.Count
    uncovered = [Windows]::IsUncovered($open.Window.Handle)
    client_size = [Windows]::ClientSize($open.Window.Handle)
  }
}

for ($round = $FirstRound; $round -le $LastRound; $round++) {
  $opened = @()
  try {
    for ($slot = 0; $slot -lt $states.Count; $slot++) {
      $opened += Open-State $states[($slot + $round) % $states.Count] $slot $round
    }
    $used = $opened | Where-Object { $_.State -eq 'used' }
    Use-App $used.Window.Handle
    Start-Sleep -Seconds $SettleSeconds
    foreach ($open in $opened) {
      $result = Read-State $open $round
      $result | Export-Csv $Results -Append -NoTypeInformation -Encoding utf8
      "round $round | $($result.state) | $($result.private_working_set_mb) MB | commit $($result.commit_mb) MB | $($result.startup_ms) ms | $($result.processes) processes | uncovered $($result.uncovered) | $($result.client_size)"
    }
  }
  finally {
    foreach ($open in $opened) { Stop-App $open.Process }
  }
}
