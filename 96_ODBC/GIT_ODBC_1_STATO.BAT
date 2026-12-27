@echo off
REM GIT_ODBC_1_STATO.BAT - RUST_96_LIB (micro ODBC) (96_LIB\96_ODBC): stato git della sola cartella del micro (sola lettura).
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\REGOLE.md, regola 2.1 Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\..\BAT\GIT_REPOSITORY.ps1" -Azione Stato -Cartella "96_LIB\96_ODBC"
if not defined NAVIGATORE_RUST pause
