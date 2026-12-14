use crate::formula::{evaluate, FormulaContext};
use rusqlite::{Connection, Result};

pub fn format_ar_number(value: f64) -> String {
    let sign = if value < 0.0 { "-" } else { "" };
    let fixed = format!("{:.2}", value.abs());
    let (integer, decimals) = fixed.split_once('.').unwrap_or((&fixed, "00"));
    let mut grouped = String::new();
    for (index, character) in integer.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(character);
    }
    let grouped: String = grouped.chars().rev().collect();
    format!("{sign}{grouped},{decimals}")
}

pub fn format_ar_currency(value: f64) -> String {
    format!("${}", format_ar_number(value))
}

pub struct DashboardData {
    pub status: String,
    pub totals: String,
    pub budgets: Vec<BudgetRow>,
}

pub struct BudgetRow {
    pub number: String,
    pub client: String,
    pub place: String,
    pub date: String,
    pub time: String,
    pub total: String,
}

pub struct ItemRow {
    pub id: String,
    pub summary: String,
    pub kind: String,
    pub name: String,
    pub quantity: String,
    pub width: String,
    pub height: String,
    pub mosquito: String,
    pub color: String,
    pub covering: String,
    pub waste: String,
    pub cost: String,
}

pub struct ItemInsumoRow {
    pub codigo: String,
    pub descripcion: String,
    pub cantidad: String,
    pub precio: String,
    pub total: String,
    pub tipo: String,
}

pub struct BudgetInsumoRow {
    pub codigo: String,
    pub descripcion: String,
    pub cantidad: String,
    pub cantidad_desperdicio: String,
    pub precio: String,
    pub total: String,
    pub tipo: String,
}

pub struct BudgetInsumoSummary {
    pub tipo: String,
    pub total: String,
}

pub struct BudgetInsumoData {
    pub rows: Vec<BudgetInsumoRow>,
    pub summary: Vec<BudgetInsumoSummary>,
    pub grand_total: String,
}

