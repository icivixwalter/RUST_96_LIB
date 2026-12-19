@echo off
REM GIT_EGUI_5_REPORT_PUSH.BAT - RUST_96_LIB (micro EGUI) (96_LIB\96_EGUI): report dei push della repository del macro.
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\REGOLE.md, regola 2.1 Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\..\BAT\GIT_REPOSITORY.ps1" -Azione ReportPush -Cartella "96_LIB\96_EGUI"
if not defined NAVIGATORE_RUST pause
