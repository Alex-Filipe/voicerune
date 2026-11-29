# Fases

**Status atual:** Fase 4 **concluída** (2026-11-29; branch `claude/fase4-app`): blocos 1 a 3 e 5 concluídos (Alex usa o app no Windows há ~15 dias, "tá bom demais", 2026-11-28);
bloco 4 feito no código (última configuração salva, instância única, iniciar com o sistema e **presets**, 2026-11-28; presets conferidos pelo Alex em 2026-11-29). Página **Teste** (gravar e ouvir A/B) feita.
Visual **vidro** com fundo sólido feito e **aprovado pelo Alex** (2026-10-23); desfoque no Windows testado e descartado.
- Modos: **Leve** = RNNoise (padrão) · **Forte** = DeepFilterNet3. `voicerune` abre a janela
  Slint ligada ao motor e põe um ícone na bandeja (clique = flyout; menu Abrir/Sair); fechar a
  janela deixa o app só na bandeja. A última configuração volta ao abrir
  (`%APPDATA%\VoiceRune\config.ini`, ou o antigo `mic-limpo`). Sem janela nem bandeja: `voicerune-dev rodar`.
- Nome **VoiceRune** no código e nos textos desde 2026-10-30 (config e partida antigas migram sozinhas).
- Latência com a IA ligada: Leve ~98 ms / Forte ~115 ms com `--baixa-latencia` (padrão ~130 /
  ~149 ms); Voicemeeter atual ~128 ms. Nova meta pendente (Alex decide).

**Plano da Fase 4** (decidido: processo único; trocar Leve ↔ Forte recarrega o modelo):

| Bloco | O quê | Status |
|---|---|---|
| 1. Motor controlável | ganho e medidor no `core`; `Controlador` no app troca modo/dispositivo/backend sem reiniciar; avisos por canal | concluído |
| 2. UI ligada | `voicerune` abre a janela Slint com dados reais; `aplicar` fora da thread da janela; medidor só com a janela visível; reagir a aviso fatal | concluído |
| 3. Bandeja + flyout | `SystemTrayIcon` do Slint 1.18 (`Shell_NotifyIconW`, sem crate extra); fechar destrói o componente; flyout junto da bandeja | concluído |
| 4. Config + presets | arquivo em `%APPDATA%\VoiceRune`, presets, iniciar com o sistema | concluído (presets em 2026-11-28, conferidos pelo Alex em 2026-11-29) |
| 5. Uso diário | Alex usa alguns dias | concluído: ~15 dias de uso no Windows, aprovado (2026-11-28) |

