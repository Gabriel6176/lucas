# Herramienta de limpieza de persistencia

`defender_cleanup.go` es una utilidad interactiva para Windows. Detecta las
tres tareas programadas identificadas, muestra las carpetas y exclusiones
relacionadas, y pide confirmación antes de eliminarlas.

La herramienta:

- solicita permisos de administrador;
- elimina únicamente las tres tareas conocidas;
- elimina únicamente las carpetas listadas en el código;
- no toca `C:\Windows\SysWOW64` ni archivos personales;
- puede iniciar un análisis completo de Defender;
- pregunta por separado antes de iniciar Defender Offline, que reinicia el equipo.

## Compilar en Windows

Instalar Go desde el sitio oficial y abrir PowerShell en esta carpeta:

```powershell
gofmt -w .\defender_cleanup.go
go build -o .\defender-cleanup.exe .\defender_cleanup.go
```

Ejecutar:

```powershell
.\defender-cleanup.exe
```

La herramienta no ejecuta nada destructivo sin mostrar primero el inventario y
recibir una respuesta afirmativa (`s`, `si` o `sí`).

## Importante

Antes de usarla, desconectar temporalmente el equipo de Internet. Si alguna
carpeta resulta pertenecer a un programa legítimo instalado por el usuario,
detenerse y quitar esa ruta del código antes de compilar.
