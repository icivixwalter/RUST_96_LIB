@echo off
REM GIT_ODBC_7_CREA_GITHUB.BAT - RUST_96_LIB (micro ODBC) (96_LIB\96_ODBC): crea su GitHub la repository del macro (se manca): git init, .gitignore, origin e pagina del sito.
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\REGOLE.md, regola 2.1 Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\..\BAT\GIT_REPOSITORY.ps1" -Azione Crea -Cartella "96_LIB\96_ODBC"
if not defined NAVIGATORE_RUST pause