**Próximo passo:** Alex quer melhorias antes de seguir. A primeira (página Teste) está feita; no
teste ele achou o **Forte ruim (às vezes corta)** e cogita trocar o Forte por um modo
**Personalizado**. Causa achada e **corrigida** (dither no invólucro do DFN; ver `04-ia-ruido.md`) e mic
ajustado (sem gate); Alex reouviu: "parece que corrigiu". Medidor de duas camadas (original × depois da
IA) feito e aprovado; cartão "CPU do app" (% do PC) feito; cancelamento virou chave + Leve | Forte | Personalizado
(desabilitado) com "?" feito e aprovado. Alex: Personalizado fica bloqueado por enquanto. Instância única
feita, com o bug da janela vazia ao restaurar corrigido (falta o Alex conferir pelo atalho). Iniciar com o
sistema (+ "Só na bandeja") feito; falta o Alex ligar no app de release e reiniciar o PC de verdade. Se o Forte
voltar a picotar, medir underruns ao vivo (`voicerune-dev rodar --modelo dfn`). Visual "vidro" com fundo sólido
feito e aprovado pelo Alex (ver `05-interface.md`, Visual vidro). Desfoque no Windows testado de novo em 2026-11-01
(Mica, depois Acrylic) e **descartado pelo Alex**: fica o fundo sólido; desfoque só no Mac (Fase 5). **Presets feitos (2026-11-28)**, ver `05-interface.md`, Presets. **Uso diário (bloco 5) concluído:** ~15 dias no Windows, aprovado pelo Alex (2026-11-28). Presets conferidos pelo Alex (2026-11-29) → **Fase 4 concluída**. **Próximo:** fechar a Fase 5 no Mac (bloco 4: opcionais da chave de partida e do Dock, certificado próprio a decidir; bloco 5: uso no Mac) e escolher entre as pendências e a Fase 6. A onda custa ~+1,5 ponto de 1 núcleo (fica a 30 Hz
salvo pedido do Alex). Pendências que não bloqueiam: CPU com medidor animado e
Forte com voz (Discord fechado); reabrir após aviso fatal (desplugar um dispositivo); listas de
dispositivos não atualizam ao plugar; migração do registro não testada de verdade; teste com jogo aberto; underrun na partida do DFN; gate do
mic antes do app; corte audível da troca não medido ponta a ponta (hipótese ~0); timer do
medidor acorda com a janela minimizada. **Não reproduzido:** o app aberto às 20:08 de 2026-10-21 mostrou
Leve, 0 dB e tema claro com o `config.ini` em Forte, +5 dB, sistema (Alex não mexeu); depois disso, ler e
gravar conferem (ver `05-interface.md`, Configuração salva).
**Repositório:** público em https://github.com/Alex-Filipe/voicerune desde 2026-11-07 (`main` = fase 4 até aqui).
**Mac (Fase 5, decidida antes dos presets):** blocos 1 e 2 prontos — app roda no Mac com BlackHole (Leve ~57 ms, Forte ~76 ms) e funcionou numa chamada de verdade (entrevista do Alex, 2026-11-13). **Bloco 3 concluído:** janela no Mac desenhada pela GPU (FemtoVG) com o vidro Liquid Glass do macOS 26 (tom dos widgets) e flyout embaixo do ícone da barra de menus (Abrir/Sair nele), aprovados pelo Alex. Em 2026-11-13: véu de 65 % sobre o vidro (escolha do Alex), bug do tema "Do sistema" corrigido e bloco 3 conferido pelo Alex com o mouse → **bloco 3 concluído**. **Bloco 4 em andamento (2026-11-26):** `.app` (script `scripts/empacotar-mac.sh`), permissão do mic e instância única feitos e conferidos; Meet com o Forte "perfeito" (Alex). Iniciar com o sistema por LaunchAgent feito (conferido por teste; **desligado** a pedido do Alex). **Próximo (Mac):** Alex conferir a chave "Iniciar com o sistema" na tela e o clique no Dock (opcionais); decidir se vale um certificado próprio (cada build pede o mic de novo); ~~conferir no Windows que o build não mudou~~ feito em 2026-11-28 (build e 27 testes ok; app não aberto pela tela) → falta só o opcional acima para fechar o bloco 4 da Fase 5. Ver `08-ambiente.md` e `03-audio.md`,
macOS, e o histórico abaixo.

| Fase | Entrega | Critério de pronto | Status |
|---|---|---|---|
| 0. Fundação | Estrutura, docs, git, workspace Rust vazio | `cargo build` passa no Windows | concluída |
| 1. Protótipo do núcleo | Mic → IA → VB-Cable (Windows) | Funciona no Discord; CPU/RAM/latência medidas | concluída |
| 2. Comparação de modelos | RNNoise vs DeepFilterNet vs Voicemeeter atual | Tabela custo × qualidade; define modos Leve/Forte | concluída: Leve = RNNoise, Forte = DFN3 |
| 3. Mockup da UI | Tela principal + flyout da bandeja | Visual aprovado pelo Alex | concluída |
| 4. App mínimo usável | UI Slint + bandeja + presets + config | Uso diário no Windows | concluída (2026-11-29) |
| 5. macOS | Mesmo app no M4 com BlackHole | Funciona nos dois SOs | em andamento (blocos 1–3 concluídos; bloco 4 quase: build no Windows conferido) |
| 6. Dispositivo virtual próprio | Plugin HAL (Mac), depois driver Windows | Sem depender de VB-Cable/BlackHole | — |
| 7. Extras | Roteamento avançado, atalhos, auto-start, instalador | Conforme necessidade | — |

## Histórico
- 2026-10-20 — Fase 0 iniciada: pasta, docs, git e esqueleto do workspace criados.
  Rust ainda não instalado no Windows → build pendente.
- 2026-10-20 — Rust 1.99.1 (stable-msvc, via rustup) e VS Build Tools 2022 17.14 (workload C++)
  instalados via winget. `cargo build` passa → Fase 0 concluída.
- 2026-10-20 — Fase 1, bloco 1: protótipo CLI `mic-limpo` (cpal 0.18 → RNNoise/`nnnoiseless` →
  `rtrb` → CABLE Input) com `--listar`, `--bench`, `--sem-ia`, `--folga-ms`, `--segundos`.
  Teste de 8 s sem underruns; RNNoise ~0,4 % de um núcleo; RAM privada 2,1 MB; latência estimada
  75,8 ms (maior parte no buffer de saída do WASAPI). Medições em `03-audio.md` e `04-ia-ruido.md`.
