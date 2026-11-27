// RENIU Solar Platform — Documents crate
// Generación de propuestas comerciales, informes técnicos de 21 secciones, presupuestos y PDF

use printpdf::{BuiltinFont, Mm, PdfDocument};
use reniu_core::{ReniuError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::io::BufWriter;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    CommercialProposal,
    TechnicalReport,
    Budget,
    FullReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportEquipmentRow {
    pub code: String,
    pub category: String,
    pub brand: String,
    pub model: String,
    pub unit: String,
    pub quantity: Decimal,
    pub unit_price_usd: Decimal,
    pub subtotal_usd: Decimal,
    pub justification: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullReportData {
    pub quotation_id: Uuid,
    pub quote_number: String,
    pub version: i32,
    pub date_str: String,
    pub client_name: String,
    pub project_name: String,
    pub location: String,
    pub system_type: String,
    pub installed_power_kwp: f64,
    pub annual_production_kwh: f64,
    pub hsp_design: f64,
    pub performance_ratio: f64,
    pub consumption_summary: String,
    pub site_conditions_summary: String,
    pub technology_justification: String,
    pub calculation_memory: String,
    pub storage_summary: Option<String>,
    pub electrical_design_summary: String,
    pub labor_justification: String,
    pub financial_summary: String,
    pub scope_of_work: String,
    pub exclusions: String,
    pub warranties: String,
    pub technical_conclusion: String,
    pub commercial_terms: String,
    pub equipment_rows: Vec<ReportEquipmentRow>,
    pub subtotal_usd: Decimal,
    pub discount_total_usd: Decimal,
    pub total_usd: Decimal,
}

/// Generar PDF con printpdf (puro Rust, multi-página, identidad RENIU, sin exponer costos internos)
pub fn generate_pdf_bytes(kind: &DocumentKind, data: &FullReportData) -> Result<Vec<u8>> {
    let title = match kind {
        DocumentKind::CommercialProposal => format!("Propuesta Comercial - {}", data.quote_number),
        DocumentKind::TechnicalReport => format!("Informe Técnico - {}", data.quote_number),
        DocumentKind::Budget => format!("Presupuesto Detallado - {}", data.quote_number),
        DocumentKind::FullReport => format!("Informe Integral Solar - {}", data.quote_number),
    };

    let (doc, page1, layer1) = PdfDocument::new(&title, Mm(210.0), Mm(297.0), "Portada");
    let font_regular = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| ReniuError::Internal(anyhow::anyhow!("PDF font error: {e}")))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| ReniuError::Internal(anyhow::anyhow!("PDF font error: {e}")))?;

    // Página 1: Portada institucional RENIU
    {
        let layer = doc.get_page(page1).get_layer(layer1);
        layer.use_text("RENIU — ENERGÍA SOLAR FOTOVOLTAICA", 18.0, Mm(20.0), Mm(260.0), &font_bold);
        layer.use_text(&title, 14.0, Mm(20.0), Mm(240.0), &font_bold);
        layer.use_text(format!("Cliente: {}", data.client_name), 11.0, Mm(20.0), Mm(215.0), &font_regular);
        layer.use_text(format!("Proyecto: {}", data.project_name), 11.0, Mm(20.0), Mm(207.0), &font_regular);
        layer.use_text(format!("Ubicación: {}", data.location), 11.0, Mm(20.0), Mm(199.0), &font_regular);
        layer.use_text(format!("Tecnología: {}", data.system_type), 11.0, Mm(20.0), Mm(191.0), &font_regular);
        layer.use_text(format!("Cotización N°: {} (v{})", data.quote_number, data.version), 11.0, Mm(20.0), Mm(183.0), &font_regular);
        layer.use_text(format!("Fecha: {}", data.date_str), 11.0, Mm(20.0), Mm(175.0), &font_regular);

        layer.use_text("RESUMEN EJECUTIVO", 12.0, Mm(20.0), Mm(150.0), &font_bold);
        layer.use_text(
            format!("Potencia instalada: {:.2} kWp | Producción anual estimada: {:.0} kWh/año", data.installed_power_kwp, data.annual_production_kwh),
            10.0,
            Mm(20.0),
            Mm(141.0),
            &font_regular,
        );
        layer.use_text(
            format!("Inversión total: ${} USD", data.total_usd),
            11.0,
            Mm(20.0),
            Mm(133.0),
            &font_bold,
        );
        layer.use_text("Calle Monseñor Salvatierra 135 | +591 76382164 | https://www.reniusrl.com", 8.5, Mm(20.0), Mm(15.0), &font_regular);
    }

    // Página 2: Presupuesto detallado (nunca muestra costos de adquisición ni márgenes)
    let (page2, layer2) = doc.add_page(Mm(210.0), Mm(297.0), "Presupuesto");
    {
        let layer = doc.get_page(page2).get_layer(layer2);
        layer.use_text("PRESUPUESTO DETALLADO (USD)", 14.0, Mm(20.0), Mm(270.0), &font_bold);
        let mut y = 255.0_f32;
        layer.use_text("Código | Descripción | Cant. | P.Unit (USD) | Subtotal (USD)", 9.0, Mm(20.0), Mm(y), &font_bold);
        y -= 7.0;

        for row in &data.equipment_rows {
            if y < 30.0 {
                break;
            }
            let line = format!(
                "{} | {} {} | {} {} | ${} | ${}",
                row.code, row.brand, row.model, row.quantity, row.unit, row.unit_price_usd, row.subtotal_usd
            );
            layer.use_text(line, 8.5, Mm(20.0), Mm(y), &font_regular);
            y -= 6.0;
        }

        y -= 6.0;
        layer.use_text(format!("Subtotal: ${} USD", data.subtotal_usd), 10.0, Mm(20.0), Mm(y), &font_regular);
        y -= 6.0;
        layer.use_text(format!("Descuentos: -${} USD", data.discount_total_usd), 10.0, Mm(20.0), Mm(y), &font_regular);
        y -= 7.0;
        layer.use_text(format!("TOTAL FINAL: ${} USD", data.total_usd), 12.0, Mm(20.0), Mm(y), &font_bold);
    }

    // Página 3: Memoria técnica, garantías y condiciones comerciales
    if !matches!(kind, DocumentKind::Budget) {
        let (page3, layer3) = doc.add_page(Mm(210.0), Mm(297.0), "Ingeniería y Condiciones");
        let layer = doc.get_page(page3).get_layer(layer3);
        layer.use_text("MEMORIA DE CÁLCULO Y CONDICIONES", 14.0, Mm(20.0), Mm(270.0), &font_bold);
        layer.use_text(format!("HSP diseño: {:.2} kWh/m²/día | PR: {:.2}", data.hsp_design, data.performance_ratio), 10.0, Mm(20.0), Mm(255.0), &font_regular);
        layer.use_text(format!("Justificación tecnológica: {}", truncate(&data.technology_justification, 95)), 9.5, Mm(20.0), Mm(242.0), &font_regular);
        layer.use_text(format!("Diseño eléctrico: {}", truncate(&data.electrical_design_summary, 95)), 9.5, Mm(20.0), Mm(232.0), &font_regular);
        layer.use_text(format!("Mano de obra: {}", truncate(&data.labor_justification, 95)), 9.5, Mm(20.0), Mm(222.0), &font_regular);
        layer.use_text(format!("Análisis financiero: {}", truncate(&data.financial_summary, 95)), 9.5, Mm(20.0), Mm(212.0), &font_regular);
        layer.use_text(format!("Alcance: {}", truncate(&data.scope_of_work, 95)), 9.5, Mm(20.0), Mm(198.0), &font_regular);
        layer.use_text(format!("Exclusiones: {}", truncate(&data.exclusions, 95)), 9.5, Mm(20.0), Mm(188.0), &font_regular);
        layer.use_text(format!("Garantías: {}", truncate(&data.warranties, 95)), 9.5, Mm(20.0), Mm(178.0), &font_regular);
        layer.use_text(format!("Condiciones comerciales: {}", truncate(&data.commercial_terms, 95)), 9.5, Mm(20.0), Mm(168.0), &font_regular);
    }

    let mut out = Vec::new();
    {
        let mut writer = BufWriter::new(&mut out);
        doc.save(&mut writer)
            .map_err(|e| ReniuError::Internal(anyhow::anyhow!("Error guardando PDF: {e}")))?;
    }
    Ok(out)
}

