@echo off
REM GIT_LIB_2_SALVA.BAT - RUST_96_LIB (96_LIB): commit (chiede il messaggio) e push con SI, anche dei micro che ha sotto.
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\PROCESSO.md, sezione Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\BAT\GIT_REPOSITORY.ps1" -Azione Salva -Chiedi -Cartella "96_LIB"
if not defined NAVIGATORE_RUST pause
