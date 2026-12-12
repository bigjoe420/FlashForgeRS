@echo off
cd /d C:\Development\FlashForgeRS\firmware
call C:\esp\v6.1\esp-idf\export.bat
idf.py set-target esp32c5 build