- 2026-10-20 — Fase 1, bloco 2: `--medir-latencia` (cliques → CABLE Output), `--sondar`
  (WASAPI direto), `--buffer`, `--teto-ms` e feature `realtime`. Medido ~125 ms (IA off) /
  ~135 ms (RNNoise); VB-Cable ~55 ms; `cpal` não reduz o período abaixo de 10 ms. Sonda mostra
  IAudioClient3 com período ~3 ms no mic e no CABLE Input. Folga/teto menores e MMCSS sem ganho real.
- 2026-10-20 — Latência do Voicemeeter atual medida com `--comparar` (correlação, mesmo som):
  Voicemeeter ~128 ms × app com RNNoise ~130 ms. Latência do app equivale à de hoje.
- 2026-10-20 — Fase 1, bloco 3: teste no Discord pelo Alex (entrada = CABLE Output, Voicemeeter
  aberto em paralelo): teclado e TikTok no celular não audíveis com a IA. **Fase 1 concluída.**
- 2026-10-20 — Refatoração da arquitetura: motor e métricas foram para `core` (com 3 testes
  novos), backend `cpal` para o crate `audio`, ferramentas para `mic-limpo-dev`. App de 8 s igual
  a antes (0 underruns, DSP 0,4 %, atrasos iguais); bench igual. Ver `02-arquitetura.md`.
- 2026-10-20 — Validação da refatoração: `latencia` 124,1 / 116,7 ms, 0 underruns (igual a antes).
- 2026-10-20 — Backend WASAPI de baixa latência (`crates/audio/src/wasapi.rs`, `--baixa-latencia`):
  medido 83,9 / 88,1 ms (padrão 118,6 ms), 0 underruns, CPU 1,37 % × 1,17 %, RAM igual.
- 2026-10-20 — Fase 2, bloco 1 (branch `claude/fase2-modelos-3e5d58`): sonda isolada do DeepFilterNet3
  (libDF 0.5.6 + tract 0.19, git): compila no Rust 1.99; ~6,2 % de um núcleo (RNNoise 0,4 %),
  atraso algorítmico 30 ms (RNNoise 10 ms), RAM privada 20,5 MB, binário 25 MB (21,9 com LTO),
  nada de rede. Aloca por quadro → precisa de thread própria. Tabela em `04-ia-ruido.md`.
  **Próximo passo:** Alex decide se aceita o peso; se sim, integrar no `core` (trait de modelo,
  DFN em thread própria), `--modelo`, bench e `processar` para escuta A/B.
- 2026-10-20 — Fase 2, bloco 2: DFN3 integrado no `core` (feature `dfn`, thread própria
  `mic-limpo-ia`), `--modelo rnnoise|dfn` e `--limite-db N` no app e no `latencia`; `bench` compara
  os modelos; novos `mic-limpo-dev gravar` e `processar` (WAV por modelo + SI-SDR). 10 testes ok.
  Armadilha: limiares do `default_with_ch` (plugin LADSPA) deixavam o DFN pior que o RNNoise;
  com os do binário oficial o DFN ganha ~6 dB de SI-SDR num ruído e empata no outro, a 8 % de um
  núcleo. Modos propostos: Leve = RNNoise, Forte = DFN3 (tabelas em `04-ia-ruido.md`).
  **Próximo passo:** com o Discord fechado, teste em tempo real (`mic-limpo --modelo dfn`) e
  `mic-limpo-dev latencia --modelo dfn` (padrão e `--baixa-latencia`); Alex grava a própria voz
  com ruído (`gravar`) e escuta os WAVs do `processar` para decidir modos e limite de redução.
- 2026-10-20 — Fase 2, bloco 3 (Discord fechado): latência ponta a ponta com a IA ligada —
  Leve ~130 ms / Forte ~149 ms no padrão; ~98 / ~115 ms com `--baixa-latencia` (Voicemeeter
  ~128). Thread própria do DFN sem custo de latência mensurável. Tempo real com DFN: 0 perdas,
  1 underrun só na partida em ~metade das vezes (some com folga 15 ms). Resumo do app agora mostra
  o modelo. **Próximo passo:** Alex grava a voz com ruído (`mic-limpo-dev gravar voz.wav`), escuta
  os WAVs do `processar` e decide modos e limite; depois decidir se o Forte exige `--baixa-latencia`.
- 2026-10-20 — Fase 2, bloco 4: escuta A/B do Alex (voz + teclado + TikTok, 4 variantes):
  nenhuma diferença percebida; teclado audível em todas. Descoberto gate no mic antes do app
  (17 % de quadros com zeros digitais). **Próximo passo:** Alex decide os modos (ver
  `04-ia-ruido.md`) e, se quiser, refaz a gravação com as melhorias do mic desligadas.
