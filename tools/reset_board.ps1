param([string]$Port = "COM4")
# Reset pulse for ESP32 auto-reset circuits: RTS drives RESET (active
# low), DTR drives GPIO0 (low = download mode). Hold DTR deasserted so
# the chip boots normally, then pulse RTS to force a clean reset.
$p = New-Object System.IO.Ports.SerialPort $Port,115200
$p.DtrEnable = $false
$p.RtsEnable = $false
$p.Open()
Start-Sleep -Milliseconds 300
$p.RtsEnable = $true
Start-Sleep -Milliseconds 150
$p.RtsEnable = $false
Start-Sleep -Milliseconds 800
$p.Close()
Write-Output "reset pulse sent on $Port"
