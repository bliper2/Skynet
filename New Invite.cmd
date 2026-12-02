@echo off
cd /d "%~dp0"
cargo run --locked --quiet -- invite
pause
