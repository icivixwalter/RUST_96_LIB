@echo off
REM GIT_LIB_6_APRI_GITHUB.BAT - RUST_96_LIB (96_LIB): apre nel browser la pagina GitHub della cartella.
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\REGOLE.md, regola 2.1 Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\BAT\GIT_REPOSITORY.ps1" -Azione GitHub -Cartella "96_LIB"
if not defined NAVIGATORE_RUST pause
