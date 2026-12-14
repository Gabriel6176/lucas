# Especificación de producto y migración
# Presupuestos de aberturas — Django/SQLite -> Rust + Slint

spec_version = "1.0"
language = "es-AR"
source_project = "C:\\Users\\PC\\Python\\Ejercicios\\lucas"
legacy_database = "db.sqlite3"

[objetivo]
descripcion = "Recrear la aplicación de presupuestos de aberturas como una aplicación de escritorio Windows, manteniendo la información existente y mejorando seguridad, validaciones, velocidad y experiencia de uso."
alcance = "Migración funcional del módulo presupuestos; no eliminar ni modificar la aplicación Django original durante la primera etapa."

[stack]
backend = "Rust"
desktop_shell = "Aplicación nativa Rust"
frontend = "Slint (.slint + Rust)"
ui = "Slint Desktop UI, tablas, formularios, diálogos accesibles y soporte de teclado"
database = "SQLite local mediante SQLx o rusqlite"
serializacion = "serde / serde_json"
fechas = "chrono"
decimales = "rust_decimal; nunca usar f64 para precios o totales"
exportacion = "calamine para importar XLSX y rust_xlsxwriter o equivalente para exportar XLSX"

[decisiones_ui]
recomendacion = "Slint + Rust"
motivo = "La aplicación será nativa de escritorio, sin servidor web, navegador embebido ni WebView. Slint permite definir una interfaz moderna en archivos .slint y mantener toda la lógica, base de datos y reglas de negocio en Rust."
pantalla_principal = "Dashboard con búsqueda, filtros, orden por fecha/número, total y acciones rápidas."
navegacion = "Barra lateral: Presupuestos, Catálogos, Insumos, Configuración y Migración/Respaldo."
formularios = "Formularios por secciones con validación inmediata, unidades visibles y resumen de costos fijo a la derecha."
detalle = "Vista de presupuesto con ítems editables, costos por tipo de insumo, totales y recálculo explícito."
tema = "Claro/oscuro, moneda ARS, números con coma decimal y fechas dd/mm/yyyy."
desktop = "Ejecutable Windows autónomo; no iniciar localhost, no abrir navegador y no depender de conexión a internet para operar."
accesibilidad = "Atajos de teclado, navegación por Tab, foco visible, escalado DPI y tamaños de fuente configurables."

[funcionalidades]
autenticacion = "Mantener inicio/cierre de sesión local. Importar usuarios Django únicamente si el usuario lo solicita; no exponer contraseñas ni secretos en logs."
dashboard = "Listar presupuestos y mostrar subtotal, mano de obra, venta, utilidad, flete y total."
presupuestos = "Crear, ver, editar cliente y lugar, recalcular, eliminar con confirmación y crear copia de respaldo."
items = "Crear, editar y eliminar ítems con nombre, cantidad, ancho, alto, ancho de hoja, alto de lama, tipo, color, revestimiento, desperdicio y mosquitero."
insumos = "CRUD de insumos con código, descripción, precio, unidad, color, tipo y fórmula. Importar/exportar catálogos."
catalogos = "CRUD de Lugar, Tipo, Revestimiento, Color y Tipo de Insumo."
configuraciones = "Crear configuraciones de porcentajes y activar una sola configuración a la vez."
detalle_insumos = "Mostrar cantidad calculada, precio unitario y precio total por ítem y por presupuesto, agrupable por tipo de insumo."
respaldo = "Copiar la base SQLite a un archivo fechado antes de migrar o ejecutar cambios destructivos."

[modelo_datos]
tablas = ["users / roles", "lugares", "tipos", "revestimientos", "colores", "tipo_insumos", "insumos", "presupuestos", "items", "detalle_insumos", "porcentaje_configuraciones", "schema_migrations"]
presupuesto_pk = "INTEGER PRIMARY KEY AUTOINCREMENT; preservar los números existentes durante la migración."
dinero = "Persistir en INTEGER de centavos; usar rust_decimal en cálculos. Nunca usar f64 para dinero."
foreign_keys = "Activar PRAGMA foreign_keys = ON y usar transacciones."
indices = "Crear índices para presupuesto.fecha, item.presupuesto_id, detalle_insumo.presupuesto_id, detalle_insumo.item_id, insumo.codigo, insumo.color_id y insumo.tipo_insumo_id."

