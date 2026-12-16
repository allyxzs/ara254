//! Gráfico SVG determinístico do ARA 254: meta × arrecadado × gasto.

use crate::nucleo::{demo_relatorio, formatar_reais, Relatorio};

pub fn grafico_svg() -> String {
    grafico_de(&demo_relatorio())
}

pub fn grafico_de(rel: &Relatorio) -> String {
    let barras = [
        ("Meta", rel.meta_centavos, "#3f6212"),
        ("Arrecadado", rel.arrecadado_centavos, "#a3e635"),
        ("Gasto", rel.gasto_centavos, "#65a30d"),
        ("Saldo", rel.saldo_centavos.max(0), "#d9f99d"),
    ];
    let maximo = barras.iter().map(|b| b.1).max().unwrap_or(1).max(1);
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"330\" viewBox=\"0 0 760 330\" role=\"img\">\n");
    svg.push_str("<rect width=\"760\" height=\"330\" rx=\"18\" fill=\"#050807\"/>\n");
    svg.push_str("<text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#ecfccb\">ARA 254 · prestação de contas</text>\n");
    svg.push_str(&format!(
        "<text x=\"36\" y=\"76\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#a3b18a\">{} · {:.1}% da meta · falta {}</text>\n",
        rel.titulo,
        rel.percentual_meta,
        formatar_reais(rel.falta_centavos)
    ));
    for (i, (rotulo, valor, cor)) in barras.iter().enumerate() {
        let y = 104 + i * 54;
        let largura = 470.0 * *valor as f64 / maximo as f64;
        svg.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#d9f99d\">{rotulo}</text>\n",
            y + 16
        ));
        svg.push_str(&format!(
            "<rect x=\"150\" y=\"{y}\" width=\"470\" height=\"18\" rx=\"9\" fill=\"#14240f\"/>\n"
        ));
        svg.push_str(&format!(
            "<rect x=\"150\" y=\"{y}\" width=\"{largura:.1}\" height=\"18\" rx=\"9\" fill=\"{cor}\"/>\n"
        ));
        svg.push_str(&format!(
            "<text x=\"632\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"bold\" fill=\"#ecfccb\">{}</text>\n",
            y + 15,
            formatar_reais(*valor)
        ));
    }
    svg.push_str("</svg>\n");
    svg
}
