# Presupuestos Desktop Rust

Aplicación de escritorio nativa para Windows, creada como copia independiente de la aplicación Django existente.

## Estado actual

Esta primera versión contiene una ventana nativa Slint que abre la copia local de `db.sqlite3`, muestra los conteos principales y lista los presupuestos recientes. La base original no se usa ni se modifica.

## Ejecutar

Desde esta carpeta:

```powershell
cargo run
```

Para compilar una versión optimizada:

```powershell
cargo build --release
```

El ejecutable se generará en `target\release\presupuestos-desktop.exe`. Para ejecutarlo fuera de Cargo, mantener `db.sqlite3` junto al ejecutable.

## Próximas fases

1. Migrar el cálculo de fórmulas a un parser seguro sin `eval`.
2. Agregar navegación y CRUD de catálogos, insumos, presupuestos e ítems.
3. Agregar importación/verificación de la base legacy y respaldo.
4. Validar totales contra una muestra de presupuestos Django.

La especificación completa se encuentra en `presupuestos_rust_migracion.spec`.
