@echo off
cd /d "%~dp0"
cargo run --locked --quiet -- start %*
pause
