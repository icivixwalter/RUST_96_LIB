@echo off
REM GIT_EGUI_4_REPORT_COMMIT.BAT - RUST_96_LIB (micro EGUI) (96_LIB\96_EGUI): report dei commit che toccano la cartella del micro.
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\REGOLE.md, regola 2.1 Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\..\BAT\GIT_REPOSITORY.ps1" -Azione ReportCommit -Cartella "96_LIB\96_EGUI"
if not defined NAVIGATORE_RUST pause
