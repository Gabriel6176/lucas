# Presupuestos Rust - notas funcionales

## Reglas que no se deben olvidar

- `Ancho Hoja` solo se usa para los tipos Patagonica 9, 10, 11 y 12. Para cualquier otro tipo se guarda como cero.
- El boton `Insumos` del listado de items abre el detalle calculado del item: tipo, codigo, cantidad, precio unitario y total.
- Las formulas se validan con un parser seguro. No se ejecuta `eval` ni codigo almacenado en SQLite.
- El ejecutable que se prueba debe ser el release actualizado:

```powershell
cd app_rust
cargo build --release
Copy-Item .\target\release\presupuestos-desktop.exe .\presupuestos-desktop.exe -Force
```
