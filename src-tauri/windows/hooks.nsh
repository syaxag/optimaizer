; Al desinstalar Optimaizer se borran las tareas programadas (Modo Partida automático y medición tras reiniciar).
!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec 'schtasks.exe /Delete /TN "\Optimaizer\Inicio con Windows" /F'
  nsExec::Exec 'schtasks.exe /Delete /TN "Optimaizer - medir el despues" /F'
!macroend
