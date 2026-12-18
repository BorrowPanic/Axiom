@echo off
cd /d "%~dp0"
if not exist axiom.exe (echo Run START.bat first & pause & exit /b 1)
python -m pip install python-chess || exit /b 1
python -c "import torch; assert torch.cuda.is_available()" || python -m pip install torch --index-url https://download.pytorch.org/whl/cu128 || exit /b 1
python tools\collect.py --games 10 --nodes 5000 --seed %RANDOM% || exit /b 1
python tools\train.py --device auto || exit /b 1
pause
