# network_monitor_rs

Reescrita em Rust + C do projeto `network_monitor` (Python), organizada em 3 camadas:

```
interface/   (Rust)  tui, cli, config, report
logic/       (Rust)  scanner, monitor, device_manager, events, storage, analysis, common
lowlevel/    (C)     sockets, packet_capture, arp, interfaces, syscalls
```

Regra de dependência: `interface -> logic -> lowlevel`, nunca o inverso.
Único ponto de FFI: `logic/scanner/src/ffi.rs`.

## Status

Esqueleto inicial — assinaturas e estrutura de módulos definidas, implementações
marcadas com `TODO`. Nada aqui ainda faz scan de rede de verdade.

## Build

```bash
cargo build
```

## Rodar

```bash
cargo run --bin network-monitor-tui
cargo run --bin network-monitor-cli -- scan
```
