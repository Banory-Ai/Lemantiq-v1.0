@echo off
REM ============================================================================
REM Consolidation automatique de l'index Andeks
REM ============================================================================
REM Ce script consolide l'index (applique les suppressions et optimise)
REM À planifier hebdomadairement (ex: dimanche 3h du matin)
REM ============================================================================

echo ========================================
echo  ANDEKS - Consolidation de l'index
echo ========================================
echo.

REM Chemins (à adapter)
set INDEX_PATH=C:\Users\xxx\Downloads\Andeks-v1\index.lemantiq
set LEMANTIQ_EXE=C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe

echo [%date% %time%] Debut de la consolidation...
echo Index : %INDEX_PATH%
echo.

REM Vérification de l'existence de l'index
if not exist "%INDEX_PATH%" (
    echo ERREUR : Index introuvable !
    echo Chemin : %INDEX_PATH%
    exit /b 1
)

REM Vérification de l'exécutable
if not exist "%LEMANTIQ_EXE%" (
    echo ERREUR : Executable lemantiq introuvable !
    echo Chemin : %LEMANTIQ_EXE%
    echo.
    echo Conseil : Compilez d'abord en mode release avec :
    echo   cargo build --release
    exit /b 1
)

REM Exécution de la consolidation
echo Consolidation en cours...
"%LEMANTIQ_EXE%" consolidate "%INDEX_PATH%"

if %ERRORLEVEL% EQU 0 (
    echo.
    echo ========================================
    echo  Consolidation terminee avec succes !
    echo ========================================
    echo [%date% %time%] Fin de la consolidation
) else (
    echo.
    echo ========================================
    echo  ERREUR lors de la consolidation
    echo ========================================
    exit /b %ERRORLEVEL%
)

echo.
pause
