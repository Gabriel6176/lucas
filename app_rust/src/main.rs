mod db;
mod formula;

use db::{
    create_budget, delete_budget, delete_insumo, delete_item, load_budget_insumos, load_catalogs,
    load_dashboard, load_insumos, load_item, load_item_insumos, load_items, load_summary,
    recalculate_budget_insumos, save_insumo, save_item, update_budget, DashboardData,
};
use slint::{ComponentHandle, ModelRc, PhysicalSize, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

slint::include_modules!();

mod detalle_preview {
    include!(concat!(env!("OUT_DIR"), "/detalle_preview.rs"));
}
mod nuevo_presupuesto {
    include!(concat!(env!("OUT_DIR"), "/nuevo_presupuesto.rs"));
}
mod nuevo_item {
    include!(concat!(env!("OUT_DIR"), "/nuevo_item.rs"));
}
mod insumos {
    include!(concat!(env!("OUT_DIR"), "/insumos.rs"));
}
mod item_insumos {
    include!(concat!(env!("OUT_DIR"), "/item_insumos.rs"));
}
mod budget_insumos {
    include!(concat!(env!("OUT_DIR"), "/budget_insumos.rs"));
}
use budget_insumos::BudgetInsumosWindow;
use detalle_preview::DetallePreview;
use insumos::InsumosWindow;
use item_insumos::ItemInsumosWindow;

fn fit_window_to_screen<W: ComponentHandle>(window: &W, screen_size: PhysicalSize) {
    window.window().set_size(screen_size);
    let _ = window.show();
    window.window().set_maximized(true);
}
use nuevo_item::NuevoItemWindow;
use nuevo_presupuesto::NuevoPresupuestoWindow;

fn apply_dashboard(ui: &AppWindow, data: DashboardData) {
    ui.set_status_text(data.status.into());
    ui.set_totals_text(data.totals.into());
    let rows = data
        .budgets
        .into_iter()
        .map(|budget| BudgetRow {
            number: budget.number.into(),
            client: budget.client.into(),
            place: budget.place.into(),
            date: budget.date.into(),
            time: budget.time.into(),
            total: budget.total.into(),
        })
        .collect::<Vec<BudgetRow>>();
    ui.set_budgets(ModelRc::from(Rc::new(VecModel::from(rows))));
}

fn apply_items(ui: &AppWindow, path: &std::path::Path, budget_number: &str) {
    if let Ok(items) = load_items(path, budget_number) {
        let rows = items
            .into_iter()
            .map(|item| ItemRow {
                id: item.id.into(),
                summary: item.summary.into(),
                kind: item.kind.into(),
                name: item.name.into(),
                quantity: item.quantity.into(),
                width: item.width.into(),
                height: item.height.into(),
                mosquito: item.mosquito.into(),
                color: item.color.into(),
                covering: item.covering.into(),
                waste: item.waste.into(),
                cost: item.cost.into(),
            })
            .collect::<Vec<ItemRow>>();
        ui.set_items(ModelRc::from(Rc::new(VecModel::from(rows))));
    }
}

fn apply_summary(ui: &AppWindow, path: &std::path::Path, budget_number: &str) {
    if let Ok(summary) = load_summary(path, budget_number) {
        ui.set_total_m2(summary.total_m2.clone().into());
        ui.set_price_m2(summary.price_m2.into());
        ui.set_subtotal(summary.subtotal.clone().into());
        ui.set_mano_obra(summary.mano_obra.into());
        ui.set_mano_obra_percent(summary.mano_obra_percent.into());
        ui.set_venta(summary.venta.into());
        ui.set_venta_percent(summary.venta_percent.into());
        ui.set_utilidad(summary.utilidad.into());
        ui.set_utilidad_percent(summary.utilidad_percent.into());
        ui.set_flete(summary.flete.into());
        ui.set_flete_percent(summary.flete_percent.into());
        ui.set_total(summary.total.into());
        ui.set_summary_lines(ModelRc::from(Rc::new(VecModel::from(
            summary
                .breakdown
                .iter()
                .cloned()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        ))));
        let (mut labels, mut values): (Vec<_>, Vec<_>) = summary
            .breakdown
            .into_iter()
            .map(|line| {
                line.split_once(": ")
                    .map(|(label, value)| (label.to_string(), value.to_string()))
                    .unwrap_or((line, String::new()))
            })
            .unzip();
        labels.insert(0, "Total m²".to_string());
        values.insert(0, summary.total_m2.clone());
        labels.push("Sub-Total".to_string());
        values.push(summary.subtotal.clone());
        ui.set_summary_labels(ModelRc::from(Rc::new(VecModel::from(
            labels
                .into_iter()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        ))));
        ui.set_summary_values(ModelRc::from(Rc::new(VecModel::from(
            values
                .into_iter()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        ))));
    }
}

fn apply_preview_items(detail: &DetallePreview, path: &std::path::Path, budget_number: &str) {
    if let Ok(items) = load_items(path, budget_number) {
        let rows = items
            .into_iter()
            .map(|item| detalle_preview::PreviewItem {
                id: item.id.into(),
                kind: item.kind.into(),
                name: item.name.into(),
                quantity: item.quantity.into(),
                width: item.width.into(),
                height: item.height.into(),
                mosquito: item.mosquito.into(),
                color: item.color.into(),
                covering: item.covering.into(),
                waste: item.waste.into(),
                cost: item.cost.into(),
            })
            .collect::<Vec<_>>();
        detail.set_items(ModelRc::from(Rc::new(VecModel::from(rows))));
    }
}

fn apply_insumos(window: &InsumosWindow, path: &std::path::Path, search: &str) {
    if let Ok(rows) = load_insumos(path, search) {
        let rows = rows
            .into_iter()
            .map(|row| insumos::InsumoRow {
                id: row.id.into(),
                codigo: row.codigo.into(),
                descripcion: row.descripcion.into(),
                precio: row.precio.into(),
                unidad: row.unidad.into(),
                formula: row.formula.into(),
                color: row.color.into(),
                tipo: row.tipo.into(),
                color_index: row.color_index,
                tipo_index: row.tipo_index,
            })
            .collect::<Vec<_>>();
        window.set_insumos(ModelRc::from(Rc::new(VecModel::from(rows))));
    }
}

fn apply_item_insumos(window: &ItemInsumosWindow, path: &std::path::Path, item_id: &str) {
    if let Ok(rows) = load_item_insumos(path, item_id) {
        let rows = rows
            .into_iter()
            .map(|row| item_insumos::ItemInsumoRow {
                codigo: row.codigo.into(),
                descripcion: row.descripcion.into(),
                cantidad: row.cantidad.into(),
                precio: row.precio.into(),
                total: row.total.into(),
                tipo: row.tipo.into(),
            })
            .collect::<Vec<_>>();
        window.set_insumos(ModelRc::from(Rc::new(VecModel::from(rows))));
    }
}

fn apply_budget_insumos(window: &BudgetInsumosWindow, path: &std::path::Path, budget_number: &str) {
    if let Ok(data) = load_budget_insumos(path, budget_number) {
        let rows = data
            .rows
            .into_iter()
            .map(|row| budget_insumos::BudgetInsumoRow {
                codigo: row.codigo.into(),
                descripcion: row.descripcion.into(),
                cantidad: row.cantidad.into(),
                cantidad_desperdicio: row.cantidad_desperdicio.into(),
                precio: row.precio.into(),
                total: row.total.into(),
                tipo: row.tipo.into(),
            })
            .collect::<Vec<_>>();
        let summary = data
            .summary
            .into_iter()
            .map(|row| budget_insumos::BudgetInsumoSummary {
                tipo: row.tipo.into(),
                total: row.total.into(),
            })
            .collect::<Vec<_>>();
        window.set_insumos(ModelRc::from(Rc::new(VecModel::from(rows))));
        window.set_resumen(ModelRc::from(Rc::new(VecModel::from(summary))));
        window.set_total_general(data.grand_total.into());
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = AppWindow::new()?;
    ui.window().set_size(PhysicalSize {
        width: 800,
        height: 600,
    });
    ui.window().show()?;
    let screen_size = ui.window().size();

    ui.on_exit_app(|| {
        let _ = slint::quit_event_loop();
    });
    let db_path = std::env::current_exe()?
        .parent()
        .ok_or("No se pudo determinar la carpeta de la aplicación")?
        .join("db.sqlite3");

    let refresh_ui = ui.as_weak();
    let refresh_path = db_path.clone();
    ui.on_refresh_requested(move || {
        if let Some(ui) = refresh_ui.upgrade() {
            match load_dashboard(&refresh_path) {
                Ok(data) => apply_dashboard(&ui, data),
                Err(error) => {
                    ui.set_status_text(format!("Error al leer la base: {error}").into());
                }
            }
        }
    });

    let insumos_ui = ui.as_weak();
    let insumos_path = db_path.clone();
    let insumos_windows: Rc<RefCell<Vec<InsumosWindow>>> = Rc::new(RefCell::new(Vec::new()));
    let insumos_windows_open = insumos_windows.clone();
    ui.on_open_insumos(move || {
        if let Some(ui) = insumos_ui.upgrade() {
            // Keep at most one hidden instance so repeated openings cannot
            // retain an ever-growing list of UI trees.
            insumos_windows_open.borrow_mut().clear();
            if let Ok(window) = InsumosWindow::new() {
                if let Ok(catalogs) = load_catalogs(&insumos_path) {
                    window.set_colors(ModelRc::from(Rc::new(VecModel::from(
                        catalogs
                            .colors
                            .into_iter()
                            .map(Into::into)
                            .collect::<Vec<slint::SharedString>>(),
                    ))));
                    window.set_tipos(ModelRc::from(Rc::new(VecModel::from(
                        catalogs
                            .types
                            .into_iter()
                            .map(Into::into)
                            .collect::<Vec<slint::SharedString>>(),
                    ))));
                }
                apply_insumos(&window, &insumos_path, "");
                let close = window.as_weak();
                window.on_close_requested(move || {
                    if let Some(window) = close.upgrade() {
                        let _ = window.hide();
                    }
                });
                let back = window.as_weak();
                window.on_back_dashboard(move || {
                    if let Some(window) = back.upgrade() {
                        let _ = window.hide();
                    }
                });
                let refresh_window = window.as_weak();
                let refresh_path = insumos_path.clone();
                window.on_refresh(move |search| {
                    if let Some(window) = refresh_window.upgrade() {
                        apply_insumos(&window, &refresh_path, search.as_str());
                    }
                });
                let save_window = window.as_weak();
                let save_ui = ui.as_weak();
                let save_path = insumos_path.clone();
                window.on_save(
                    move |id,
                          codigo,
                          descripcion,
                          precio,
                          unidad,
                          formula,
                          color_index,
                          tipo_index| {
                        match save_insumo(
                            &save_path,
                            id.as_str(),
                            codigo.as_str(),
                            descripcion.as_str(),
                            precio.as_str(),
                            unidad.as_str(),
                            formula.as_str(),
                            color_index,
                            tipo_index,
                        ) {
                            Ok(()) => {
                                if let Some(window) = save_window.upgrade() {
                                    let search = window.get_search();
                                    apply_insumos(&window, &save_path, search.as_str());
                                }
                                if let Some(ui) = save_ui.upgrade() {
                                    ui.set_status_text("Insumo guardado correctamente".into());
                                }
                            }
                            Err(error) => {
                                if let Some(ui) = save_ui.upgrade() {
                                    ui.set_status_text(error.into());
                                }
                            }
                        }
                    },
                );
                let delete_window = window.as_weak();
                let delete_ui = ui.as_weak();
                let delete_path = insumos_path.clone();
                window.on_delete(move |id| {
                    if id.trim().is_empty() {
                        return;
                    }
                    match delete_insumo(&delete_path, id.as_str()) {
                        Ok(()) => {
                            if let Some(window) = delete_window.upgrade() {
                                let search = window.get_search();
                                apply_insumos(&window, &delete_path, search.as_str());
                            }
                        }
                        Err(error) => {
                            if let Some(ui) = delete_ui.upgrade() {
                                ui.set_status_text(error.into());
                            }
                        }
                    }
                });
                fit_window_to_screen(&window, screen_size);
                insumos_windows_open.borrow_mut().push(window);
            }
        }
    });

    let create_ui = ui.as_weak();
    let create_path = db_path.clone();
    ui.on_create_budget(move |client, place_index| {
        if let Some(ui) = create_ui.upgrade() {
            match create_budget(&create_path, client.as_str(), place_index) {
                Ok(number) => {
                    ui.set_status_text(
                        format!("Presupuesto #{number} creado correctamente").into(),
                    );
                    ui.set_new_budget_view(false);
                    if let Ok(data) = load_dashboard(&create_path) {
                        apply_dashboard(&ui, data);
                    }
                }
                Err(error) => ui.set_status_text(error.into()),
            }
        }
    });

    let new_budget_ui = ui.as_weak();
    let new_budget_windows: Rc<RefCell<Vec<NuevoPresupuestoWindow>>> =
        Rc::new(RefCell::new(Vec::new()));
    let new_budget_windows_open = new_budget_windows.clone();
    let new_budget_path = db_path.clone();
    ui.on_new_budget(move || {
        if let Some(ui) = new_budget_ui.upgrade() {
            ui.set_detail_view(false);
            ui.set_item_form_view(false);
            // Replace the hidden form on the next opening.
            new_budget_windows_open.borrow_mut().clear();
            if let Ok(window) = NuevoPresupuestoWindow::new() {
                if let Ok(catalogs) = load_catalogs(&new_budget_path) {
                    window.set_places(ModelRc::from(Rc::new(VecModel::from(
                        catalogs
                            .places
                            .into_iter()
                            .map(Into::into)
                            .collect::<Vec<slint::SharedString>>(),
                    ))));
                }
                window.set_client("".into());
                window.set_place_index(0);
                let close_window = window.as_weak();
                window.on_close_requested(move || {
                    if let Some(window) = close_window.upgrade() {
                        let _ = window.hide();
                    }
                });
                let save_window = window.as_weak();
                let save_ui = ui.as_weak();
                let save_path = new_budget_path.clone();
                window.on_save_requested(move |client, place_index| {
                    if client.trim().is_empty() {
                        if let Some(ui) = save_ui.upgrade() {
                            ui.set_status_text("Ingrese el nombre del cliente".into());
                        }
                        return;
                    }
                    match create_budget(&save_path, client.as_str(), place_index) {
                        Ok(number) => {
                            if let Some(ui) = save_ui.upgrade() {
                                ui.set_status_text(
                                    format!("Presupuesto #{number} creado correctamente").into(),
                                );
                                if let Ok(data) = load_dashboard(&save_path) {
                                    apply_dashboard(&ui, data);
                                }
                            }
                            if let Some(window) = save_window.upgrade() {
                                let _ = window.hide();
                            }
                        }
                        Err(error) => {
                            if let Some(ui) = save_ui.upgrade() {
                                ui.set_status_text(error.into());
                            }
                        }
                    }
                });
                fit_window_to_screen(&window, screen_size);
                new_budget_windows_open.borrow_mut().push(window);
            }
        }
    });

    let update_ui = ui.as_weak();
    let update_path = db_path.clone();
    ui.on_update_budget(move |number, client| {
        if let Some(ui) = update_ui.upgrade() {
            match update_budget(&update_path, number.as_str(), client.as_str()) {
                Ok(()) => {
                    ui.set_status_text("Presupuesto actualizado correctamente".into());
                    if let Ok(data) = load_dashboard(&update_path) {
                        apply_dashboard(&ui, data);
                    }
                }
                Err(error) => ui.set_status_text(error.into()),
            }
        }
    });

    let delete_ui = ui.as_weak();
    let delete_path = db_path.clone();
    ui.on_delete_budget(move |number| {
        if let Some(ui) = delete_ui.upgrade() {
            match delete_budget(&delete_path, number.as_str()) {
                Ok(()) => {
                    ui.set_status_text("Presupuesto eliminado correctamente".into());
                    ui.set_selected_number("".into());
                    ui.set_selected_client("Ningún presupuesto seleccionado".into());
                    ui.set_client_input("".into());
                    if let Ok(data) = load_dashboard(&delete_path) {
                        apply_dashboard(&ui, data);
                    }
                }
                Err(error) => ui.set_status_text(error.into()),
            }
        }
    });

    let select_ui = ui.as_weak();
    let select_path = db_path.clone();
    let detail_windows: Rc<RefCell<Vec<DetallePreview>>> = Rc::new(RefCell::new(Vec::new()));
    let detail_windows_open = detail_windows.clone();
    let item_windows: Rc<RefCell<Vec<NuevoItemWindow>>> = Rc::new(RefCell::new(Vec::new()));
    let item_windows_open = item_windows.clone();
    let item_insumo_windows: Rc<RefCell<Vec<ItemInsumosWindow>>> =
        Rc::new(RefCell::new(Vec::new()));
    let item_insumo_windows_open = item_insumo_windows.clone();
    let item_insumo_windows_for_app = item_insumo_windows.clone();
    let budget_insumo_windows: Rc<RefCell<Vec<BudgetInsumosWindow>>> =
        Rc::new(RefCell::new(Vec::new()));
    let budget_insumo_windows_for_app = budget_insumo_windows.clone();
    ui.on_select_budget(move |number, client| {
        if let Some(ui) = select_ui.upgrade() {
            ui.set_selected_number(number.clone());
            ui.set_client_input(client.clone());
            ui.set_selected_client(client.clone());
            ui.set_new_budget_view(false);
            ui.set_item_form_view(false);
            ui.set_detail_view(true);
            ui.set_item_id("".into());
            apply_items(&ui, &select_path, number.as_str());
            apply_summary(&ui, &select_path, number.as_str());
            // El detalle se muestra dentro de AppWindow. Se conserva el bloque
            // legacy sin ejecutarlo para no abrir una segunda ventana nativa.
            if false {
                if let Ok(detail) = DetallePreview::new() {
                    detail.set_budget_number(number.clone());
                    detail.set_client_name(client.clone());
                    apply_preview_items(&detail, &select_path, number.as_str());
                    let close_detail = detail.as_weak();
                    let close_ui = ui.as_weak();
                    detail.on_close_requested(move || {
                        if let Some(detail) = close_detail.upgrade() {
                            let _ = detail.hide();
                        }
                        if let Some(ui) = close_ui.upgrade() {
                            ui.set_detail_view(false);
                            ui.set_item_form_view(false);
                            ui.set_new_budget_view(false);
                        }
                    });
                    let new_detail = detail.as_weak();
                    let new_item_ui = ui.as_weak();
                    let new_item_path = select_path.clone();
                    let new_item_number = number.clone();
                    let new_item_client = client.clone();
                    let item_windows_for_detail = item_windows_open.clone();
                    detail.on_new_item_requested(move || {
                        item_windows_for_detail.borrow_mut().clear();
                        if let Ok(window) = NuevoItemWindow::new() {
                            if let Some(ui) = new_item_ui.upgrade() {
                                window.set_dark_mode(ui.get_dark_mode());
                            }
                            window.set_budget_number(new_item_number.clone());
                            window.set_client_name(new_item_client.clone());
                            if let Ok(catalogs) = load_catalogs(&new_item_path) {
                                window.set_types(ModelRc::from(Rc::new(VecModel::from(
                                    catalogs
                                        .types
                                        .into_iter()
                                        .map(Into::into)
                                        .collect::<Vec<slint::SharedString>>(),
                                ))));
                                window.set_colors(ModelRc::from(Rc::new(VecModel::from(
                                    catalogs
                                        .colors
                                        .into_iter()
                                        .map(Into::into)
                                        .collect::<Vec<slint::SharedString>>(),
                                ))));
                                window.set_coverings(ModelRc::from(Rc::new(VecModel::from(
                                    catalogs
                                        .coverings
                                        .into_iter()
                                        .map(Into::into)
                                        .collect::<Vec<slint::SharedString>>(),
                                ))));
                            }
                            let close_window = window.as_weak();
                            window.on_close_requested(move || {
                                if let Some(window) = close_window.upgrade() {
                                    let _ = window.hide();
                                }
                            });
                            let save_window = window.as_weak();
                            let save_ui = new_item_ui.clone();
                            let save_detail = new_detail.clone();
                            let save_path = new_item_path.clone();
                            let save_number = new_item_number.clone();
                            window.on_save_requested(
                                move |id,
                                      name,
                                      quantity,
                                      width,
                                      height,
                                      leaf_width,
                                      lama_height,
                                      waste,
                                      type_index,
                                      color_index,
                                      covering_index,
                                      mosquito| {
                                    match save_item(
                                        &save_path,
                                        save_number.as_str(),
                                        id.as_str(),
                                        name.as_str(),
                                        quantity.as_str(),
                                        width.as_str(),
                                        height.as_str(),
                                        leaf_width.as_str(),
                                        lama_height.as_str(),
                                        waste.as_str(),
                                        type_index,
                                        color_index,
                                        covering_index,
                                        mosquito,
                                    ) {
                                        Ok(()) => {
                                            if let Some(detail) = save_detail.upgrade() {
                                                apply_preview_items(
                                                    &detail,
                                                    &save_path,
                                                    save_number.as_str(),
                                                );
                                            }
                                            if let Some(ui) = save_ui.upgrade() {
                                                ui.set_status_text(
                                                    "Ítem guardado correctamente".into(),
                                                );
                                                apply_items(&ui, &save_path, save_number.as_str());
                                                apply_summary(
                                                    &ui,
                                                    &save_path,
                                                    save_number.as_str(),
                                                );
                                                if let Ok(data) = load_dashboard(&save_path) {
                                                    apply_dashboard(&ui, data);
                                                }
                                            }
                                            if let Some(window) = save_window.upgrade() {
                                                let _ = window.hide();
                                            }
                                        }
                                        Err(error) => {
                                            if let Some(ui) = save_ui.upgrade() {
                                                ui.set_status_text(error.into());
                                            }
                                        }
                                    }
                                },
                            );
                            fit_window_to_screen(&window, screen_size);
                            item_windows_for_detail.borrow_mut().push(window);
                        }
                    });
                    let edit_ui = ui.as_weak();
                    let edit_path = select_path.clone();
                    let edit_detail = detail.as_weak();
                    let edit_number = number.clone();
                    let edit_client = client.clone();
                    let edit_windows = item_windows_open.clone();
                    detail.on_edit_item(move |item_id| {
                        if let Ok(item) = load_item(&edit_path, item_id.as_str()) {
                            edit_windows.borrow_mut().clear();
                            if let Ok(window) = NuevoItemWindow::new() {
                                window.set_dark_mode(
                                    edit_ui
                                        .upgrade()
                                        .map(|ui| ui.get_dark_mode())
                                        .unwrap_or(false),
                                );
                                window.set_budget_number(edit_number.clone());
                                window.set_client_name(edit_client.clone());
                                window.set_item_id(item.id.clone().into());
                                window.set_item_name(item.name.into());
                                window.set_quantity(item.quantity.into());
                                window.set_width_value(item.width.into());
                                window.set_height_value(item.height.into());
                                window.set_leaf_width(item.leaf_width.into());
                                window.set_lama_height(item.lama_height.into());
                                window.set_waste(item.waste.into());
                                window.set_type_index(item.type_index);
                                window.set_color_index(item.color_index);
                                window.set_covering_index(item.covering_index);
                                window.set_mosquito(item.mosquito);
                                if let Ok(catalogs) = load_catalogs(&edit_path) {
                                    window.set_types(ModelRc::from(Rc::new(VecModel::from(
                                        catalogs
                                            .types
                                            .into_iter()
                                            .map(Into::into)
                                            .collect::<Vec<slint::SharedString>>(),
                                    ))));
                                    window.set_colors(ModelRc::from(Rc::new(VecModel::from(
                                        catalogs
                                            .colors
                                            .into_iter()
                                            .map(Into::into)
                                            .collect::<Vec<slint::SharedString>>(),
                                    ))));
                                    window.set_coverings(ModelRc::from(Rc::new(VecModel::from(
                                        catalogs
                                            .coverings
                                            .into_iter()
                                            .map(Into::into)
                                            .collect::<Vec<slint::SharedString>>(),
                                    ))));
                                }
                                let close_window = window.as_weak();
                                window.on_close_requested(move || {
                                    if let Some(window) = close_window.upgrade() {
                                        let _ = window.hide();
                                    }
                                });
                                let save_window = window.as_weak();
                                let save_ui = edit_ui.clone();
                                let save_detail = edit_detail.clone();
                                let save_path = edit_path.clone();
                                let save_number = edit_number.clone();
                                window.on_save_requested(
                                    move |id,
                                          name,
                                          quantity,
                                          width,
                                          height,
                                          leaf_width,
                                          lama_height,
                                          waste,
                                          type_index,
                                          color_index,
                                          covering_index,
                                          mosquito| {
                                        match save_item(
                                            &save_path,
                                            save_number.as_str(),
                                            id.as_str(),
                                            name.as_str(),
                                            quantity.as_str(),
                                            width.as_str(),
                                            height.as_str(),
                                            leaf_width.as_str(),
                                            lama_height.as_str(),
                                            waste.as_str(),
                                            type_index,
                                            color_index,
                                            covering_index,
                                            mosquito,
                                        ) {
                                            Ok(()) => {
                                                if let Some(detail) = save_detail.upgrade() {
                                                    apply_preview_items(
                                                        &detail,
                                                        &save_path,
                                                        save_number.as_str(),
                                                    );
                                                }
                                                if let Some(ui) = save_ui.upgrade() {
                                                    ui.set_status_text(
                                                        "Ítem actualizado correctamente".into(),
                                                    );
                                                    apply_items(
                                                        &ui,
                                                        &save_path,
                                                        save_number.as_str(),
                                                    );
                                                    apply_summary(
                                                        &ui,
                                                        &save_path,
                                                        save_number.as_str(),
                                                    );
                                                    if let Ok(data) = load_dashboard(&save_path) {
                                                        apply_dashboard(&ui, data);
                                                    }
                                                }
                                                if let Some(window) = save_window.upgrade() {
                                                    let _ = window.hide();
                                                }
                                            }
                                            Err(error) => {
                                                if let Some(ui) = save_ui.upgrade() {
                                                    ui.set_status_text(error.into());
                                                }
                                            }
                                        }
                                    },
                                );
                                fit_window_to_screen(&window, screen_size);
                                edit_windows.borrow_mut().push(window);
                            }
                        }
                    });
                    let item_insumo_path = select_path.clone();
                    let item_insumo_windows_for_detail = item_insumo_windows_open.clone();
                    let info_ui = ui.as_weak();
                    detail.on_select_item(move |item_id| {
                        item_insumo_windows_for_detail.borrow_mut().clear();
                        if let Ok(window) = ItemInsumosWindow::new() {
                            window.set_item_id(item_id.clone());
                            apply_item_insumos(&window, &item_insumo_path, item_id.as_str());
                            let close = window.as_weak();
                            window.on_close_requested(move || {
                                if let Some(window) = close.upgrade() {
                                    let _ = window.hide();
                                }
                            });
                            fit_window_to_screen(&window, screen_size);
                            item_insumo_windows_for_detail.borrow_mut().push(window);
                        }
                        if let Some(ui) = info_ui.upgrade() {
                            ui.set_status_text(format!("Insumos del ítem #{item_id}").into());
                        }
                    });
                    let delete_path = select_path.clone();
                    let delete_budget = number.clone();
                    let delete_detail = detail.as_weak();
                    let delete_ui = ui.as_weak();
                    detail.on_delete_item(move |item_id| {
                        match delete_item(&delete_path, item_id.as_str()) {
                            Ok(()) => {
                                if let Some(detail) = delete_detail.upgrade() {
                                    apply_preview_items(
                                        &detail,
                                        &delete_path,
                                        delete_budget.as_str(),
                                    );
                                }
                                if let Some(ui) = delete_ui.upgrade() {
                                    apply_items(&ui, &delete_path, delete_budget.as_str());
                                    apply_summary(&ui, &delete_path, delete_budget.as_str());
                                    if let Ok(data) = load_dashboard(&delete_path) {
                                        apply_dashboard(&ui, data);
                                    }
                                    ui.set_status_text(
                                        "Ãtem eliminado y total actualizado".into(),
                                    );
                                }
                            }
                            Err(error) => {
                                if let Some(ui) = delete_ui.upgrade() {
                                    ui.set_status_text(error.into());
                                }
                            }
                        }
                    });
                    fit_window_to_screen(&detail, screen_size);
                    detail_windows_open.borrow_mut().push(detail);
                }
            }
            apply_items(&ui, &select_path, number.as_str());
            apply_summary(&ui, &select_path, number.as_str());
        }
    });

    let item_select_ui = ui.as_weak();
    let item_path = db_path.clone();
    ui.on_select_item(move |item_id| {
        if let Some(ui) = item_select_ui.upgrade() {
            if let Ok(item) = load_item(&item_path, item_id.as_str()) {
                ui.set_item_id(item.id.into());
                ui.set_item_name(item.name.into());
                ui.set_item_quantity(item.quantity.into());
                ui.set_item_width(item.width.into());
                ui.set_item_height(item.height.into());
                ui.set_item_leaf_width(item.leaf_width.into());
                ui.set_item_lama_height(item.lama_height.into());
                ui.set_item_waste(item.waste.into());
                ui.set_item_type_index(item.type_index);
                ui.set_item_color_index(item.color_index);
                ui.set_item_covering_index(item.covering_index);
                ui.set_item_mosquito(item.mosquito);
            }
        }
    });

    let app_item_insumo_path = db_path.clone();
    ui.on_show_item_insumos(move |item_id| {
        item_insumo_windows_for_app.borrow_mut().clear();
        if let Ok(window) = ItemInsumosWindow::new() {
            window.set_item_id(item_id.clone());
            apply_item_insumos(&window, &app_item_insumo_path, item_id.as_str());
            let close = window.as_weak();
            window.on_close_requested(move || {
                if let Some(window) = close.upgrade() {
                    let _ = window.hide();
                }
            });
            fit_window_to_screen(&window, screen_size);
            item_insumo_windows_for_app.borrow_mut().push(window);
        }
    });

    let budget_insumo_path = db_path.clone();
    let budget_insumo_ui = ui.as_weak();
    ui.on_open_budget_insumos(move |budget_number| {
        budget_insumo_windows_for_app.borrow_mut().clear();
        if let Ok(window) = BudgetInsumosWindow::new() {
            window.set_budget_number(budget_number.clone());
            if let Err(error) =
                recalculate_budget_insumos(&budget_insumo_path, budget_number.as_str())
            {
                if let Some(ui) = budget_insumo_ui.upgrade() {
                    ui.set_status_text(
                        format!("No se pudieron recalcular los insumos: {error}").into(),
                    );
                }
            }
            apply_budget_insumos(&window, &budget_insumo_path, budget_number.as_str());
            let close = window.as_weak();
            window.on_close_requested(move || {
                if let Some(window) = close.upgrade() {
                    let _ = window.hide();
                }
            });
            fit_window_to_screen(&window, screen_size);
            budget_insumo_windows_for_app.borrow_mut().push(window);
        }
    });

    let back_ui = ui.as_weak();
    ui.on_back_dashboard(move || {
        if let Some(ui) = back_ui.upgrade() {
            ui.set_detail_view(false);
            ui.set_item_form_view(false);
            ui.set_new_budget_view(false);
        }
    });

    let item_save_ui = ui.as_weak();
    let item_save_path = db_path.clone();
    ui.on_save_item(
        move |item_id,
              name,
              quantity,
              width,
              height,
              leaf_width,
              lama_height,
              waste,
              type_index,
              color_index,
              covering_index,
              mosquito| {
            if let Some(ui) = item_save_ui.upgrade() {
                let budget = ui.get_selected_number();
                match save_item(
                    &item_save_path,
                    budget.as_str(),
                    item_id.as_str(),
                    name.as_str(),
                    quantity.as_str(),
                    width.as_str(),
                    height.as_str(),
                    leaf_width.as_str(),
                    lama_height.as_str(),
                    waste.as_str(),
                    type_index,
                    color_index,
                    covering_index,
                    mosquito,
                ) {
                    Ok(()) => {
                        ui.set_status_text("Ítem guardado correctamente".into());
                        ui.set_item_id("".into());
                        ui.set_item_form_view(false);
                        apply_items(&ui, &item_save_path, budget.as_str());
                        apply_summary(&ui, &item_save_path, budget.as_str());
                        if let Ok(data) = load_dashboard(&item_save_path) {
                            apply_dashboard(&ui, data);
                        }
                    }
                    Err(error) => ui.set_status_text(error.into()),
                }
            }
        },
    );

    let new_item_ui = ui.as_weak();
    ui.on_new_item(move || {
        if let Some(ui) = new_item_ui.upgrade() {
            ui.set_item_form_view(true);
            ui.set_item_id("".into());
            ui.set_item_name("".into());
            ui.set_item_quantity("1".into());
            ui.set_item_width("0".into());
            ui.set_item_height("0".into());
            ui.set_item_waste("0".into());
            ui.set_item_mosquito(false);
        }
    });

    let back_detail_ui = ui.as_weak();
    ui.on_back_detail(move || {
        if let Some(ui) = back_detail_ui.upgrade() {
            ui.set_item_form_view(false);
        }
    });

    let item_delete_ui = ui.as_weak();
    let item_delete_path = db_path.clone();
    ui.on_delete_item(move |item_id| {
        if let Some(ui) = item_delete_ui.upgrade() {
            let budget = ui.get_selected_number();
            match delete_item(&item_delete_path, item_id.as_str()) {
                Ok(()) => {
                    ui.set_status_text("Ítem eliminado correctamente".into());
                    ui.set_item_id("".into());
                    apply_items(&ui, &item_delete_path, budget.as_str());
                    apply_summary(&ui, &item_delete_path, budget.as_str());
                    if let Ok(data) = load_dashboard(&item_delete_path) {
                        apply_dashboard(&ui, data);
                    }
                }
                Err(error) => ui.set_status_text(error.into()),
            }
        }
    });

    if let Ok(catalogs) = load_catalogs(&db_path) {
        ui.set_types(ModelRc::from(Rc::new(VecModel::from(
            catalogs
                .types
                .into_iter()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        ))));
        ui.set_colors(ModelRc::from(Rc::new(VecModel::from(
            catalogs
                .colors
                .into_iter()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        ))));
        ui.set_coverings(ModelRc::from(Rc::new(VecModel::from(
            catalogs
                .coverings
                .into_iter()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        ))));
        ui.set_places(ModelRc::from(Rc::new(VecModel::from(
            catalogs
                .places
                .into_iter()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        ))));
    }

    let theme_ui = ui.as_weak();
    ui.on_toggle_theme(move || {
        if let Some(ui) = theme_ui.upgrade() {
            let current = ui.get_dark_mode();
            ui.set_dark_mode(!current);
        }
    });

    match load_dashboard(&db_path) {
        Ok(data) => apply_dashboard(&ui, data),
        Err(error) => ui.set_status_text(format!("Error al leer la base: {error}").into()),
    }

    ui.run()?;
    Ok(())
}
