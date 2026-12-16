//! Núcleo do ARA 254 — Vaquinhas Transparentes.
//!
//! Entrada JSONL: uma linha `meta`, linhas `contribuicao` e `despesa`.
//! Saída: meta, arrecadado, gasto, saldo, cotas por pessoa, extrato com
//! saldo corrido e alertas (duplicidade, despesa sem comprovante).
//! Ressalva: isto NÃO processa dinheiro — só organiza e presta contas.

use crate::json::{self, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 2540;
pub const DATA_REFERENCIA: &str = "2026-12-16";

#[derive(Debug, Clone, PartialEq)]
pub struct Lancamento {
    pub tipo: String,
    pub nome: String,
    pub descricao: String,
    pub valor_centavos: i64,
    pub quando: String,
    pub comprovante: bool,
    pub saldo_apos_centavos: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cota {
    pub nome: String,
    pub contribuido_centavos: i64,
    pub falta_centavos: i64,
    pub quitada: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relatorio {
    pub titulo: String,
    pub meta_centavos: i64,
    pub participantes: i64,
    pub prazo: String,
    pub arrecadado_centavos: i64,
    pub gasto_centavos: i64,
    pub saldo_centavos: i64,
    pub falta_centavos: i64,
    pub percentual_meta: f64,
    pub cota_sugerida_centavos: i64,
    pub contribuintes: usize,
    pub cotas: Vec<Cota>,
    pub extrato: Vec<Lancamento>,
    pub alertas: Vec<String>,
}

pub fn mascarar(texto: &str) -> String {
    // Mascara "token=...", "senha: ..." e sequências longas tipo chave.
    let mut saida = String::new();
    for palavra in texto.split_whitespace() {
        let minuscula = palavra.to_lowercase();
        let segredo = ["token", "senha", "secret", "chave", "api_key", "api-key"]
            .iter()
            .any(|k| minuscula.starts_with(k) && (palavra.contains('=') || palavra.contains(':')));
        if segredo {
            let corte = palavra.find(['=', ':']).unwrap_or(0);
            saida.push_str(&palavra[..=corte]);
            saida.push_str("••••");
        } else if palavra.len() >= 24
            && palavra.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            saida.push_str("••••");
        } else if palavra.contains('@') && palavra.contains('.') {
            let (antes, depois) = palavra.split_once('@').unwrap_or((palavra, ""));
            let inicial: String = antes.chars().take(1).collect();
            saida.push_str(&format!("{inicial}•••@{depois}"));
        } else {
            saida.push_str(palavra);
        }
        saida.push(' ');
    }
    saida.trim_end().to_string()
}

pub fn formatar_reais(centavos: i64) -> String {
    let sinal = if centavos < 0 { "-" } else { "" };
    let absoluto = centavos.abs();
    let reais = absoluto / 100;
    let cent = absoluto % 100;
    let mut digitos = reais.to_string();
    let mut agrupado = String::new();
    while digitos.len() > 3 {
        let corte = digitos.len() - 3;
        agrupado = format!(".{}{}", &digitos[corte..], agrupado);
        digitos.truncate(corte);
    }
    format!("{sinal}R$ {digitos}{agrupado},{cent:02}")
}

fn texto_de(mapa: &BTreeMap<String, Valor>, chave: &str) -> Option<String> {
    match mapa.get(chave) {
        Some(Valor::Texto(s)) => Some(s.clone()),
        _ => None,
    }
}

fn numero_de(mapa: &BTreeMap<String, Valor>, chave: &str) -> Option<i64> {
    match mapa.get(chave) {
        Some(Valor::Numero(n)) => Some(*n as i64),
        _ => None,
    }
}

pub fn relatorio(entrada: &str) -> Result<Relatorio, String> {
    let mut titulo = String::from("Vaquinha sem título");
    let mut meta: Option<i64> = None;
    let mut participantes: i64 = 0;
    let mut prazo = String::new();
    let mut lancamentos: Vec<Lancamento> = Vec::new();

    for (indice, linha) in entrada.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let mapa = json::parse_objeto(linha)
            .map_err(|e| format!("linha {}: {e}", indice + 1))?;
        let tipo = texto_de(&mapa, "tipo")
            .ok_or_else(|| format!("linha {}: falta 'tipo'", indice + 1))?;
        match tipo.as_str() {
            "meta" => {
                titulo = mascarar(&texto_de(&mapa, "titulo").unwrap_or(titulo));
                meta = Some(numero_de(&mapa, "meta_centavos")
                    .filter(|v| *v > 0)
                    .ok_or_else(|| format!("linha {}: meta_centavos deve ser > 0", indice + 1))?);
                participantes = numero_de(&mapa, "participantes").unwrap_or(0);
                prazo = texto_de(&mapa, "prazo").unwrap_or_default();
            }
            "contribuicao" | "despesa" => {
                let valor = numero_de(&mapa, "valor_centavos")
                    .filter(|v| *v > 0)
                    .ok_or_else(|| {
                        format!("linha {}: valor_centavos deve ser > 0", indice + 1)
                    })?;
                lancamentos.push(Lancamento {
                    tipo,
                    nome: mascarar(&texto_de(&mapa, "nome")
                        .filter(|s| !s.trim().is_empty())
                        .ok_or_else(|| format!("linha {}: falta 'nome'", indice + 1))?),
                    descricao: mascarar(&texto_de(&mapa, "descricao").unwrap_or_default()),
                    valor_centavos: valor,
                    quando: texto_de(&mapa, "quando").unwrap_or_default(),
                    comprovante: matches!(mapa.get("comprovante"), Some(Valor::Bool(true))),
                    saldo_apos_centavos: 0,
                });
            }
            outro => return Err(format!("linha {}: tipo desconhecido {outro:?}", indice + 1)),
        }
    }
    let meta_centavos = meta.ok_or("falta a linha {\"tipo\":\"meta\",...}")?;
    if lancamentos.is_empty() {
        return Err("nenhum lançamento (contribuição ou despesa)".to_string());
    }

    lancamentos.sort_by(|a, b| a.quando.cmp(&b.quando).then(a.tipo.cmp(&b.tipo)));
    let mut saldo: i64 = 0;
    let mut arrecadado: i64 = 0;
    let mut gasto: i64 = 0;
    for lanc in lancamentos.iter_mut() {
        if lanc.tipo == "contribuicao" {
            arrecadado += lanc.valor_centavos;
            saldo += lanc.valor_centavos;
        } else {
            gasto += lanc.valor_centavos;
            saldo -= lanc.valor_centavos;
        }
        lanc.saldo_apos_centavos = saldo;
    }

    let mut por_pessoa: BTreeMap<String, i64> = BTreeMap::new();
    for lanc in lancamentos.iter().filter(|l| l.tipo == "contribuicao") {
        *por_pessoa.entry(lanc.nome.clone()).or_insert(0) += lanc.valor_centavos;
    }
    let contribuintes = por_pessoa.len();
    let divisor = if participantes > 0 {
        participantes
    } else {
        contribuintes.max(1) as i64
    };
    let cota_sugerida = (meta_centavos + divisor - 1) / divisor;
    let mut cotas: Vec<Cota> = por_pessoa
        .iter()
        .map(|(nome, contribuido)| Cota {
            nome: nome.clone(),
            contribuido_centavos: *contribuido,
            falta_centavos: (cota_sugerida - contribuido).max(0),
            quitada: *contribuido >= cota_sugerida,
        })
        .collect();
    cotas.sort_by(|a, b| b.falta_centavos.cmp(&a.falta_centavos).then(a.nome.cmp(&b.nome)));

    let mut alertas: Vec<String> = Vec::new();
    let mut vistos: BTreeMap<(String, i64, String), usize> = BTreeMap::new();
    for lanc in &lancamentos {
        let chave = (lanc.nome.clone(), lanc.valor_centavos, lanc.quando.clone());
        *vistos.entry(chave).or_insert(0) += 1;
    }
    for ((nome, valor, quando), vezes) in &vistos {
        if *vezes > 1 {
            alertas.push(format!(
                "possível duplicidade: {nome} lançou {} {vezes}× em {quando}",
                formatar_reais(*valor)
            ));
        }
    }
    for lanc in lancamentos.iter().filter(|l| l.tipo == "despesa" && !l.comprovante) {
        alertas.push(format!(
            "despesa sem comprovante: {} ({}) em {}",
            lanc.nome,
            formatar_reais(lanc.valor_centavos),
            lanc.quando
        ));
    }
    if gasto > arrecadado {
        alertas.push(format!(
            "gasto ({}) maior que o arrecadado ({})",
            formatar_reais(gasto),
            formatar_reais(arrecadado)
        ));
    }
    if participantes > contribuintes as i64 {
        alertas.push(format!(
            "{} de {} participantes ainda não contribuíram",
            participantes - contribuintes as i64,
            participantes
        ));
    }
    alertas.sort();

    Ok(Relatorio {
        titulo,
        meta_centavos,
        participantes,
        prazo,
        arrecadado_centavos: arrecadado,
        gasto_centavos: gasto,
        saldo_centavos: saldo,
        falta_centavos: (meta_centavos - arrecadado).max(0),
        percentual_meta: (1000.0 * arrecadado as f64 / meta_centavos as f64).round() / 10.0,
        cota_sugerida_centavos: cota_sugerida,
        contribuintes,
        cotas,
        extrato: lancamentos,
        alertas,
    })
}

pub fn relatorio_json(rel: &Relatorio) -> String {
    let cotas: Vec<String> = rel
        .cotas
        .iter()
        .map(|c| {
            format!(
                "{{\"nome\":{},\"contribuido_centavos\":{},\"falta_centavos\":{},\"quitada\":{}}}",
                json::texto(&c.nome),
                c.contribuido_centavos,
                c.falta_centavos,
                c.quitada
            )
        })
        .collect();
    let extrato: Vec<String> = rel
        .extrato
        .iter()
        .map(|l| {
            format!(
                "{{\"tipo\":{},\"nome\":{},\"descricao\":{},\"valor_centavos\":{},\"quando\":{},\"comprovante\":{},\"saldo_apos_centavos\":{}}}",
                json::texto(&l.tipo),
                json::texto(&l.nome),
                json::texto(&l.descricao),
                l.valor_centavos,
                json::texto(&l.quando),
                l.comprovante,
                l.saldo_apos_centavos
            )
        })
        .collect();
    let alertas: Vec<String> = rel.alertas.iter().map(|a| json::texto(a)).collect();
    format!(
        "{{\"agente\":\"ara254\",\"titulo\":{},\"data_referencia\":\"{DATA_REFERENCIA}\",\"meta_centavos\":{},\"meta\":{},\"participantes\":{},\"prazo\":{},\"arrecadado_centavos\":{},\"arrecadado\":{},\"gasto_centavos\":{},\"gasto\":{},\"saldo_centavos\":{},\"saldo\":{},\"falta_centavos\":{},\"falta\":{},\"percentual_meta\":{:.1},\"cota_sugerida_centavos\":{},\"cota_sugerida\":{},\"contribuintes\":{},\"cotas\":[{}],\"extrato\":[{}],\"alertas\":[{}],\"ressalva\":\"não processa dinheiro; só organiza e presta contas\"}}",
        json::texto(&rel.titulo),
        rel.meta_centavos,
        json::texto(&formatar_reais(rel.meta_centavos)),
        rel.participantes,
        json::texto(&rel.prazo),
        rel.arrecadado_centavos,
        json::texto(&formatar_reais(rel.arrecadado_centavos)),
        rel.gasto_centavos,
        json::texto(&formatar_reais(rel.gasto_centavos)),
        rel.saldo_centavos,
        json::texto(&formatar_reais(rel.saldo_centavos)),
        rel.falta_centavos,
        json::texto(&formatar_reais(rel.falta_centavos)),
        rel.percentual_meta,
        rel.cota_sugerida_centavos,
        json::texto(&formatar_reais(rel.cota_sugerida_centavos)),
        rel.contribuintes,
        cotas.join(","),
        extrato.join(","),
        alertas.join(",")
    )
}

pub fn analisar(entrada: &str) -> Result<String, String> {
    Ok(relatorio_json(&relatorio(entrada)?))
}

pub const DEMO_JSONL: &str = "\
{\"tipo\":\"meta\",\"titulo\":\"Festa de fim de ano da turma\",\"meta_centavos\":180000,\"participantes\":6,\"prazo\":\"2026-12-20\"}\n\
{\"tipo\":\"contribuicao\",\"nome\":\"Lia\",\"valor_centavos\":30000,\"quando\":\"2026-12-10\",\"descricao\":\"cota cheia\"}\n\
{\"tipo\":\"contribuicao\",\"nome\":\"Rafa\",\"valor_centavos\":30000,\"quando\":\"2026-12-10\",\"descricao\":\"cota cheia\"}\n\
{\"tipo\":\"contribuicao\",\"nome\":\"Theo\",\"valor_centavos\":15000,\"quando\":\"2026-12-11\",\"descricao\":\"primeira metade\"}\n\
{\"tipo\":\"contribuicao\",\"nome\":\"Theo\",\"valor_centavos\":15000,\"quando\":\"2026-12-11\",\"descricao\":\"primeira metade\"}\n\
{\"tipo\":\"contribuicao\",\"nome\":\"Mia\",\"valor_centavos\":30000,\"quando\":\"2026-12-12\",\"descricao\":\"cota cheia\"}\n\
{\"tipo\":\"despesa\",\"nome\":\"Salão do bairro\",\"valor_centavos\":45000,\"quando\":\"2026-12-13\",\"descricao\":\"reserva do espaço\",\"comprovante\":true}\n\
{\"tipo\":\"despesa\",\"nome\":\"Mercado Central\",\"valor_centavos\":38250,\"quando\":\"2026-12-14\",\"descricao\":\"bebidas e descartáveis\",\"comprovante\":true}\n\
{\"tipo\":\"despesa\",\"nome\":\"Depósito de gelo\",\"valor_centavos\":2400,\"quando\":\"2026-12-14\",\"descricao\":\"gelo e carvão\",\"comprovante\":false}\n";

pub fn demo_relatorio() -> Relatorio {
    relatorio(DEMO_JSONL).expect("demo fixa é válida")
}

pub fn demo() -> String {
    relatorio_json(&demo_relatorio())
}
