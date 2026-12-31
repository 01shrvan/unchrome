param(
  [Parameter(Mandatory)] [string]$Builds,
  [Parameter(Mandatory)] [string]$Gpuix,
  [Parameter(Mandatory)] [string]$Results,
  [int]$Rounds = 5,
  [int]$SettleSeconds = 30
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\processes.ps1"

$gpui = "$Builds\gpui\release\empty-gpui.exe"
$slint = "$Builds\slint\release\empty-slint.exe"
$tauri = "$Builds\tauri\release\empty-tauri.exe"

$apps = @(
  @{ Name = 'gpuix'; Screen = 'empty'; Path = $Gpuix; Options = @('empty') }
  @{ Name = 'gpui'; Screen = 'empty'; Path = $gpui; Options = @('empty') }
  @{ Name = 'gpui'; Screen = 'list'; Path = $gpui; Options = @('list') }
  @{ Name = 'slint-opengl'; Screen = 'empty'; Path = $slint; Options = @('empty') }
  @{ Name = 'slint-opengl'; Screen = 'list'; Path = $slint; Options = @('list') }
  @{ Name = 'slint-software'; Screen = 'empty'; Path = $slint; Options = @('empty', 'software') }
  @{ Name = 'slint-software'; Screen = 'list'; Path = $slint; Options = @('list', 'software') }
  @{ Name = 'tauri'; Screen = 'empty'; Path = $tauri; Options = @('empty') }
  @{ Name = 'tauri'; Screen = 'list'; Path = $tauri; Options = @('list') }
)

function Open-App($app, $slot) {
  $process = Start-Process $app.Path -ArgumentList $app.Options -PassThru
  $open = @{ App = $app; Process = $process; Window = $null }
  try {
    $open.Window = Wait-Window $process
    [Windows]::MoveTo($open.Window.Handle, 640 * ($slot % 3), 285 * [math]::Floor($slot / 3))
  }
  catch {
    Write-Warning "$($app.Name) $($app.Screen): $_"
  }
  return $open
}

function Read-App($open, $round) {
  $tree = @(Get-ProcessTree $open.Process)
  if ($tree.Count -eq 0 -or -not $open.Window) { return }
  $memory = Read-AppMemory $tree
  return [pscustomobject]@{
    app = $open.App.Name
    screen = $open.App.Screen
    round = $round
    startup_ms = $open.Window.Milliseconds
    private_working_set_mb = $memory.WorkingSet
    commit_mb = $memory.Commit
    processes = $tree.Count
    process_names = (($tree | Group-Object Name | ForEach-Object { "$($_.Count) $($_.Name)" }) -join ' + ')
    visible = [Windows]::FindVisible($open.Process.Id) -ne [IntPtr]::Zero
    uncovered = [Windows]::IsUncovered($open.Window.Handle)
    client_size = [Windows]::ClientSize($open.Window.Handle)
  }
}

for ($round = 1; $round -le $Rounds; $round++) {
  $opened = @()
  try {
    for ($slot = 0; $slot -lt $apps.Count; $slot++) {
      $opened += Open-App $apps[($slot + 2 * $round) % $apps.Count] $slot
    }
    Start-Sleep -Seconds $SettleSeconds
    foreach ($open in $opened) {
      $result = Read-App $open $round
      if (-not $result) { "round $round | $($open.App.Name) $($open.App.Screen) | no window"; continue }
      $result | Export-Csv $Results -Append -NoTypeInformation -Encoding utf8
      "round $round | $($result.app) $($result.screen) | $($result.private_working_set_mb) MB | commit $($result.commit_mb) MB | $($result.startup_ms) ms | $($result.process_names) | visible $($result.visible) | uncovered $($result.uncovered) | $($result.client_size)"
    }
  }
  finally {
    foreach ($open in $opened) { Stop-App $open.Process }
  }
  Start-Sleep -Seconds 1
}
