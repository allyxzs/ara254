use ara254::{grafico, nucleo, servidor, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn demo_deterministica_e_numeros() {
    assert_eq!(nucleo::demo(), nucleo::demo());
    let rel = nucleo::demo_relatorio();
    assert_eq!(rel.meta_centavos, 180_000);
    assert_eq!(rel.arrecadado_centavos, 120_000);
    assert_eq!(rel.gasto_centavos, 85_650);
    assert_eq!(rel.saldo_centavos, 34_350);
    assert_eq!(rel.falta_centavos, 60_000);
    assert_eq!(rel.percentual_meta, 66.7);
}

#[test]
fn cota_sugerida_e_quitacao() {
    let rel = nucleo::demo_relatorio();
    assert_eq!(rel.cota_sugerida_centavos, 30_000);
    assert_eq!(rel.contribuintes, 4);
    assert!(rel.cotas.iter().all(|c| c.quitada));
    let theo = rel.cotas.iter().find(|c| c.nome == "Theo").unwrap();
    assert_eq!(theo.contribuido_centavos, 30_000);
}

#[test]
fn extrato_saldo_corrido() {
    let rel = nucleo::demo_relatorio();
    assert_eq!(rel.extrato.len(), 8);
    assert_eq!(rel.extrato.first().unwrap().saldo_apos_centavos, 30_000);
    assert_eq!(rel.extrato.last().unwrap().saldo_apos_centavos, rel.saldo_centavos);
}

#[test]
fn alertas_duplicidade_sem_comprovante_e_faltantes() {
    let rel = nucleo::demo_relatorio();
    assert_eq!(rel.alertas.len(), 3);
    assert!(rel.alertas.iter().any(|a| a.contains("duplicidade")));
    assert!(rel.alertas.iter().any(|a| a.contains("sem comprovante")));
    assert!(rel.alertas.iter().any(|a| a.contains("ainda não contribuíram")));
}

#[test]
fn gasto_maior_que_arrecadado_alerta() {
    let entrada = "{\"tipo\":\"meta\",\"meta_centavos\":10000,\"participantes\":2}\n\
                   {\"tipo\":\"contribuicao\",\"nome\":\"Lia\",\"valor_centavos\":1000,\"quando\":\"2026-12-10\"}\n\
                   {\"tipo\":\"despesa\",\"nome\":\"Loja\",\"valor_centavos\":5000,\"quando\":\"2026-12-11\",\"comprovante\":true}\n";
    let rel = nucleo::relatorio(entrada).unwrap();
    assert_eq!(rel.saldo_centavos, -4_000);
    assert!(rel.alertas.iter().any(|a| a.contains("maior que o arrecadado")));
}

#[test]
fn cota_com_resto_arredonda_para_cima() {
    let entrada = "{\"tipo\":\"meta\",\"meta_centavos\":10000,\"participantes\":3}\n\
                   {\"tipo\":\"contribuicao\",\"nome\":\"Lia\",\"valor_centavos\":3333,\"quando\":\"2026-12-10\"}\n";
    let rel = nucleo::relatorio(entrada).unwrap();
    assert_eq!(rel.cota_sugerida_centavos, 3_334);
    assert_eq!(rel.cotas[0].falta_centavos, 1);
    assert!(!rel.cotas[0].quitada);
}

#[test]
fn formatar_reais() {
    assert_eq!(nucleo::formatar_reais(180_000), "R$ 1.800,00");
    assert_eq!(nucleo::formatar_reais(5), "R$ 0,05");
    assert_eq!(nucleo::formatar_reais(-4_000), "-R$ 40,00");
}

#[test]
fn mascarar_segredo_e_email() {
    let saida = nucleo::mascarar("pix token=abc123secreto de lia@exemplo.com");
    assert!(!saida.contains("abc123secreto"));
    assert!(!saida.contains("lia@exemplo.com"));
    assert!(saida.contains("••••"));
}

#[test]
fn erros_de_entrada() {
    assert!(nucleo::relatorio("").is_err());
    assert!(nucleo::relatorio("{\"tipo\":\"contribuicao\",\"nome\":\"Lia\",\"valor_centavos\":100}").is_err());
    assert!(nucleo::relatorio("{\"tipo\":\"meta\",\"meta_centavos\":0}").is_err());
    assert!(nucleo::relatorio(
        "{\"tipo\":\"meta\",\"meta_centavos\":1000}\n{\"tipo\":\"outro\"}"
    )
    .is_err());
    assert!(nucleo::relatorio(
        "{\"tipo\":\"meta\",\"meta_centavos\":1000}\n{\"tipo\":\"despesa\",\"nome\":\"X\",\"valor_centavos\":-5}"
    )
    .is_err());
}

#[test]
fn grafico_deterministico() {
    let svg = grafico::grafico_svg();
    assert_eq!(svg, grafico::grafico_svg());
    assert!(svg.contains("R$ 1.200,00"));
    assert!(svg.contains("#a3e635"));
}

#[test]
fn pagina_tem_anel_extrato_e_ressalva() {
    assert!(web::PAGINA.contains("Vaquinhas"));
    assert!(web::PAGINA.contains("conic-gradient"));
    assert!(web::PAGINA.contains("Não processa dinheiro"));
    assert!(web::PAGINA.contains("/api/analisar"));
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let ouvinte = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || servidor::servir_em(ouvinte));

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"));
    assert!(health.contains("{\"ok\":true,\"agente\":\"ara254\",\"porta\":2540}"));

    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"percentual_meta\":66.7"));

    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("ARA 254"));

    let corpo = "{\"tipo\":\"meta\",\"meta_centavos\":10000,\"participantes\":2}\n{\"tipo\":\"contribuicao\",\"nome\":\"Lia\",\"valor_centavos\":5000,\"quando\":\"2026-12-10\"}\n";
    let post = pedir(
        porta,
        &format!(
            "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("\"arrecadado_centavos\":5000"));

    let invalido = pedir(
        porta,
        "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\n{}",
    );
    assert!(invalido.contains("400 Bad Request"));
}
