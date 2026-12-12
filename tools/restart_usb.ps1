# Restart the Espressif USB Serial Device (VID 303A, PID 1001) to clear
# a latched USB-Serial-JTAG state that blocks all serial communication.
$dev = Get-PnpDevice | Where-Object { $_.InstanceId -like "USB\VID_303A&PID_1001*" } | Select-Object -First 1
if (-not $dev) { Write-Error "no Espressif USB serial device found"; exit 1 }
Write-Output "restarting $($dev.InstanceId)"
Disable-PnpDevice -InstanceId $dev.InstanceId -Confirm:$false
Start-Sleep -Seconds 2
Enable-PnpDevice -InstanceId $dev.InstanceId -Confirm:$false
Start-Sleep -Seconds 3
Write-Output "device restarted"
