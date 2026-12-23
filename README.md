# meu_gerenciador

Monitor de processos e uso de memória em tempo real, feito em Rust com interface gráfica (`eframe`/`egui`) e leitura de métricas do sistema (`sysinfo`).

## Funcionalidades
- Lista processos ativos do sistema operacional com PID e consumo de RAM.
- Filtra processos com consumo acima de 100 MB.
- Ordena por uso de memória.
- Limpa sufixos comuns dos nomes (ex.: `.exe`, `.Root`).
- Agrupa processos por nome utilizando `HashMap`.
- Permite encerrar processos diretamente pela interface.

## Stack
- **Linguagem:** Rust
- **Crates:** `sysinfo`, `eframe` / `egui`

## Como executar
```bash
cargo run --release