[calculo_costos]
unidades = "ancho, alto, ancho_hoja y alto_lama ingresan en centímetros; las fórmulas reciben ANCHO, ALTO y ANCHO_HOJA convertidos a metros."
variables = ["CANTIDAD", "ANCHO", "ALTO", "ANCHO_HOJA", "TIPO", "DESPERDICIO", "REVESTIMIENTO", "ALTO_LAMA", "MOSQUITERO"]
regla_formula = "Cada insumo se selecciona por color; calcular su cantidad, multiplicar por cantidad del ítem, redondear a 2 decimales y calcular precio_total."
regla_desperdicio = "El desperdicio adicional se aplica a los insumos cuyo Tipo de Insumo tenga id lógico 1, respetando la regla existente."
porcentajes = "mano_obra, venta y utilidad se aplican al subtotal de tipo de insumo 1; flete se aplica al subtotal de tipos 1,3,4,5,6,7."
redondeo = "ROUND_HALF_UP a dos decimales únicamente en los puntos definidos por la lógica actual; usar pruebas de regresión con presupuestos existentes."

[seguridad_formulas]
problema_actual = "La aplicación Django ejecuta fórmulas guardadas mediante eval(), lo que permite ejecutar código arbitrario si una fórmula es manipulada."
requisito = "No usar eval, scripts embebidos ni ejecución de comandos. Implementar un parser/AST de expresiones aritméticas y condicionales con lista blanca de variables, operadores, números y funciones permitidas."
compatibilidad = "Soportar las fórmulas actuales, incluyendo expresiones condicionales con in/listas, operadores + - * / y paréntesis. Las fórmulas no compatibles deben marcarse como error y nunca producir un costo silenciosamente igual a cero."
error_ui = "Mostrar el insumo, fórmula, variable problemática y permitir corregirla desde Insumos."

[migracion]
entrada = "db.sqlite3 original, en modo solo lectura."
orden = "Crear esquema nuevo, copiar catálogos, copiar presupuestos/items, copiar detalles, copiar configuraciones y validar relaciones."
preservar = "Conservar IDs, fechas, texto, precios, fórmulas y relaciones; registrar un informe de filas copiadas, omitidas y con error."
validacion = "Comparar conteos esperados: 2 lugares, 12 tipos, 9 revestimientos, 5 colores, 7 tipos de insumo, 225 insumos, 87 presupuestos, 531 ítems, 8.024 detalles y 2 configuraciones, salvo cambios confirmados por el usuario."
recalculo = "No recalcular automáticamente durante la importación. Primero preservar detalles históricos; ofrecer una acción separada para recalcular y mostrar diferencias antes de guardar."
encoding = "Leer UTF-8 y corregir/confirmar textos con mojibake observados en comentarios y etiquetas antes de importar datos visibles. No alterar silenciosamente descripciones guardadas."
rollback = "La migración debe ser transaccional y conservar una copia del archivo SQLite original."

[api_rust]
comandos = ["list_presupuestos(filtros)", "create_presupuesto(input)", "update_presupuesto(id, input)", "delete_presupuesto(id)", "create_item(presupuesto_id, input)", "update_item(id, input)", "delete_item(id)", "calculate_item(item_id)", "calculate_presupuesto(presupuesto_id)", "list_detalles(presupuesto_id)", "crud_catalogos()", "crud_insumos()", "crud_configuraciones()", "import_legacy_database(path)", "export_backup(path)"]
errores = "Todos los comandos devuelven Result<T, AppError>; la UI recibe mensajes de error seguros y accionables."

[calidad]
tests_unitarios = "Probar parser de fórmulas, redondeo, desperdicio, porcentajes, validaciones y totales."
tests_migracion = "Probar migración sobre una copia de db.sqlite3 y verificar conteos, claves foráneas y totales de una muestra."
tests_ui = "Probar crear/editar/eliminar presupuesto e ítem, activar configuración, importar y exportar respaldo."
criterio_regresion = "Para una muestra de al menos 10 presupuestos existentes, la diferencia entre total Django y Rust debe ser 0,01 ARS o menor, explicando cualquier diferencia por redondeo corregido."
lint = "cargo fmt, cargo clippy -- -D warnings y validación de archivos .slint."

[entrega]
estructura = ["src/", "ui/", "migrations/", "tests/", "docs/", "README.md"]
documentacion = "Incluir instalación, desarrollo, creación del instalador Windows, formato de respaldo, migración y recuperación."
primera_fase = "Crear una copia de solo lectura del Django existente, ejecutar migración, implementar dashboard y detalle de presupuesto, y validar cálculos antes de agregar mejoras visuales."
no_hacer = "No borrar db.sqlite3, no modificar la aplicación Django original, no sobrescribir datos sin respaldo y no ejecutar fórmulas como código."