- 2026-10-20 — **Fase 2 concluída.** Alex decidiu: Leve = RNNoise (padrão) e Forte = DFN3 no app
  (`--modelo dfn`, recomendado com `--baixa-latencia`); limite de redução desligado por padrão.
  Pendências que não bloqueiam: teste difícil do Forte com o mic sem gate (desligar melhorias do
  Windows); underrun único na partida com DFN. **Próximo passo:** mesclar a branch da fase 2 e
  seguir na fase 3/4 (UI com seletor Leve/Forte).
- 2026-10-20 — Fase 3: 3 direções em HTML; Alex escolheu a A (Fluent compacto) com barra lateral
  de ícones. Feita em Slint (`crates/ui`, prévia `mic-limpo-ui-previa`, dados estáticos):
  janela parada 20 MB (4 MB privada), 0 % CPU; com medidor a 30 Hz, 1,6 % de 1 núcleo; laço de
  eventos rodando em 30–106 ms; sem dependências de rede. Capturas em `docs/mockups/capturas/`.
  Falta: aprovação das capturas pelo Alex.
- 2026-10-20 — Fase 3: corrigidas caixas de seleção invisíveis com o tema do sistema (ver
  `05-interface.md`); ícone próprio da janela. **Visual aprovado pelo Alex → Fase 3 concluída.**
  Fase 4 parte de `crates/ui` (telas + global `Dados`) e das notas "Para a Fase 4" em `05-interface.md`.
- 2026-10-20 — Branches das fases 2 (`claude/fase2-modelos-3e5d58`) e 3
  (`claude/fase3-mockup-ui-32f66c`) mescladas na `main`.
- 2026-10-20 — Fase 4 iniciada (branch `claude/fase4-app`). Alex decidiu: processo único e
  recarregar o modelo na troca. Bloco 1: `core` ganhou ganho de saída (rampa, satura), pico da
  entrada e `tocando` (+2 testes; todos passam); `audio` manda avisos por canal e ignora o Xrun
  espúrio do 1º pacote; `app` ganhou o `Controlador` (troca sem corte) e comandos na CLI
  (l, f, b, g N, p). Medido: Leve→Forte ~0,26 s de bloqueio (DFN 0,17–0,19 s), antigo tocando
  até o novo chegar; 1 de 5 trocas teve 2 underruns (partida do DFN). Ver `03-audio.md`.
- 2026-10-20 — Fase 4, bloco 2: `mic-limpo` abre a janela Slint ligada ao `Controlador` (thread
  de controle + `invoke_from_event_loop`); CLI virou `mic-limpo-dev rodar`/`listar` (escolha do
  Alex); busca de dispositivo prefere o nome exato (+1 teste). Testado com cliques simulados:
  troca de mic, Leve/Forte, baixa latência (atraso do app ~93 → ~46 ms), troca que falha volta ao
  anterior. Medido: 24 MB / 5,4 MB privada no Leve, 48 / 18 MB no Forte, ~0,5–1 % de um núcleo
  com a entrada em silêncio; janela em ~0,2 s; fecha em ~30 ms. Ver `05-interface.md`.
- 2026-10-20 — Fase 4, bloco 3: ícone na bandeja com o `SystemTrayIcon` do Slint 1.18 (features
  `system-tray` + `unstable-winit-030`; `cargo tree` sem crate novo no Windows, `ksni` só no
  Linux). Clique abre o flyout junto da barra (cursor + área útil, cantos do DWM, fora da barra de
  tarefas), que fecha ao perder o foco; menu Abrir/Sair. Janela e flyout criados e destruídos sob
  demanda, com o estado no Rust; o timer do medidor só existe com um deles. Medido (release, Leve):
  só bandeja 24,0 MB / 4,5 MB privada e 0,31–0,47 % de um núcleo, com a thread da UI em 0 ciclos
  (janela: 24,8 / 5,4 MB, 40 Mciclos em 10 s); reabrir em 37–75 ms (debug). A medir: +3,4 MB de
  working set e +0,3–0,9 ponto de CPU depois de 10 abre/fecha. Ver `05-interface.md`.
- 2026-10-20 — Fase 4, bloco 3 (fim): 30 abre/fecha da janela sem vazamento — +3,5 MB de working
  set e ~+1 MB privada uma vez só (estabiliza), nenhuma janela oculta sobra, threads e handles
  estáveis; CPU por thread igual antes e depois (só os fluxos do cpal trabalham). Ver `05-interface.md`.
- 2026-10-20 — Atalho `mic-limpo` na área de trabalho apontando para o exe de release (fechar o
  app antes de compilar; ver `08-ambiente.md`).
