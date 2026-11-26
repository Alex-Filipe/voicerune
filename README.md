<p align="center">
  <img src="assets/icone/voicerune-256.png" width="96" alt="Ícone do VoiceRune">
</p>

<h1 align="center">VoiceRune</h1>

<p align="center">
  <b>Cancelamento de ruído do microfone com IA. Simples, leve e 100 % local.</b><br>
  Windows e macOS · escrito em Rust
</p>

<p align="center">
  <img alt="Licença MIT" src="https://img.shields.io/badge/licen%C3%A7a-MIT-blue">
  <img alt="Windows e macOS" src="https://img.shields.io/badge/plataformas-Windows%20%7C%20macOS-lightgrey">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1.99%2B-orange">
  <img alt="Status" src="https://img.shields.io/badge/status-em%20desenvolvimento-yellow">
</p>

<p align="center">
  <img src="docs/imagens/janela-mac.png" width="380" alt="Janela do VoiceRune no macOS: onda ao vivo, volume, modos Leve e Forte, microfone e saída">
</p>

O VoiceRune tira o barulho de fundo (teclado, ventilador, TV, gente conversando) da sua voz **antes** que ela
chegue no Discord, Meet, Zoom, OBS ou num jogo. Nasceu para substituir o Voicemeeter Banana para quem só
usava o cancelamento de ruído: em vez de um mixer cheio de botões, uma tela só, com um botão que liga a IA.

## Destaques

- **Dois modos de IA:** **Leve** ([RNNoise](https://github.com/xiph/rnnoise), quase sem custo de CPU) e **Forte**
  ([DeepFilterNet3](https://github.com/Rikorose/DeepFilterNet), limpeza mais agressiva). A troca é feita com o app
  aberto, sem reiniciar nada.
- **Onda ao vivo em duas camadas:** em cinza o que o mic ouviu; em cor o que sobrou depois da IA. O cinza que
  sobra é o ruído que foi tirado.
- **Testar voz:** grava 5 s e toca **Original × Limpo** lado a lado para você ouvir a diferença.
- **Mora na bandeja / barra de menus:** fechar a janela deixa o app num ícone, com um painel rápido (liga/desliga,
  modo, volume).
- **Iniciar com o sistema** (opcional, só na bandeja), **instância única** e a última configuração volta sozinha.
- **Tema claro/escuro** seguindo o sistema; no macOS 26, vidro **Liquid Glass**.
- **Privado:** zero rede, zero telemetria. O áudio nunca sai do seu computador.

## Como funciona

```mermaid
flowchart LR
    A[🎙️ Microfone] --> B[VoiceRune<br/>IA Leve ou Forte]
    B --> C[Cabo virtual<br/>VB-Cable / BlackHole]
    C --> D[Discord, Meet,<br/>Zoom, OBS...]
```

O VoiceRune lê o microfone, limpa o áudio e o envia para um **cabo de áudio virtual**. No app da chamada,
você escolhe o cabo como microfone.

| | Windows | macOS |
|---|---|---|
| Cabo virtual (instalar à parte) | [VB-Cable](https://vb-audio.com/Cable/) (grátis) | [BlackHole 2ch](https://github.com/ExistentialAudio/BlackHole) (`brew install --cask blackhole-2ch`) |
| Microfone no Discord/Meet | **CABLE Output** | **BlackHole 2ch** |

## Números medidos

Medidos nas máquinas de desenvolvimento (Windows 11 e MacBook Air M4), com a IA ligada. Os métodos e as
tabelas completas estão em [`docs/03-audio.md`](docs/03-audio.md) e [`docs/04-ia-ruido.md`](docs/04-ia-ruido.md).

| | Leve (RNNoise) | Forte (DeepFilterNet3) |
|---|---|---|
| Latência ponta a ponta, Windows (baixa latência) | ~98 ms | ~115 ms |
| Latência ponta a ponta, macOS | ~57 ms | ~76 ms |
| CPU do app, Windows (% do PC) | < 0,1 % | ~1,0–1,2 % |

Para comparar: o Voicemeeter Banana, na mesma máquina Windows, adicionava ~128 ms.

## Status

Em desenvolvimento, já testado em chamadas de verdade (Discord, Google Meet e entrevista em vídeo). Ainda **não há instalador**: por enquanto é
preciso compilar (abaixo).

| | Windows | macOS (Apple Silicon) |
|---|---|---|
| App com janela, bandeja e IA | ✅ | ✅ |
| Iniciar com o sistema | ✅ | ✅ (falta conferir num login de verdade) |
| Pacote (`.app` / instalador) | — | `.app` com assinatura ad hoc |
| Presets | em breve | em breve |

O plano completo está em [`docs/01-fases.md`](docs/01-fases.md).

## Compilar

Requer [Rust](https://rustup.rs) 1.99 ou mais novo. No Windows, também o VS Build Tools (workload C++).

```bash
git clone https://github.com/Alex-Filipe/voicerune.git
cd voicerune
cargo build --release
```

O app fica em `<target-dir>/release/voicerune` (`.exe` no Windows). Ferramentas de medição (latência, benchmark
dos modelos, gravação A/B) ficam no binário `voicerune-dev`.

> **Nota:** o `.cargo/config.toml` aponta o `target-dir` para uma pasta do Windows. Em outro sistema, defina
> `CARGO_TARGET_DIR` (por exemplo, `export CARGO_TARGET_DIR="$HOME/dev/cargo-target/voicerune"`).

**macOS:** para gerar o `VoiceRune.app` (ícone, pedido de permissão do microfone, assinatura ad hoc):

```bash
scripts/empacotar-mac.sh
open "$CARGO_TARGET_DIR/release/VoiceRune.app"
```

## Estrutura

| Crate | Papel |
|---|---|
| [`crates/core`](crates/core) | Motor de áudio: modelos de IA, ganho, medidores, gravação A/B |
| [`crates/audio`](crates/audio) | Captura e saída (`cpal`; WASAPI de baixa latência no Windows) |
| [`crates/ui`](crates/ui) | Telas em [Slint](https://slint.dev) |
| [`crates/app`](crates/app) | O programa `voicerune`: janela, bandeja, configuração, partida |
| [`crates/ferramentas`](crates/ferramentas) | `voicerune-dev`: medições e testes de bancada |

A documentação técnica (arquitetura, áudio, modelos, interface, decisões) está em [`docs/`](docs/).

## Licença

[MIT](LICENSE). Usa RNNoise via [`nnnoiseless`](https://github.com/jneem/nnnoiseless) (BSD-3-Clause),
DeepFilterNet (MIT/Apache-2.0) e [Slint](https://slint.dev) (licença royalty-free). O BlackHole e o
VB-Cable são instalados à parte e não vêm embutidos.
