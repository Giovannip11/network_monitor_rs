# network_monitor_rs

Reescrita em Rust + C do projeto `network_monitor` (Python). Um crate único
(`network_monitor`) com dois binários, organizado por responsabilidade:

```
src/
├── lib.rs              # declara os módulos abaixo
├── common/             # tipos compartilhados (Device, Event...), concorrência, logger
├── config.rs           # paths + detecção de rede local
├── scanner/            # wrapper seguro sobre o C (mod.rs + ffi.rs)
├── monitor.rs          # diff entre snapshots de dispositivos
├── device_manager.rs   # merge/classificação de dispositivos
├── events.rs           # eventos/alertas a partir do diff
├── storage.rs          # SQLite (único módulo que toca o banco)
├── analysis.rs         # estatísticas sobre o histórico
├── report.rs           # geração de PDF
└── bin/
    ├── cli.rs           # interface não-interativa
    └── tui/             # interface TUI (ratatui + crossterm)
        ├── main.rs, app.rs, event.rs
        ├── ui/           # telas: start, dashboard, scan, alerts, reports, settings
        └── widgets/      # componentes reutilizáveis: tabela, header, status bar

lowlevel/                # C: ARP discovery + SYN scan via raw sockets/libpcap
├── include/netcore.h     # única API pública exposta ao Rust
└── src/*.c
```

Por que um crate só: o projeto ainda é pequeno (os módulos de lógica têm
20-100 linhas cada) — dividir isso em crates separados só adicionava
`Cargo.toml` repetidos e indireção sem ganho real de isolamento. A separação
que importa de verdade é por linguagem: C fica isolado em `lowlevel/`, e o
único ponto de FFI é `src/scanner/ffi.rs`. Se algum módulo crescer a ponto de
justificar compilação independente ou reuso em outro binário, promovê-lo a
crate próprio nesse ponto é uma extração mecânica.

## Status

TUI navegável (tela inicial, abas, tabela de dispositivos, alertas) com o
pipeline de scan plugado. O SYN scan em C ainda trava em alguns cenários
depois do ARP discovery — pendente de depuração.

## Build

```bash
cargo build
```

## Rodar

```bash
cargo run --bin network-monitor-tui
cargo run --bin network-monitor-cli -- scan
```

O scan real usa raw sockets, então precisa de root ou da capability:

```bash
sudo setcap cap_net_raw,cap_net_admin=eip target/release/network-monitor-tui
```