- 2026-10-20 — Fase 4, bloco 4 (parte 1, pedido do Alex): a última configuração volta ao abrir.
  `%APPDATA%\mic-limpo\config.ini` em texto `chave = valor` (módulo `salvo`, sem dependência nova),
  gravado 0,5 s após cada mudança, ao fechar a janela e no Sair; dispositivo ausente volta ao
  padrão; janela fora da tela é ignorada. Testado de ponta a ponta em debug; +2 testes (14 passam).
- 2026-10-21 — Página **Teste** (pedido do Alex, opção "gravar e ouvir"): grava 5 s de original e
  limpo lado a lado (cópia no motor, ring buffer à parte) e toca na saída escolhida, alternando
  Original ↔ Limpo na mesma posição. Testado com cliques simulados e pelo Alex ("ficou bom");
  +5 testes (21 passam). Medido: +3,7 MB privada depois de gravar (realocação corrigida, não
  medido de novo); +1 thread após tocar (não verificado se acumula). Alex: Forte "às vezes
  corta"; cogita trocar por Personalizado. Ver `05-interface.md`.
- 2026-10-21 — Corte do Forte diagnosticado com a gravação do Alex: a libDF zera quadros abaixo de
  −70 dBFS (27 % do mic dele), comendo ~30 ms do fim das palavras; o limite de redução não age
  ali. Correção proposta, não feita. Ver `04-ia-ruido.md`.
- 2026-10-21 — Corte do Forte corrigido: dither só nos quadros abaixo de −70 dBFS antes da libDF.
  Com a gravação do Alex: quadros zerados 127 → 2; bordas de palavra > 10 dB 20 % → 4 %; resíduo
  no silêncio ≤ −85 dBFS; DFN ~0,59 → ~0,74 ms por quadro. +1 teste (17 no core).
- 2026-10-21 — Mic do Alex ajustado no `mmsys.cpl` (aperfeiçoamentos desligados, +20 dB, 48 kHz):
  voz −42 → −30 dBFS, gate sumiu (zeros 11 % → 0 %), sem saturação. Ver `08-ambiente.md`.
- 2026-10-21 — Alex reouviu o Forte na página Teste com a correção e o mic ajustado: "parece que
  corrigiu o problema".
- 2026-10-21 — Medidor de duas camadas (pedido do Alex): cinza = mic, cores = depois da IA (antes do
  volume); o cinza que sobra é o que a IA tirou. +1 teste (18 no core). Ver `05-interface.md`.
- 2026-10-21 — Alex aprovou o medidor de duas camadas ao vivo.
- 2026-10-21 — Cartão "CPU" virou "CPU do app": processo inteiro em % do PC (`GetProcessTimes`),
  como o Gerenciador de Tarefas. Conferido em release: Forte ~1,0–1,2 %, Leve < 0,1 %, batendo com o
  `TotalProcessorTime`. Ver `05-interface.md`.
- 2026-10-21 — Cancelamento virou chave + Leve | Forte | Personalizado (desabilitado) com "?" que
  explica cada um; a chave do flyout deixou de pausar o áudio todo. Config antiga continua lida
  (+1 teste). Conferido em release com cliques simulados; Alex conferiu o flyout ("ficou bom"). Ver `05-interface.md`.
- 2026-10-21 — Fase 4, bloco 4: **instância única** (Alex: Personalizado fica bloqueado por ora).
  Evento nomeado do Windows, sem crate novo: abrir o app de novo sinaliza a 1ª cópia, que abre ou
  restaura a janela, e sai em ~0,6 s (debug). Conferido: só bandeja → janela volta; minimizada →
  restaurada; 1 processo. Não verificado: vir para a frente pelo atalho. Ver `05-interface.md`.
- 2026-10-21 — Bug achado pelo Alex: minimizar + atalho duas vezes deixava a janela vazia (só o
  medidor). Causa no Slint 1.18 (renderizador de software no Windows; também pela barra, mais raro);
  contorno: redesenho completo forçado ao voltar de minimizada. Release: vazia 12/15 → 0/15.
- 2026-10-22 — Fase 4, bloco 4: **iniciar com o sistema** + "Só na bandeja" (plano aprovado pelo Alex).
  Valor `mic-limpo` em `HKCU\...\CurrentVersion\Run` (exe atual + `--bandeja`), módulo `partida`, sem
  crate novo; o registro é a fonte da verdade (desativado no Gerenciador de Tarefas = desligado) e o
  `config.ini` guarda só `so_bandeja`. Conferido com cliques simulados + `reg query` (liga, desliga,
  argumento, desativação) e `mic-limpo --bandeja` em release (só o ícone; abrir de novo traz a janela).
  +2 testes (24 passam). Pendente: reinício de verdade (Alex). Ver `05-interface.md`.
