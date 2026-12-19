@echo off
REM GIT_EGUI_2_SALVA.BAT - RUST_96_LIB (micro EGUI) (96_LIB\96_EGUI): commit dei soli file del micro (chiede il messaggio) e push con SI della repository del macro.
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\REGOLE.md, regola 2.1 Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\..\BAT\GIT_REPOSITORY.ps1" -Azione Salva -Chiedi -Cartella "96_LIB\96_EGUI"
if not defined NAVIGATORE_RUST pause
