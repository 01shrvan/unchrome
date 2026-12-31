Add-Type -Path "$PSScriptRoot\windows.cs"
[void][Windows]::SetProcessDPIAware()

function Wait-Window($app) {
  $deadline = (Get-Date).AddSeconds(30)
  while ((Get-Date) -lt $deadline) {
    $window = [Windows]::FindVisible($app.Id)
    if ($window -ne [IntPtr]::Zero) {
      return @{ Handle = $window; Milliseconds = [math]::Round(((Get-Date) - $app.StartTime).TotalMilliseconds) }
    }
    Start-Sleep -Milliseconds 5
  }
  throw "no visible window from process $($app.Id)"
}

function Get-ProcessTree($app) {
  $all = @(Get-CimInstance Win32_Process)
  $root = $all | Where-Object { $_.ProcessId -eq $app.Id -and [math]::Abs(($_.CreationDate - $app.StartTime).TotalSeconds) -lt 1 }
  if (-not $root) { return @() }
  $tree = @($root)
  $parents = @($root)
  while ($parents.Count -gt 0) {
    $children = @(foreach ($parent in $parents) {
      $all | Where-Object { $_.ParentProcessId -eq $parent.ProcessId -and $_.CreationDate -ge $parent.CreationDate -and $_.ProcessId -ne $parent.ProcessId }
    })
    $tree += $children
    $parents = $children
  }
  return $tree
}

function Stop-App($app) {
  foreach ($process in @(Get-ProcessTree $app)) {
    Stop-Process -Id $process.ProcessId -Force -ErrorAction SilentlyContinue
  }
}

function Read-AppMemory($tree) {
  $workingSet = 0.0
  $commit = 0.0
  foreach ($process in $tree) {
    $memory = [Windows]::ReadMemory((Get-Process -Id $process.ProcessId).Handle)
    $workingSet += $memory.PrivateWorkingSet
    $commit += $memory.PrivateCommit
  }
  return @{ WorkingSet = [math]::Round($workingSet / 1MB, 1); Commit = [math]::Round($commit / 1MB, 1) }
}