pub fn load_budget_insumos(
    path: &std::path::Path,
    budget_number: &str,
) -> Result<BudgetInsumoData, String> {
    let budget_number = budget_number
        .trim_start_matches('#')
        .parse::<i64>()
        .map_err(|_| "Presupuesto inválido".to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;

    let mut statement = connection
        .prepare(
            "SELECT i.codigo, i.descripcion, COALESCE(SUM(d.cantidad_usada), 0),
                    COALESCE(SUM(d.cantidad_usada), 0), COALESCE(d.precio_unitario, 0),
                    COALESCE(SUM(d.precio_total), 0), COALESCE(t.nombre, 'Sin Tipo')
             FROM presupuestos_detalleinsumo d
             JOIN presupuestos_insumo i ON i.id = d.insumo_id
             LEFT JOIN presupuestos_tipoinsumo t ON t.id = i.tipo_insumo_id
             WHERE d.presupuesto_id = ?1
             GROUP BY i.id, i.codigo, i.descripcion, d.precio_unitario, i.tipo_insumo_id, t.nombre
             ORDER BY i.tipo_insumo_id, i.codigo",
        )
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([budget_number], |row| {
            let cantidad: f64 = row.get(2)?;
            let cantidad_desperdicio: f64 = row.get(3)?;
            let precio: f64 = row.get(4)?;
            let total: f64 = row.get(5)?;
            Ok(BudgetInsumoRow {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
                cantidad: format_ar_number(cantidad),
                cantidad_desperdicio: format_ar_number(cantidad_desperdicio),
                precio: format_ar_currency(precio),
                total: format_ar_currency(total),
                tipo: row.get(6)?,
            })
        })
        .map_err(|error| error.to_string())?;
    let rows = rows
        .map(|row| row.map_err(|error| error.to_string()))
        .collect::<Result<Vec<_>, _>>()?;

    let mut summary_statement = connection
        .prepare(
            "SELECT COALESCE(t.nombre, 'Sin Tipo'), COALESCE(SUM(d.precio_total), 0)
             FROM presupuestos_detalleinsumo d
             JOIN presupuestos_insumo i ON i.id = d.insumo_id
             LEFT JOIN presupuestos_tipoinsumo t ON t.id = i.tipo_insumo_id
             WHERE d.presupuesto_id = ?1
             GROUP BY i.tipo_insumo_id, t.nombre
             ORDER BY i.tipo_insumo_id",
        )
        .map_err(|error| error.to_string())?;
    let summary = summary_statement
        .query_map([budget_number], |row| {
            let total: f64 = row.get(1)?;
            Ok(BudgetInsumoSummary {
                tipo: row.get(0)?,
                total: format_ar_currency(total),
            })
        })
        .map_err(|error| error.to_string())?
        .map(|row| row.map_err(|error| error.to_string()))
        .collect::<Result<Vec<_>, _>>()?;

    let grand_total: f64 = connection
        .query_row(
            "SELECT COALESCE(SUM(precio_total), 0) FROM presupuestos_detalleinsumo WHERE presupuesto_id = ?1",
            [budget_number],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    Ok(BudgetInsumoData {
        rows,
        summary,
        grand_total: format_ar_currency(grand_total),
    })
}

pub fn recalculate_budget_insumos(
    path: &std::path::Path,
    budget_number: &str,
) -> Result<(), String> {
    let budget_number = budget_number
        .trim_start_matches('#')
        .parse::<i64>()
        .map_err(|_| "Presupuesto inválido".to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let mut statement = connection
        .prepare("SELECT id FROM presupuestos_item WHERE presupuesto_id = ?1 ORDER BY id")
        .map_err(|error| error.to_string())?;
    let item_ids = statement
        .query_map([budget_number], |row| row.get::<_, i64>(0))
        .map_err(|error| error.to_string())?
        .map(|row| row.map_err(|error| error.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    for item_id in item_ids {
        recalculate_item(&connection, item_id, budget_number)?;
    }
    Ok(())
}

pub fn load_item_insumos(
    path: &std::path::Path,
    item_id: &str,
) -> Result<Vec<ItemInsumoRow>, String> {
    let id = item_id
        .parse::<i64>()
        .map_err(|_| "Ítem inválido".to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let mut statement = connection.prepare("SELECT i.codigo, i.descripcion, d.cantidad_usada, d.precio_unitario, d.precio_total, COALESCE(t.nombre, 'Sin Tipo') FROM presupuestos_detalleinsumo d JOIN presupuestos_insumo i ON i.id=d.insumo_id LEFT JOIN presupuestos_tipoinsumo t ON t.id=i.tipo_insumo_id WHERE d.item_id=?1 ORDER BY t.id, i.codigo").map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([id], |row| {
            let cantidad: f64 = row.get(2)?;
            let precio: f64 = row.get(3)?;
            let total: f64 = row.get(4)?;
            Ok(ItemInsumoRow {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
                cantidad: format_ar_number(cantidad),
                precio: format_ar_currency(precio),
                total: format_ar_currency(total),
                tipo: row.get(5)?,
            })
        })
        .map_err(|error| error.to_string())?;
    rows.map(|row| row.map_err(|error| error.to_string()))
        .collect()
}

pub struct ItemFormData {
    pub id: String,
    pub name: String,
    pub quantity: String,
    pub width: String,
    pub height: String,
    pub leaf_width: String,
    pub lama_height: String,
    pub waste: String,
    pub type_index: i32,
    pub color_index: i32,
    pub covering_index: i32,
    pub mosquito: bool,
}

pub struct CatalogData {
    pub types: Vec<String>,
    pub colors: Vec<String>,
    pub coverings: Vec<String>,
    pub places: Vec<String>,
}

pub struct InsumoRow {
    pub id: String,
    pub codigo: String,
    pub descripcion: String,
    pub precio: String,
    pub unidad: String,
    pub formula: String,
    pub color: String,
    pub tipo: String,
    pub color_index: i32,
    pub tipo_index: i32,
}

pub fn load_insumos(path: &std::path::Path, search: &str) -> Result<Vec<InsumoRow>, String> {
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let pattern = format!("%{}%", search.trim());
    let mut statement = connection.prepare("SELECT i.id, i.codigo, i.descripcion, i.precio, i.unidad_medida, i.formula, COALESCE(c.nombre, ''), COALESCE(t.nombre, ''), COALESCE(i.color_id, 0), COALESCE(i.tipo_insumo_id, 0) FROM presupuestos_insumo i LEFT JOIN presupuestos_color c ON c.id = i.color_id LEFT JOIN presupuestos_tipoinsumo t ON t.id = i.tipo_insumo_id WHERE i.codigo LIKE ?1 OR i.descripcion LIKE ?1 OR i.formula LIKE ?1 ORDER BY i.codigo, i.id").map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([pattern], |row| {
            let precio: f64 = row.get(3)?;
            let color_id: i64 = row.get(8)?;
            let tipo_id: i64 = row.get(9)?;
            Ok(InsumoRow {
                id: row.get::<_, i64>(0)?.to_string(),
                codigo: row.get(1)?,
                descripcion: row.get(2)?,
                precio: format_ar_number(precio),
                unidad: row.get(4)?,
                formula: row.get(5)?,
                color: row.get(6)?,
                tipo: row.get(7)?,
                color_index: color_id.saturating_sub(1) as i32,
                tipo_index: tipo_id.saturating_sub(1) as i32,
            })
        })
        .map_err(|error| error.to_string())?;
    rows.map(|row| row.map_err(|error| error.to_string()))
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn save_insumo(
    path: &std::path::Path,
    id: &str,
    codigo: &str,
    descripcion: &str,
    precio: &str,
    unidad: &str,
    formula: &str,
    color_index: i32,
    tipo_index: i32,
) -> Result<(), String> {
    let codigo = codigo.trim();
    let descripcion = descripcion.trim();
    let unidad = unidad.trim();
    let formula = formula.trim();
    if codigo.is_empty() || descripcion.is_empty() || unidad.is_empty() || formula.is_empty() {
        return Err("Código, descripción, unidad y fórmula son obligatorios".into());
    }
    let precio = parse_decimal(precio, "Precio")?;
    if precio < 0.0 {
        return Err("El precio no puede ser negativo".into());
    }
    evaluate(
        formula,
        FormulaContext {
            tipo: 1,
            revestimiento: 1,
            mosquito: false,
            ancho: 1.0,
            alto: 1.0,
            ancho_hoja: 1.0,
            alto_lama: 1.0,
        },
    )
    .map_err(|error| format!("Fórmula inválida: {error}"))?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let color_id = color_index as i64 + 1;
    let tipo_id = tipo_index as i64 + 1;
    if id.trim().is_empty() {
        connection.execute("INSERT INTO presupuestos_insumo (codigo, descripcion, precio, unidad_medida, formula, color_id, tipo_insumo_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", rusqlite::params![codigo, descripcion, precio, unidad, formula, color_id, tipo_id]).map_err(|error| error.to_string())?;
    } else {
        let id = id
            .parse::<i64>()
            .map_err(|_| "Insumo inválido".to_string())?;
        let changed = connection.execute("UPDATE presupuestos_insumo SET codigo=?1, descripcion=?2, precio=?3, unidad_medida=?4, formula=?5, color_id=?6, tipo_insumo_id=?7 WHERE id=?8", rusqlite::params![codigo, descripcion, precio, unidad, formula, color_id, tipo_id, id]).map_err(|error| error.to_string())?;
        if changed == 0 {
            return Err("No se encontró el insumo seleccionado".into());
        }
    }
    Ok(())
}

pub fn delete_insumo(path: &std::path::Path, id: &str) -> Result<(), String> {
    let id = id
        .parse::<i64>()
        .map_err(|_| "Insumo inválido".to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let used: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM presupuestos_detalleinsumo WHERE insumo_id=?1",
            [id],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;
    if used > 0 {
        return Err("No se puede eliminar: el insumo ya está usado en presupuestos".into());
    }
    let changed = connection
        .execute("DELETE FROM presupuestos_insumo WHERE id=?1", [id])
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("No se encontró el insumo seleccionado".into());
    }
    Ok(())
}

pub struct BudgetSummary {
    pub total_m2: String,
    pub price_m2: String,
    pub subtotal: String,
    pub mano_obra: String,
    pub mano_obra_percent: String,
    pub venta: String,
    pub venta_percent: String,
    pub utilidad: String,
    pub utilidad_percent: String,
    pub flete: String,
    pub flete_percent: String,
    pub total: String,
    pub breakdown: Vec<String>,
}

pub fn load_dashboard(path: &std::path::Path) -> Result<DashboardData> {
    let connection = Connection::open(path)?;
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;

    let budget_count: i64 =
        connection.query_row("SELECT COUNT(*) FROM presupuestos_presupuesto", [], |row| {
            row.get(0)
        })?;
    let item_count: i64 =
        connection.query_row("SELECT COUNT(*) FROM presupuestos_item", [], |row| {
            row.get(0)
        })?;
    let input_count: i64 =
        connection.query_row("SELECT COUNT(*) FROM presupuestos_insumo", [], |row| {
            row.get(0)
        })?;

    let mut statement = connection.prepare(
        "SELECT p.numero, p.cliente, COALESCE(l.nombre, ''), substr(p.fecha, 1, 10), substr(p.fecha, 12, 5),
                COALESCE((SELECT SUM(d.precio_total) FROM presupuestos_detalleinsumo d WHERE d.presupuesto_id = p.numero), 0)
         FROM presupuestos_presupuesto p LEFT JOIN presupuestos_lugar l ON l.id = p.lugar_id
         ORDER BY p.fecha DESC, p.numero DESC",
    )?;
    let rows = statement.query_map([], |row| {
        let number: i64 = row.get(0)?;
        let client: String = row.get(1)?;
        let place: String = row.get(2)?;
        let date: String = row.get(3)?;
        let time: String = row.get(4)?;
        let total: f64 = row.get(5)?;
        Ok(BudgetRow {
            number: format!("#{number}"),
            client,
            place,
            date,
            time,
            total: format_ar_currency(total),
        })
    })?;

    let mut budgets = Vec::new();
    for row in rows {
        budgets.push(row?);
    }

    Ok(DashboardData {
        status: format!("Base cargada correctamente: {}", path.display()),
        totals: format!(
            "{} presupuestos   ·   {} ítems   ·   {} insumos",
            budget_count, item_count, input_count
        ),
        budgets,
    })
}

pub fn create_budget(
    path: &std::path::Path,
    client: &str,
    place_index: i32,
) -> Result<i64, String> {
    let client = client.trim();
    if client.is_empty() {
        return Err("Ingresá el nombre del cliente".to_string());
    }
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let place_id: i64 = connection
        .query_row(
            "SELECT id FROM presupuestos_lugar ORDER BY id LIMIT 1 OFFSET ?1",
            [place_index.max(0)],
            |row| row.get(0),
        )
        .map_err(|_| "No hay lugares cargados en la base".to_string())?;
    connection
        .execute(
            "INSERT INTO presupuestos_presupuesto (cliente, fecha, lugar_id) VALUES (?1, datetime('now'), ?2)",
            rusqlite::params![client, place_id],
        )
        .map_err(|error| error.to_string())?;
    Ok(connection.last_insert_rowid())
}

pub fn update_budget(path: &std::path::Path, number: &str, client: &str) -> Result<(), String> {
    let number = number
        .trim_start_matches('#')
        .parse::<i64>()
        .map_err(|_| "Seleccioná un presupuesto válido".to_string())?;
    let client = client.trim();
    if client.is_empty() {
        return Err("Ingresá el nombre del cliente".to_string());
    }
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let changed = connection
        .execute(
            "UPDATE presupuestos_presupuesto SET cliente = ?1 WHERE numero = ?2",
            rusqlite::params![client, number],
        )
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("No se encontró el presupuesto seleccionado".to_string());
    }
    Ok(())
}

pub fn delete_budget(path: &std::path::Path, number: &str) -> Result<(), String> {
    let number = number
        .trim_start_matches('#')
        .parse::<i64>()
        .map_err(|_| "Seleccioná un presupuesto para eliminar".to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let transaction = connection
        .unchecked_transaction()
        .map_err(|error| error.to_string())?;
    transaction
        .execute(
            "DELETE FROM presupuestos_detalleinsumo WHERE presupuesto_id = ?1",
            [number],
        )
        .map_err(|error| error.to_string())?;
    transaction
        .execute(
            "DELETE FROM presupuestos_item WHERE presupuesto_id = ?1",
            [number],
        )
        .map_err(|error| error.to_string())?;
    let changed = transaction
        .execute(
            "DELETE FROM presupuestos_presupuesto WHERE numero = ?1",
            [number],
        )
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("No se encontró el presupuesto seleccionado".to_string());
    }
    transaction.commit().map_err(|error| error.to_string())?;
    Ok(())
}

pub fn load_items(path: &std::path::Path, budget_number: &str) -> Result<Vec<ItemRow>, String> {
    let budget_number = budget_number
        .trim_start_matches('#')
        .parse::<i64>()
        .map_err(|_| "Presupuesto inválido".to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let mut statement = connection.prepare(
        "SELECT i.id, COALESCE(i.nombre_item, ''), i.cantidad, COALESCE(i.ancho, 0), COALESCE(i.alto, 0), t.detalle, COALESCE(c.nombre, ''), COALESCE(r.nombre, ''), i.desperdicio, COALESCE(i.mosquitero, 0), COALESCE((SELECT SUM(d.precio_total) FROM presupuestos_detalleinsumo d WHERE d.item_id = i.id), 0)
         FROM presupuestos_item i JOIN presupuestos_tipo t ON t.id = i.tipo_id
         JOIN presupuestos_color c ON c.id = i.color_id JOIN presupuestos_revestimiento r ON r.id = i.revestimiento_id
         WHERE i.presupuesto_id = ?1 ORDER BY i.id",
    ).map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([budget_number], |row| {
            let id: i64 = row.get(0)?;
            let name: String = row.get(1)?;
            let quantity: i64 = row.get(2)?;
            let width: f64 = row.get(3)?;
            let height: f64 = row.get(4)?;
            let kind: String = row.get(5)?;
            let color: String = row.get(6)?;
            let covering: String = row.get(7)?;
            let waste: f64 = row.get(8)?;
            let mosquito: i64 = row.get(9)?;
            let cost: f64 = row.get(10)?;
            Ok(ItemRow {
                id: id.to_string(),
                summary: format!(
                    "#{id}   ·   {}   ·   Cantidad: {quantity}   ·   {} x {} cm   ·   {kind}",
                    if name.is_empty() { "Sin nombre" } else { &name },
                    format_ar_number(width),
                    format_ar_number(height)
                ),
                kind,
                name,
                quantity: quantity.to_string(),
                width: format_ar_number(width),
                height: format_ar_number(height),
                mosquito: if mosquito != 0 {
                    "Sí".to_string()
                } else {
                    "No".to_string()
                },
                color,
                covering,
                waste: format_ar_number(waste),
                cost: format_ar_currency(cost),
            })
        })
        .map_err(|error| error.to_string())?;
    rows.map(|row| row.map_err(|error| error.to_string()))
        .collect()
}

pub fn load_summary(path: &std::path::Path, budget_number: &str) -> Result<BudgetSummary, String> {
    let id = budget_number
        .trim_start_matches('#')
        .parse::<i64>()
        .map_err(|_| "Presupuesto inválido".to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let total_m2: f64 = connection.query_row("SELECT COALESCE(SUM((COALESCE(ancho,0) * COALESCE(alto,0) / 10000.0) * cantidad),0) FROM presupuestos_item WHERE presupuesto_id=?1", [id], |r| r.get(0)).map_err(|e| e.to_string())?;
    let subtotal: f64 = connection.query_row("SELECT COALESCE(SUM(precio_total),0) FROM presupuestos_detalleinsumo WHERE presupuesto_id=?1", [id], |r| r.get(0)).map_err(|e| e.to_string())?;
    let base: f64 = connection.query_row("SELECT COALESCE(SUM(d.precio_total),0) FROM presupuestos_detalleinsumo d JOIN presupuestos_insumo i ON i.id=d.insumo_id WHERE d.presupuesto_id=?1 AND i.tipo_insumo_id=1", [id], |r| r.get(0)).map_err(|e| e.to_string())?;
    let freight_base: f64 = connection.query_row("SELECT COALESCE(SUM(d.precio_total),0) FROM presupuestos_detalleinsumo d JOIN presupuestos_insumo i ON i.id=d.insumo_id WHERE d.presupuesto_id=?1 AND i.tipo_insumo_id IN (1,3,4,5,6,7)", [id], |r| r.get(0)).map_err(|e| e.to_string())?;
    let (labor_p, sale_p, utility_p, freight_p): (f64,f64,f64,f64) = connection.query_row("SELECT mano_obra_porcentaje, venta_porcentaje, utilidad_porcentaje, flete_porcentaje FROM presupuestos_porcentajeconfiguracion WHERE activo=1 LIMIT 1", [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap_or((40.0,30.0,85.0,12.0));
    let labor = base * labor_p / 100.0;
    let sale = base * sale_p / 100.0;
    let utility = base * utility_p / 100.0;
    let freight = freight_base * freight_p / 100.0;
    let total = subtotal + labor + sale + utility + freight;
    let price_m2 = if total_m2 > 0.0 {
        total / total_m2
    } else {
        0.0
    };
    let mut statement = connection.prepare("SELECT COALESCE(t.nombre,'Sin Tipo'), COALESCE(SUM(d.precio_total),0) FROM presupuestos_detalleinsumo d JOIN presupuestos_insumo i ON i.id=d.insumo_id LEFT JOIN presupuestos_tipoinsumo t ON t.id=i.tipo_insumo_id WHERE d.presupuesto_id=?1 GROUP BY i.tipo_insumo_id, t.nombre ORDER BY i.tipo_insumo_id").map_err(|e| e.to_string())?;
    let rows = statement
        .query_map([id], |r| {
            let name: String = r.get(0)?;
            let value: f64 = r.get(1)?;
            Ok(format!("{name}: {}", format_ar_currency(value)))
        })
        .map_err(|e| e.to_string())?;
    let breakdown = rows
        .map(|r| r.map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(BudgetSummary {
        total_m2: format_ar_number(total_m2),
        price_m2: format_ar_currency(price_m2),
        subtotal: format_ar_currency(subtotal),
        mano_obra: format_ar_currency(labor),
        mano_obra_percent: format!("{}%", format_ar_number(labor_p)),
        venta: format_ar_currency(sale),
        venta_percent: format!("{}%", format_ar_number(sale_p)),
        utilidad: format_ar_currency(utility),
        utilidad_percent: format!("{}%", format_ar_number(utility_p)),
        flete: format_ar_currency(freight),
        flete_percent: format!("{}%", format_ar_number(freight_p)),
        total: format_ar_currency(total),
        breakdown,
    })
}

pub fn load_catalogs(path: &std::path::Path) -> Result<CatalogData, String> {
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let list = |table: &str, column: &str| -> Result<Vec<String>, String> {
        let mut statement = connection
            .prepare(&format!("SELECT {column} FROM {table} ORDER BY id"))
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|error| error.to_string())?;
        rows.map(|row| row.map_err(|error| error.to_string()))
            .collect()
    };
    Ok(CatalogData {
        types: list("presupuestos_tipo", "detalle")?,
        colors: list("presupuestos_color", "nombre")?,
        coverings: list("presupuestos_revestimiento", "nombre")?,
        places: list("presupuestos_lugar", "nombre")?,
    })
}

pub fn load_item(path: &std::path::Path, item_id: &str) -> Result<ItemFormData, String> {
    let id = item_id
        .parse::<i64>()
        .map_err(|_| "Ítem inválido".to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    connection.query_row(
        "SELECT id, COALESCE(nombre_item,''), cantidad, COALESCE(ancho,0), COALESCE(alto,0), COALESCE(ancho_hoja,0), COALESCE(alto_lama,0), desperdicio, tipo_id, color_id, revestimiento_id, COALESCE(mosquitero,0)
         FROM presupuestos_item WHERE id = ?1",
        [id],
        |row| {
            Ok(ItemFormData {
                id: row.get::<_, i64>(0)?.to_string(), name: row.get(1)?, quantity: row.get::<_, i64>(2)?.to_string(),
                width: row.get::<_, f64>(3)?.to_string(), height: row.get::<_, f64>(4)?.to_string(), leaf_width: row.get::<_, f64>(5)?.to_string(), lama_height: row.get::<_, f64>(6)?.to_string(), waste: row.get::<_, f64>(7)?.to_string(),
                type_index: row.get::<_, i64>(8)?.saturating_sub(1) as i32, color_index: row.get::<_, i64>(9)?.saturating_sub(1) as i32, covering_index: row.get::<_, i64>(10)?.saturating_sub(1) as i32, mosquito: row.get::<_, i64>(11)? != 0,
            })
        },
    ).map_err(|error| error.to_string())
}

fn parse_decimal(value: &str, field: &str) -> Result<f64, String> {
    value
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .map_err(|_| format!("{field} debe ser numérico"))
}

fn recalculate_item(connection: &Connection, item_id: i64, budget_id: i64) -> Result<(), String> {
    let (quantity, ancho, alto, ancho_hoja, alto_lama, tipo, color, revestimiento, waste, mosquito): (i64,f64,f64,f64,f64,i64,i64,i64,f64,i64) = connection.query_row("SELECT i.cantidad,COALESCE(i.ancho,0),COALESCE(i.alto,0),COALESCE(i.ancho_hoja,0),COALESCE(i.alto_lama,0),t.numero,i.color_id,i.revestimiento_id,i.desperdicio,COALESCE(i.mosquitero,0) FROM presupuestos_item i JOIN presupuestos_tipo t ON t.id=i.tipo_id WHERE i.id=?1", [item_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?,r.get(8)?,r.get(9)?))).map_err(|e| e.to_string())?;
    connection
        .execute(
            "DELETE FROM presupuestos_detalleinsumo WHERE item_id=?1",
            [item_id],
        )
        .map_err(|e| e.to_string())?;
    let mut stmt = connection.prepare("SELECT id,precio,tipo_insumo_id,COALESCE(formula,'') FROM presupuestos_insumo WHERE color_id=?1").map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([color], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, f64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        let (insumo_id, precio, tipo_insumo, formula) = row.map_err(|e| e.to_string())?;
        let base = match evaluate(
            &formula,
            FormulaContext {
                tipo,
                revestimiento,
                mosquito: mosquito != 0,
                ancho: ancho / 100.0,
                alto: alto / 100.0,
                ancho_hoja: ancho_hoja / 100.0,
                alto_lama: if revestimiento == 6 || revestimiento == 8 {
                    alto_lama
                } else {
                    0.0
                },
            },
        ) {
            Ok(value) => value,
            // Django descarta las fórmulas legacy que no puede evaluar.
            Err(_) => continue,
        };
        let mut used = (base * quantity as f64 * 100.0).round() / 100.0;
        if tipo_insumo == 1 {
            used = (used * (1.0 + waste / 100.0) * 100.0).round() / 100.0;
        }
        if used > 0.0 {
            let total = (used * precio * 100.0).round() / 100.0;
            connection.execute("INSERT INTO presupuestos_detalleinsumo (cantidad_usada,precio_unitario,precio_total,insumo_id,presupuesto_id,item_id) VALUES (?1,?2,?3,?4,?5,?6)", rusqlite::params![used,precio,total,insumo_id,budget_id,item_id]).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn save_item(
    path: &std::path::Path,
    budget_number: &str,
    item_id: &str,
    name: &str,
    quantity: &str,
    width: &str,
    height: &str,
    leaf_width: &str,
    lama_height: &str,
    waste: &str,
    type_index: i32,
    color_index: i32,
    covering_index: i32,
    mosquito: bool,
) -> Result<(), String> {
    let budget_number = budget_number
        .trim_start_matches('#')
        .parse::<i64>()
        .map_err(|_| "Presupuesto inválido".to_string())?;
    let quantity = quantity
        .trim()
        .parse::<i64>()
        .map_err(|_| "Cantidad debe ser un número entero".to_string())?;
    if quantity < 1 {
        return Err("La cantidad debe ser mayor que cero".to_string());
    }
    let width = parse_decimal(width, "Ancho")?;
    let height = parse_decimal(height, "Alto")?;
    let leaf_width = parse_decimal(leaf_width, "Ancho de hoja")?;
    let lama_height = parse_decimal(lama_height, "Alto de lama")?;
    let waste = parse_decimal(waste, "Desperdicio")?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let type_id = type_index as i64 + 1;
    let color_id = color_index as i64 + 1;
    let covering_id = covering_index as i64 + 1;
    // Django solo muestra y conserva Ancho de Hoja para los tipos Patagónica (9..12).
    let leaf_width = if (9..=12).contains(&type_id) {
        leaf_width
    } else {
        0.0
    };
    if item_id.trim().is_empty() {
        connection.execute("INSERT INTO presupuestos_item (cantidad, ancho, alto, desperdicio, color_id, presupuesto_id, revestimiento_id, tipo_id, ancho_hoja, alto_lama, mosquitero, nombre_item) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)", rusqlite::params![quantity,width,height,waste,color_id,budget_number,covering_id,type_id,leaf_width,lama_height,mosquito as i64,name.trim()]).map_err(|error| error.to_string())?;
        recalculate_item(&connection, connection.last_insert_rowid(), budget_number)?;
    } else {
        let id = item_id
            .parse::<i64>()
            .map_err(|_| "Ítem inválido".to_string())?;
        connection.execute("UPDATE presupuestos_item SET cantidad=?1, ancho=?2, alto=?3, desperdicio=?4, color_id=?5, revestimiento_id=?6, tipo_id=?7, ancho_hoja=?8, alto_lama=?9, mosquitero=?10, nombre_item=?11 WHERE id=?12 AND presupuesto_id=?13", rusqlite::params![quantity,width,height,waste,color_id,covering_id,type_id,leaf_width,lama_height,mosquito as i64,name.trim(),id,budget_number]).map_err(|error| error.to_string())?;
        recalculate_item(&connection, id, budget_number)?;
    }
    Ok(())
}

pub fn delete_item(path: &std::path::Path, item_id: &str) -> Result<(), String> {
    let id = item_id
        .parse::<i64>()
        .map_err(|_| "Seleccioná un ítem válido".to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    connection
        .execute(
            "DELETE FROM presupuestos_detalleinsumo WHERE item_id = ?1",
            [id],
        )
        .map_err(|error| error.to_string())?;
    let changed = connection
        .execute("DELETE FROM presupuestos_item WHERE id = ?1", [id])
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("No se encontró el ítem seleccionado".to_string());
    }
    Ok(())
}