- 2026-10-23 — Mockup da direção B "vidro" (`docs/mockups/b-vidro.html`, estilo dos apps do Mac, igual
  no Windows e no Mac) aprovado pelo Alex. Implementação numa sessão própria: fundo sólido primeiro,
  desfoque real (`window-vibrancy`) depois, com CPU/RAM medidos.
- 2026-10-23 — Visual **vidro com fundo sólido** implementado (`telas.slint` reescrito): painel único sem
  barra lateral, botão redondo do cancelamento, onda ao vivo (pico de cada tick do medidor, 40 barras a
  30 Hz), volume grande com − / +, ladrilhos, lista agrupada (ComboBox invisível por cima), pílulas,
  rodapé com Teste/Configurações/Sobre e voltar; flyout no mesmo estilo. Tudo conferido no app de
  release com cliques simulados. Medido: onda ~+1,5 ponto de 1 núcleo (~0,13 % do PC) sobre o medidor,
  RAM igual (app 25,0 / 6,2 MB). Capturas `vidro-*` em `docs/mockups/capturas/`. +1 teste (25 passam).
- 2026-10-23 — Alex aprovou o visual vidro (capturas `vidro-*`). Segue o desfoque real numa sessão nova.
- 2026-10-23 — Desfoque no Windows testado (Mica pelo winit, sem crate novo, funcionou no app de release) e
  **descartado pelo Alex**: no Windows fica o fundo sólido; desfoque só no Mac (Fase 5). Código desfeito, nada
  medido. Achados em `05-interface.md` ("Desfoque: só no Mac"). Próximo: presets.
- 2026-10-30 — Nome escolhido pelo Alex: **VoiceRune** (código e docs ainda dizem `mic-limpo`; renomear é
  tarefa própria). Ícone escolhido entre 12 esboços: microfone rúnico lilás em hexágono laranja sobre roxo
  escuro. `crates/ui/ui/icone.svg` (janela e bandeja) trocado; `assets/icone/` com PNG 256/1024,
  `voicerune.ico` (16–256) e `voicerune.icns` (16–1024), gerados com resvg + Pillow fora do projeto.
  **Não visto no app** (janela/bandeja) nem embutido no `.exe`. No mesmo dia o Alex trocou pelo esboço 4:
  runa Wunjo dourada com ondas de voz, em hexágono, fundo `#2a0d0d` (centralizada); arquivos regerados.
- 2026-10-30 — **Renome para VoiceRune** feito: crates e binários `voicerune*`, título/cabeçalho/Sobre/dica
  da bandeja, evento de instância única. Config em `%APPDATA%\VoiceRune` lendo a antiga `mic-limpo` se a
  nova não existe (sem apagar a antiga); valor `VoiceRune` no `Run`, migrando o `mic-limpo` ao abrir.
  `target-dir` e pasta do repositório mantêm o nome antigo. Conferido no app de release: a config antiga
  voltou (captura `voicerune-config-migrada.png`). Migração do registro **não testada** de verdade (não
  havia valor antigo). +1 teste (25 passam). Atalho da área de trabalho virou `VoiceRune.lnk` → `releaseoicerune.exe`.
- 2026-10-30 — Ícone pequeno (janela e bandeja) **sem fundo**: só a runa e as ondas, traços grossos
  (`crates/ui/ui/icone.svg`); o com fundo virou `assets/icone/voicerune.svg` e segue nos `.ico`/`.icns`/PNG.
  Conferido na prévia (título e barra de tarefas); bandeja do release não vista (o app estava aberto).
- 2026-10-30 — **Ícone embutido no exe**: `voicerune-dev icone` gera o `.ico` (16–48 sem fundo, 64–256 com
  fundo) e o `build.rs` do app o embute (sem `rc.exe` nem crate). A barra de tarefas do release mostra a runa.
  `.icns` e PNG seguem gerados fora do projeto.
- 2026-11-01 — **Desfoque no Windows** (Alex pediu de volta): Mica na janela, Acrylic no flyout, véu translúcido
  no lugar do fundo sólido, só no Windows 11 22H2+, sem crate novo. Tema passado ao winit (sem isso o claro
  ficava sobre Mica escuro). Conferido no release (claro, escuro, lua ao vivo, flyout escuro); RAM e CPU iguais
  ao sólido (24,8 / 5,9 MB, 1,9–3,4 % de 1 núcleo); custo no `dwm.exe` não medido. Capturas `vidro-mica-*` e
  `vidro-acrylic-flyout.png`. Falta o Alex aprovar. Ver `05-interface.md`, "Desfoque no Windows".
