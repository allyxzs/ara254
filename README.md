# ARA 254 · Vaquinhas Transparentes

![Demonstração do ARA 254](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 254">

**Arrecadação entre amigos com prestação de contas — todo mundo vê o mesmo extrato.**

> **Ressalva honesta:** o ARA 254 **não processa dinheiro**. Ele não recebe,
> não guarda e não transfere valores; só organiza os lançamentos que você
> registra e presta contas deles. O pagamento continua onde vocês já fazem
> (Pix, transferência, dinheiro vivo) — aqui fica a transparência.

Você registra a meta, as contribuições e as despesas num arquivo JSONL;
o agente calcula quanto entrou, quanto saiu, o saldo, quanto falta para
a meta, a cota sugerida por participante, quem já quitou e levanta os
alertas que evitam climão: lançamento duplicado, despesa sem comprovante,
gasto maior que o arrecadado e quem ainda não contribuiu. Tudo **na sua
máquina**, em Rust só com a biblioteca padrão — zero crates externas.

## Demonstração (saída real, conferida)

`./bin/ara254 demo` roda offline com dados fictícios fixos
(referência 2026-12-16): a vaquinha da "Festa de fim de ano da turma".

```json
{
  "meta": "R$ 1.800,00",
  "arrecadado": "R$ 1.200,00",
  "gasto": "R$ 856,50",
  "saldo": "R$ 343,50",
  "falta": "R$ 600,00",
  "percentual_meta": 66.7,
  "cota_sugerida": "R$ 300,00",
  "alertas": [
    "2 de 6 participantes ainda não contribuíram",
    "despesa sem comprovante: Depósito de gelo (R$ 24,00) em 2026-12-14",
    "possível duplicidade: Theo lançou R$ 150,00 2× em 2026-12-11"
  ]
}
```

![Interface do ARA 254: anel da meta e extrato em preto/verde-lima](assets/print.png)

![Gráfico de prestação de contas](assets/grafico.svg)

## Como rodar

Requer Rust/cargo (zero dependências para baixar).

```bash
./bin/ara254 demo                            # demonstração offline (JSON)
./bin/ara254 analisar exemplo/vaquinha.jsonl # prestação de contas da sua
./bin/ara254 grafico assets/grafico.svg      # gráfico SVG determinístico
./bin/ara254 serve                           # interface em http://127.0.0.1:2540
make check                                   # testes + gráfico byte a byte
```

Na interface web (preto/verde-lima), o anel mostra o percentual da meta,
as pílulas mostram a cota de cada pessoa e o extrato traz o saldo após
cada lançamento.

## Formato de entrada (JSONL)

```jsonl
{"tipo":"meta","titulo":"Festa da turma","meta_centavos":180000,"participantes":6,"prazo":"2026-12-20"}
{"tipo":"contribuicao","nome":"Lia","valor_centavos":30000,"quando":"2026-12-10","descricao":"cota cheia"}
{"tipo":"despesa","nome":"Salão do bairro","valor_centavos":45000,"quando":"2026-12-13","descricao":"reserva","comprovante":true}
```

Valores sempre em centavos inteiros. A cota sugerida é a meta dividida
pelos participantes, arredondada para cima — ninguém fica devendo
centavo por arredondamento.

## API local

| Rota | O que devolve |
|---|---|
| `GET /` | interface web |
| `GET /api/health` | `{"ok":true,"agente":"ara254","porta":2540}` |
| `GET /api/demo` | prestação de contas da demonstração |
| `POST /api/analisar` | prestação de contas do JSONL enviado no corpo |

## Testes

```bash
cargo test
```

12 testes de integração cobrem meta/cotas/extrato/alertas, cota com
resto, formatação, mascaramento de segredos, erros de entrada, gráfico
determinístico e o servidor (health, demo, POST, página, erro 400).

## Privacidade

Servidor só em `127.0.0.1:2540`, sem rede externa, sem telemetria.
Nomes da demonstração são fictícios; segredos que aparecerem nos
lançamentos são mascarados (`••••`).

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