/// Generar HTML completo de las 21 secciones para vista previa o renderizado Chromium
pub fn render_full_report_html(data: &FullReportData) -> String {
    let mut rows_html = String::new();
    for r in &data.equipment_rows {
        rows_html.push_str(&format!(
            "<tr><td>{}</td><td>{} - {} {}</td><td>{}</td><td>{}</td><td>${}</td><td>${}</td></tr>",
            r.code, r.category, r.brand, r.model, r.unit, r.quantity, r.unit_price_usd, r.subtotal_usd
        ));
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8"/>
<title>{quote} - RENIU</title>
<style>
  body {{ font-family: Arial, sans-serif; color: #17324D; margin: 32px; }}
  h1, h2 {{ color: #0B3C73; border-bottom: 2px solid #20A564; padding-bottom: 4px; }}
  table {{ width: 100%; border-collapse: collapse; margin: 16px 0; }}
  th {{ background: #0B3C73; color: #FFFFFF; padding: 8px; text-align: left; }}
  td {{ border: 1px solid #E8EEF4; padding: 8px; }}
  .badge {{ background: #20A564; color: white; padding: 4px 10px; border-radius: 4px; }}
</style>
</head>
<body>
  <section>
    <h1>1. Portada — RENIU</h1>
    <p><span class="badge">{quote} v{ver}</span> | Fecha: {date}</p>
    <p><strong>Cliente:</strong> {client} | <strong>Proyecto:</strong> {project} | <strong>Ubicación:</strong> {loc}</p>
    <p><strong>Sistema:</strong> {sys}</p>
  </section>
  <section><h2>2. Presentación Institucional</h2><p>RENIU — Ingeniería y soluciones solares fotovoltaicas en Bolivia.</p></section>
  <section><h2>3. Resumen Ejecutivo</h2><p>Potencia instalada: {kwp:.2} kWp | Producción anual: {prod:.0} kWh | Total: ${total} USD</p></section>
  <section><h2>4. Análisis de Consumo</h2><p>{consumption}</p></section>
  <section><h2>5. Condiciones del Sitio</h2><p>{site}</p></section>
  <section><h2>6. Radiación Solar</h2><p>HSP de diseño: {hsp:.2} kWh/m²/día | PR: {pr:.2}</p></section>
  <section><h2>7. Justificación Tecnológica</h2><p>{tech_just}</p></section>
  <section><h2>8. Memoria de Cálculo</h2><p>{calc_mem}</p></section>
  <section><h2>9. Almacenamiento Energético</h2><p>{storage}</p></section>
  <section><h2>10. Selección de Equipos y 12. Presupuesto</h2>
    <table><thead><tr><th>Código</th><th>Descripción</th><th>Unidad</th><th>Cantidad</th><th>P. Unit</th><th>Total</th></tr></thead>
    <tbody>{rows_html}</tbody></table>
    <p><strong>Subtotal:</strong> ${sub} USD | <strong>Descuento:</strong> -${disc} USD | <strong>Total:</strong> ${total} USD</p>
  </section>
  <section><h2>11. Diseño Eléctrico</h2><p>{elec}</p></section>
  <section><h2>13. Justificación de Mano de Obra</h2><p>{labor}</p></section>
  <section><h2>14. Producción Energética</h2><p>{prod:.0} kWh/año estimados.</p></section>
  <section><h2>15. Análisis Financiero</h2><p>{fin}</p></section>
  <section><h2>16. Alcance del Proyecto</h2><p>{scope}</p></section>
  <section><h2>17. Exclusiones</h2><p>{excl}</p></section>
  <section><h2>18. Garantías y Mantenimiento</h2><p>{war}</p></section>
  <section><h2>19. Conclusión Técnica</h2><p>{conc}</p></section>
  <section><h2>20. Condiciones Comerciales</h2><p>{terms}</p></section>
  <section><h2>21. Anexos</h2><p>Fichas técnicas y registros fotográficos adjuntos.</p></section>
</body>
</html>"#,
        quote = data.quote_number,
        ver = data.version,
        date = data.date_str,
        client = data.client_name,
        project = data.project_name,
        loc = data.location,
        sys = data.system_type,
        kwp = data.installed_power_kwp,
        prod = data.annual_production_kwh,
        total = data.total_usd,
        consumption = data.consumption_summary,
        site = data.site_conditions_summary,
        hsp = data.hsp_design,
        pr = data.performance_ratio,
        tech_just = data.technology_justification,
        calc_mem = data.calculation_memory,
        storage = data.storage_summary.as_deref().unwrap_or("No aplica para sistema On-Grid."),
        rows_html = rows_html,
        sub = data.subtotal_usd,
        disc = data.discount_total_usd,
        elec = data.electrical_design_summary,
        labor = data.labor_justification,
        fin = data.financial_summary,
        scope = data.scope_of_work,
        excl = data.exclusions,
        war = data.warranties,
        conc = data.technical_conclusion,
        terms = data.commercial_terms,
    )
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max).collect();
        out.push_str("...");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_pdf_header() {
        let data = FullReportData {
            quotation_id: Uuid::new_v4(),
            quote_number: "RENIU-TEST-V1".into(),
            version: 1,
            date_str: "2026-11-26".into(),
            client_name: "Cliente Prueba".into(),
            project_name: "Sistema Residencial".into(),
            location: "Santa Cruz, Bolivia".into(),
            system_type: "On-Grid".into(),
            installed_power_kwp: 5.5,
            annual_production_kwh: 8250.0,
            hsp_design: 5.2,
            performance_ratio: 0.80,
            consumption_summary: "650 kWh/mes".into(),
            site_conditions_summary: "Techo calamina 15° Norte".into(),
            technology_justification: "Red estable, objetivo reducir factura".into(),
            calculation_memory: "FV = E / (HSP * PR)".into(),
            storage_summary: None,
            electrical_design_summary: "1 string x 10 paneles".into(),
            labor_justification: "40 m2 calamina".into(),
            financial_summary: "Retorno estimado 4.5 años".into(),
            scope_of_work: "Suministro e instalación".into(),
            exclusions: "Obra civil mayor".into(),
            warranties: "Según fabricante".into(),
            technical_conclusion: "Sistema viable".into(),
            commercial_terms: "Validez 15 días".into(),
            equipment_rows: vec![ReportEquipmentRow {
                code: "PAN-550".into(),
                category: "Paneles".into(),
                brand: "Marca".into(),
                model: "550W".into(),
                unit: "ud".into(),
                quantity: Decimal::new(10, 0),
                unit_price_usd: Decimal::new(150, 0),
                subtotal_usd: Decimal::new(1500, 0),
                justification: "Alta eficiencia".into(),
            }],
            subtotal_usd: Decimal::new(1500, 0),
            discount_total_usd: Decimal::ZERO,
            total_usd: Decimal::new(1500, 0),
        };
        let bytes = generate_pdf_bytes(&DocumentKind::FullReport, &data).unwrap();
        assert!(bytes.starts_with(b"%PDF-"));
    }
}
