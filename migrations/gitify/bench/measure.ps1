param(
  [Parameter(Mandatory)] [string]$Gpuix,
  [Parameter(Mandatory)] [string]$Gitify,
  [Parameter(Mandatory)] [string]$GitifyData,
  [Parameter(Mandatory)] [string]$GitifyConfig,
  [Parameter(Mandatory)] [string]$Results,
  [int]$Runs = 7,
  [int]$SettleSeconds = 30
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\processes.ps1"
$env:GITIFY_CONFIG_PATH = $GitifyConfig

function Start-App($name) {
  if ($name -eq 'gpuix') {
    return Start-Process $Gpuix -PassThru
  }
  $flag = "--user-data-dir=$GitifyData"
  $app = Start-Process $Gitify -ArgumentList $flag -PassThru
  Start-Sleep -Milliseconds 500
  [void](Start-Process $Gitify -ArgumentList $flag -PassThru)
  return $app
}

function Measure-App($name, $run) {
  $app = Start-App $name
  try {
    $window = Wait-Window $app
    Start-Sleep -Seconds $SettleSeconds
    $tree = @(Get-ProcessTree $app)
    $memory = Read-AppMemory $tree
    return [pscustomobject]@{
      app = $name
      run = $run
      startup_ms = $window.Milliseconds
      private_working_set_mb = $memory.WorkingSet
      commit_mb = $memory.Commit
      processes = $tree.Count
      visible = [Windows]::FindVisible($app.Id) -ne [IntPtr]::Zero
      uncovered = [Windows]::IsUncovered($window.Handle)
      client_size = [Windows]::ClientSize($window.Handle)
      free_ram_mb = [math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1KB)
    }
  }
  finally {
    Stop-App $app
    Start-Sleep -Seconds 2
  }
}

for ($run = 1; $run -le $Runs; $run++) {
  foreach ($name in 'gpuix', 'gitify') {
    $result = Measure-App $name $run
    $result | Export-Csv $Results -Append -NoTypeInformation -Encoding utf8
    "$name run $run | $($result.private_working_set_mb) MB | commit $($result.commit_mb) MB | $($result.startup_ms) ms | $($result.processes) processes | visible $($result.visible) | uncovered $($result.uncovered)"
  }
}