- 2026-11-01 — Alex abriu e não viu diferença (o Mica só tinge com o papel de parede): janela passou para
  **Acrylic** (desfoca o que está atrás) e o véu afinou (`#faf7f426` / `#28201c40`). Conferido no release, claro e
  escuro legíveis (capturas `vidro-acrylic-claro/escuro.png`). Sem foco, o Windows apaga o vidro (cor lisa).
- 2026-11-01 — Alex viu o Acrylic e **desistiu** ("não combina com o Windows"): código de volta ao fundo sólido
  (`crates/` como no `55cf233`), release recompilado e conferido (sem desfoque do DWM). Capturas ficam como registro.
- 2026-11-07 — **Mac (M4):** repositório clonado em `~/dev/voicerune`, Rust 1.99.1 pelo rustup. `cargo build --workspace`
  passa sem mudar código (~63 s; 1 aviso de constante sem uso) e `cargo test --workspace` dá 25 ok + 1 ignorado,
  igual ao Windows. `target-dir` do `.cargo/config.toml` é caminho do Windows: no Mac usar `CARGO_TARGET_DIR`.
  Achado: a config não é salva no Mac (`%APPDATA%`). App não aberto lá ainda. Ver `08-ambiente.md`, macOS.
- 2026-11-07 — **Fase 5, bloco 1 (parte 1):** config no Mac em `~/Library/Application Support/VoiceRune/config.ini`
  (conferido: o app gravou lá); "CPU do app" por `getrusage` (`libc`, já na árvore); saída padrão "BlackHole" no
  Mac. Testes 25 ok; release sem avisos (1 min 41 s; binário 44 MB). App aberto pelo terminal: janela abre;
  ícone da runa aparece na barra de menu (`NSStatusItem` da Slint, conferido por captura); sem desfoque
  (bloco 3); ícone do Dock genérico (sem `.app`, bloco 4). Mic capta (`voicerune-dev gravar`: voz −42 dBFS,
  permissão concedida ao processo que abriu o app). Sem BlackHole o motor não abre (saída não encontrada),
  então o app não processa nada. Medido parado: `phys_footprint` 39 MB, RSS 113 MB.
- 2026-11-07 — **Fase 5, bloco 2 (parte 1):** BlackHole 2ch 0.7.1 instalado pelo Alex (+ `sudo killall coreaudiod`);
  app abre o motor (mic → IA → BlackHole) e a página Teste capta e toca normal (Alex). Latência por cliques:
  Leve ~57 ms, Forte ~76 ms (Windows: ~98 / ~115 com baixa latência), 0 underruns. CPU com janela no Forte:
  3,4 % do PC, ~23 % de 1 núcleo só na thread da janela (hipótese: renderizador de software em Retina). Ver
  `03-audio.md`, macOS. Falta: teste numa chamada de verdade (Discord/Meet com mic "BlackHole 2ch").
- 2026-11-07 — **Fase 5, bloco 3 (parte 1):** no Mac o renderizador de software não tem alfa (softbuffer opaco → sem
  vidro) e gasta ~40 % da thread da janela convertendo cor. Ligado `renderer-femtovg` só no Mac (GPU): janela
  15 % × 25 % de 1 núcleo (app 1,9 × 2,8 % do PC), memória com janela 111–116 × 38 MB, só bandeja igual (16 × 15 MB);
  binário +0,7 MB. Alex não viu diferença visual e aprovou. Ver `05-interface.md`, "Mac: renderizador FemtoVG".
- 2026-11-07 — **Fase 5, bloco 3 (parte 2):** vidro no Mac: janela transparente + Liquid Glass (`NSGlassEffectView`,
  Regular, sem véu) pelo `window-vibrancy` 0.8.1, posto na moldura da janela (na view do winit ficava por cima do
  OpenGL); barra de título transparente, conteúdo até o topo. Alex aprovou ("mesmo tom do calendário e do tempo").
  Thread da janela ~15 % e 111 MB, iguais a sem vidro; WindowServer 18–24 % de 1 núcleo com a janela aberta, com ou
  sem vidro (custo da onda, achado novo). Corrigida a sombra do botão de energia desligado. Ver `05-interface.md`,
  "Mac: vidro Liquid Glass".
- 2026-11-07 — **Fase 5, bloco 3 (parte 3):** flyout no Mac: ícone sem menu (com menu a Slint não repassa o clique),
  "Sair" no flyout; abre embaixo do ícone (mouse + área útil da tela), com Liquid Glass. Achados: `Focused(false)`
  inicial fechava o flyout; sem moldura o vidro não aparece (moldura escondida desde a criação, `Platform.os`);
  altura fixa + conteúdo até o topo oscila ±32 pt (folga de ±40 px só no Mac). Alex aprovou. Não testado com o
  mouse de verdade. Ver `05-interface.md`, "Mac: flyout da barra de menus".
