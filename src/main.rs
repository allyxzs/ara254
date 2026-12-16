//! ARA 254 — Vaquinhas Transparentes (CLI + servidor local 127.0.0.1:2540).

use ara254::{grafico, nucleo, servidor};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 254 Vaquinhas Transparentes — arrecadação entre amigos com prestação de contas.

Uso: ara254 <comando> [opções]

Comandos:
  demo                      demonstração offline determinística (JSON)
  analisar ARQUIVO.jsonl    prestação de contas da sua vaquinha (JSON)
  grafico [ARQUIVO]         gera o gráfico SVG (padrão: assets/grafico.svg)
  serve [--porta N]         interface web em 127.0.0.1:2540
  --version / --help

Ressalva: não processa dinheiro — só organiza e presta contas.
Demo, testes e CI são 100% offline. Segredos sempre mascarados (••••).
";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara254 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "analisar" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            let entrada = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))?;
            println!("{}", nucleo::analisar(&entrada)?);
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(nucleo::PORTA);
            servidor::servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
