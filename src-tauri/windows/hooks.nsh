; Al desinstalar Optimaizer se borra la tarea que lo abría al iniciar sesión (Modo Partida automático).
!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec 'schtasks.exe /Delete /TN "\Optimaizer\Inicio con Windows" /F'
!macroend