- 2026-11-13 — **Mac: véu sobre o vidro.** Alex achou a janela transparente demais; `Cores.fundo` com vidro virou a
  cor sólida do tema a **65 %** (escolhido ao vivo entre 0–80 % com seletor temporário, já removido). CPU/RAM iguais
  ao sem véu (1 rodada). Não conferidos: tema claro e flyout com véu. Ver `05-interface.md`, "Mac: vidro Liquid Glass".
- 2026-11-13 — **Fase 5, blocos 1 e 2 concluídos:** Alex usou o app numa entrevista em vídeo pelo navegador (site da
  Ada), mic "BlackHole 2ch": "funcionou certinho". Relato, sem medição. Ver `03-audio.md`, macOS.
- 2026-11-13 — **Fase 5, bloco 3 concluído:** Alex conferiu flyout, janela e temas com o mouse. Bug achado por ele: "Do
  sistema" com o tema salvo forçado ficava cinza (texto claro sobre vidro escuro); corrigido lendo o tema do macOS
  (`AppleInterfaceStyle`) no Rust. Ver `05-interface.md`, "Mac: vidro Liquid Glass".
- 2026-11-26 — **Mac: teste no Google Meet** com o Forte (release de 2026-11-13): Alex achou "perfeito", sem falha de
  comunicação. Relato, sem medição. Ver `03-audio.md`, macOS.
- 2026-11-26 — **Fase 5, bloco 4 (parte 1):** `VoiceRune.app` montado por `scripts/empacotar-mac.sh` (Info.plist, `.icns`,
  texto do pedido do mic, assinatura ad hoc). O macOS pede o mic em nome do VoiceRune (Alex conferiu) e **pede de novo a
  cada build** (medido). Instância única no Mac: tratador do Apple Event "reabrir" + trava `flock`/`SIGUSR1`; conferido
  reabrindo o `.app` e rodando o binário pelo terminal (1 processo, janela aparece). 25 testes ok. Falta: iniciar com o
  sistema, clique no Dock. Ver `05-interface.md`, "Mac: `.app` e instância única".
- 2026-11-26 — **Fase 5, bloco 4 (parte 2):** iniciar com o sistema no Mac por LaunchAgent (`~/Library/LaunchAgents/io.github.alex-filipe.voicerune.plist`,
  `--bandeja` como no Windows); a chave aparece no Mac. Conferido por teste em pasta temporária (+2 testes, 27 passam; `plutil -lint`
  ok); não conferido pela tela nem num login. Deixado **desligado** (pedido do Alex). Ver `05-interface.md`, "Mac: `.app` e instância única".
- 2026-11-28 — Trabalho do Mac trazido para o Windows (fast-forward até `1ba0484`): `cargo build --workspace --release`
  passa sem avisos e os 27 testes passam no Windows. App não aberto pela tela nesta conferência.
- 2026-11-28 — **Fase 4, bloco 4: presets.** Alex escolheu: preset = cancelamento, modo, ganho, mic e saída; linha
  no Início (lista, +, renomear, excluir) e lista só de aplicar no flyout; seções `[preset Nome]` no `config.ini`.
  Marcado = o que bate com os ajustes (nada a mais salvo). Build e 33 testes (+6) ok no Windows (release);
  conferido na tela com config temporária (criar, aplicar, renomear, excluir, reabrir, flyout). Build do Mac não
  rodado (nada `cfg` novo). Visto uma vez: app com config nova abriu claro e gravou `tema = claro` sozinho (não
  investigado; ver `05-interface.md`, Configuração salva).
- 2026-11-28 — **Fase 4, bloco 5 (uso diário) concluído:** Alex usa o app no Windows há ~15 dias, "tá bom demais". Os presets
  são de hoje e ainda não entraram nesse uso. Falta só ele conferir os presets para fechar a Fase 4.
- 2026-11-29 — **Mac após os presets do Windows** (pull até `58f9b6b`): build release sem avisos, 33 testes ok (DFN em tempo real
  incluso), `.app` remontado e aberto: linha Preset com o preset certo marcado (config de teste, restaurada), motor limpando,
  instância única ok (reabrir o `.app` e binário pelo terminal → 1 processo). Clippy: 3 avisos antigos (`chunks_exact` em testes
  do `core` e em `ferramentas`). Cliques nos presets não conferidos no Mac. Ver `05-interface.md`, Presets.
- 2026-11-29 — Alex conferiu os presets ("tá ok"; relato, sem detalhe do que foi clicado) → **Fase 4 concluída.**
