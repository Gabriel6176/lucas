fn main() {
    slint_build::compile("ui/detalle_preview.slint")
        .expect("No se pudo compilar el preview de detalle");
    slint_build::compile("ui/nuevo_presupuesto.slint")
        .expect("No se pudo compilar nuevo presupuesto");
    slint_build::compile("ui/nuevo_item.slint").expect("No se pudo compilar nuevo item");
    slint_build::compile("ui/insumos.slint").expect("No se pudo compilar la ventana de insumos");
    slint_build::compile("ui/item_insumos.slint")
        .expect("No se pudo compilar la ventana de detalle de insumos");
    slint_build::compile("ui/budget_insumos.slint")
        .expect("No se pudo compilar el detalle de insumos del presupuesto");
    slint_build::compile("ui/app.slint").expect("No se pudo compilar la interfaz Slint");
}
