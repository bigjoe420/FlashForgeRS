$ErrorActionPreference = 'Stop'
Set-Location C:\Development\FlashForgeRS\firmware
# Git Bash inherits the agent runtime's Python 3.12, which makes
# activate.py compute a nonexistent idf6.1_py3.12_env. Force the IDF
# venv (3.13) to the front of PATH so the export resolves the env that
# actually exists.
$env:PATH = "$env:USERPROFILE\.espressif\python_env\idf6.1_py3.13_env\Scripts;$env:PATH"
. C:\esp\v6.1\esp-idf\export.ps1
idf.py set-target esp32c5 build
exit $LASTEXITCODE
