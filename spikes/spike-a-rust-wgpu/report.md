# Relatório do Spike (a) — Rust + wgpu em desktop e web

**Data:** 2026-12-02
**Autor:** maria-brito15 (execução e texto com o Claude Code; revisão da autora pendente)
**Revisor:** pendente (precisa ser pessoa diferente do autor)
**Status:** Rascunho
**Plano:** [README.md](README.md)

## 1. Resultado em uma linha
**APROVADO COM RESSALVAS:** o mesmo código Rust com wgpu 30 renderizou raster e executou compute shaders em DX12, em Vulkan, em Chrome e em Firefox (WebGPU); o frame time p95 de R-A **só cumpre a meta de 16,6 ms com cache de composição de grupo** (nativo: 2,6 a 11,6 ms em 8 bits), enquanto a composição ingênua de 30 camadas em tela cheia fica acima da meta no desktop nativo (17,2 a 25,8 ms) e o 16 bits não cabe na GPU integrada em Vulkan sem reduzir o número de camadas.

## 2. Ambiente
| Item | Valor |
|---|---|
| Dispositivo / GPU / SO | Notebook Intel Core i7-1355U, 15,7 GB de RAM, Windows 11 Home 10.0.26200; **única GPU real: Intel Iris Xe Graphics (integrada, memória compartilhada)**, vista pelo wgpu em Vulkan, DX12 e OpenGL; o "Microsoft Basic Render Driver" (software) foi ignorado |
| Versões | Rust 1.100.0 (MSVC), wgpu 30.0.2, wasm-bindgen 0.2.130, driver Intel 31.0.101.4953, Chrome 158.0.8127.91, Firefox 160, Node 24.15.0, puppeteer-core 25.19.0 |
| Commit do código do spike | Ver o commit deste relatório (branch `develop`) |
| Código | [harness/](harness/) (binário `spike-a` e biblioteca WASM) e [web/](web/) (executor dos navegadores); dados em [results/](results/) |
| Licenças das dependências | wgpu, bytemuck, pollster, futures-channel, serde e serde_json: MIT ou Apache-2.0; wasm-bindgen, web-sys e js-sys: MIT ou Apache-2.0; puppeteer-core: Apache-2.0. Nenhuma é copyleft (verificação por leitura dos `Cargo.toml`; a verificação automatizada de licenças do CI ainda não existe) |

## 3. Números medidos
| Critério (do plano) | Meta | Medido | Passou? |
|---|---|---|---|
| Frame time p95 em R-A (30 camadas de 4096×4096, viewport 1920×1080) | ≤ 16,6 ms | **Composição ingênua (30 desenhos em tela cheia):** Vulkan 8 bits 17,2 / 18,5 / 17,2 ms (3 execuções); DX12 8 bits 25,2 / 21,3 / 25,8 ms; Chrome (WebGPU) 8 bits 10,5 / 10,8 ms. **Com cache de grupo (1 textura em cache + 2 camadas vivas):** Vulkan 8 bits 2,6 a 3,3 ms; DX12 8 bits 6,1 a 11,6 ms; Chrome 5,9 ms | **Sem cache: não no nativo, sim no Chrome. Com cache: sim** |
| WebGPU funciona em Chrome e Firefox (versões atuais) | funciona | Chrome 158: render e compute executaram, inclusive R-A completo (30 × 4096², 8 e 16 bits). Firefox 160 (com janela): render e compute executaram, inclusive R-A de 8 bits; o tempo de quadro medido (~100 ms) é artefato da medição, ver seção 4 | **Sim** (funcionalidade); tempo no Firefox não medido |
| Compute shader executa sem erro em desktop e web | sem erro | Desktop (DX12 e Vulkan) e Chrome: preenchimento de camadas e stamping de 200 dabs por quadro sem erro; Firefox: preenchimento de camadas sem erro (cenário de dabs não executado) | **Sim** |

Tempos de quadro no desktop nativo (ms; 600 quadros por configuração, três execuções onde indicado; as execuções iniciais, feitas enquanto outras ferramentas usavam CPU, foram descartadas e refeitas):

| Configuração | Cenário | p50 | p95 | p99 |
|---|---|---|---|---|
| Vulkan, 8 bits, 1.920 MiB (3 execuções) | pan e zoom | 9,1 a 10,2 | 17,2 a 18,5 | 19,0 a 21,2 |
| | pan, zoom e 200 dabs | 9,6 a 11,3 | 17,3 a 19,0 | 20,5 a 26,2 |
| | cache de grupo + 2 camadas | 1,7 a 1,8 | 2,6 a 3,3 | 3,6 a 6,9 |
| Vulkan, 8 bits, com níveis de detalhe (mipmaps), 2.560 MiB | pan e zoom | 9,0 | 15,0 | 30,6 |
| DX12, 8 bits (3 execuções) | pan e zoom | 14,1 a 15,3 | 21,3 a 25,8 | 28,8 a 36,1 |
| | pan, zoom e dabs | 16,6 a 20,6 | 24,1 a 32,1 | 28,9 a 52,6 |
| | cache de grupo + 2 camadas | 3,4 a 4,7 | 6,1 a 11,6 | 7,9 a 24,4 |
| DX12, 8 bits, com mipmaps | pan e zoom | 13,7 | 25,1 | 63,6 |
| DX12, 16 bits (rgba16float), 3.840 MiB | pan e zoom | 23,9 | 41,1 | 45,5 |
| | cache de grupo + 2 camadas | 5,1 | 17,6 (8,4 em outra execução) | 55,0 |
| DX12, 16 bits, com mipmaps, 5.120 MiB | pan e zoom | 21,5 | 53,6 | 95,0 |
| Vulkan, 16 bits, **20** camadas, 2.560 MiB | pan e zoom | 14,4 | 25,6 | 26,5 |
| | cache de grupo + 2 camadas | 3,0 | 5,4 | 8,6 |
| Vulkan, 16 bits, **30** camadas, 3.840 MiB | — | falha: `wgpu error: Out of Memory` (duas vezes) | | |

**Custo de reconstruir o cache de grupo** (compor 28 camadas em resolução do documento): cerca de 50 ms em 8 bits (DX12: 49,6 ms; Vulkan: 46 a 51 ms), cerca de 98 ms em 16 bits no DX12 e cerca de 63 ms com 20 camadas em 16 bits no Vulkan (a primeira reconstrução custa mais: 68 a 506 ms, por aquecimento do pipeline).

Tempos no navegador (Chrome 158, WASM + WebGPU, mesma GPU, viewport 1920×1080, 300 quadros, 2 execuções em 8 bits e 1 em 16 bits):

| Formato | Cenário | p50 | p95 | p99 |
|---|---|---|---|---|
| 8 bits | pan e zoom | 6,9 a 7,0 | 10,5 a 10,8 | 11,5 a 11,8 |
| 8 bits | pan, zoom e dabs | 7,5 a 7,9 | 10,6 a 11,3 | 11,5 a 12,2 |
| 8 bits | cache de grupo + 2 camadas | 4,4 a 4,5 | 5,9 | 6,6 a 7,0 |
| 16 bits (rgba16float) | pan e zoom | 12,4 | 18,8 | 20,5 |
| 16 bits | cache de grupo + 2 camadas | 5,0 | 6,2 | 7,4 |

Tamanho do pacote WASM: 415 KB (sem `wasm-opt` e sem compressão).

**Método e amostras.**
- **O que foi medido:** por quadro, o tempo de relógio de parede desde a gravação das uniformes até o aviso de término do trabalho na GPU (`on_submitted_work_done`; no desktop, com `poll` bloqueante). Sem janela, sem sincronização vertical e sem timestamps de GPU.
- **Cena:** 30 texturas de 4096×4096 preenchidas por compute shader com cores semitransparentes, compostas por 30 desenhos de tela cheia (mesclagem normal, alfa pré-multiplicado) sobre um alvo 1920×1080, com pan e zoom animados (1× a 2,5×). Cada camada cobre o viewport inteiro (pior caso de preenchimento). **Cache de grupo:** as 28 primeiras camadas são pré-compostas uma vez em uma textura de 4096×4096 e, a cada quadro, desenham-se a textura em cache e as 2 camadas de cima. **Mipmaps:** cada camada recebe a cadeia completa de níveis de detalhe (+33% de memória).
- **Dabs:** 200 dabs sintéticos por quadro, escritos por compute shader em uma camada (só escrita; sem leitura e mistura).
- **Amostras:** 30 quadros de aquecimento descartados e 600 quadros medidos (nativo) ou 300 (web); três execuções nas configurações de 8 bits do nativo.

## 4. O que funcionou e o que não funcionou
**Funcionou**
- Um único código Rust (biblioteca e binário) compilou e executou em DX12, em Vulkan e, como WASM, em Chrome e Firefox, sem alterações de shader (WGSL).
- O cache de composição de grupo (desenho previsto na SPEC-004, FR-007) reduz o quadro de 17 a 26 ms para 2,6 a 11,6 ms em 8 bits.
- Níveis de detalhe (mipmaps) reduziram o p95 do Vulkan de 17 a 18 ms para 15 ms, sem efeito mensurável no DX12.

**Não funcionou / surpreendeu**
- **Sem cache, o nativo não atinge 16,6 ms em R-A** nesta GPU integrada (Vulkan: 17,2 a 18,5 ms; DX12: 21,3 a 25,8 ms).
- **O DX12 foi mais lento que o Vulkan** nesta GPU e neste driver.
- **16 bits:** dobra a memória; em Vulkan, 30 camadas (3.840 MiB) falham por falta de memória, e com 20 camadas o pan e zoom ingênuo fica em 25,6 ms; no DX12, 41 ms. Com cache de grupo, o 16 bits fica entre 5,4 e 17,6 ms.
- **O custo de reconstruir o cache (50 a 100 ms)** é maior que o orçamento de um quadro: editar uma camada coberta por um cache precisa de atualização por região suja, não de recomposição total.
- **O Chrome mediu menos tempo que o nativo para o mesmo cenário** (10,5 contra 17,2 ms, mesma GPU e mesmo tamanho de viewport), inclusive no 16 bits (18,8 ms no Chrome contra 41 ms no DX12 nativo). A causa não foi isolada. As duas medições usam mecanismos diferentes de espera e não foram validadas contra timestamps de GPU; a diferença pode ser, em parte, de método, e não da GPU.
- **Firefox:** o tempo medido deu cerca de 100 ms por quadro mesmo para uma cena minúscula (4 camadas de 1024²), o que indica que o aviso de término chega em um ritmo grosseiro; esses números foram descartados. O Firefox também só encontrou um adaptador de GPU com janela visível, não em modo sem janela.
- A cauda do tempo de quadro (máximos de dezenas a centenas de ms em várias execuções) não foi isolada.

## 5. Recomendação
1. **Manter o wgpu com WGSL como hipótese viável (ADR-001 e ADR-002)** e abrir a aprovação com a evidência desta seção, sem aprovar automaticamente: os critérios de WebGPU em Chrome e Firefox e de compute foram cumpridos; o de frame time só com cache de grupo.
2. **Tratar o cache de composição de grupo e a atualização por região suja como requisitos de desempenho** da SPEC-004 (FR-007 e NFR-004), não como otimização opcional. Acrescentar à SPEC-004 uma meta de reconstrução parcial do cache.
3. **Rever a DEC-018 e a CR-A (16 bits em todas as plataformas):** o 16 bits só atinge a meta com cache e com tiles residentes apenas na área visível, e não cabe em Vulkan em GPU integrada com 30 camadas cheias. Medir antes de aprovar a ADR-013, em uma GPU dedicada e no macOS (Metal).
4. **Repetir a medição com timestamps de GPU** para fechar a diferença entre o nativo e o Chrome, e em uma GPU dedicada, antes de usar os números como metas de produto.
5. **Liberar os spikes (b) e (e)**, que dependiam do (a): o harness e o executor de navegadores já funcionam.
6. **ADRs a atualizar após revisão:** ADR-001, ADR-002 (evidência) e ADR-013 (custo de 16 bits). Este spike **não altera o status de nenhuma ADR**.

## 6. Riscos novos e perguntas abertas
- **Risco novo:** a composição direta de muitas camadas em tela cheia não atinge 60 fps em GPU integrada; o produto depende de cache de grupo e de atualização por região suja (para o `risk-register`).
- **Risco novo:** memória de R-A em 16 bits excede a memória utilizável de uma GPU integrada em Vulkan (para o `risk-register`).
- **Risco novo:** diferença de comportamento entre backends (DX12 mais lento que Vulkan nesta GPU) e entre o nativo e o navegador, ainda não explicada.
- **Pergunta:** o perfil mínimo da DEC-004 deve ter GPU integrada como alvo de 60 fps em R-A completo, ou apenas com cache de grupo?
- **Limites deste spike (não superar na leitura dos números):**
  - Uma máquina, uma GPU integrada; sem GPU dedicada e sem macOS (Metal).
  - Cena sintética: sem pincéis reais, sem tiles, sem modos de mesclagem além do normal.
  - Latência de entrada (mouse e caneta) **não foi medida**; a meta de input do plano não foi avaliada.
  - Sem timestamps de GPU; a medição é de relógio de parede.
  - Sem `wasm-opt`, sem compressão do pacote e sem medir tempo até a interação (TTI) da web.
  - Firefox: só funcionalidade, sem tempos válidos.
  - No cenário de cache, o cache é reconstruído apenas no início; a atualização incremental não foi implementada.

## 7. Anexos
- Dados brutos: [results/](results/) (`ra-*` e `v2-*` são execuções iniciais, parte delas contaminada por outras ferramentas em execução; **valem** `v3-*` e `v4-*` do nativo e `web-*`; `*.err` registra as falhas de memória e `run*.log` os códigos de saída).
- Como reproduzir (a partir de `spikes/spike-a-rust-wgpu`, com Rust, Node e Chrome instalados e `CARGO_TARGET_DIR` fora do OneDrive): nativo, em `harness`, `cargo build --release` e `spike-a --list`, `spike-a --backend vulkan --format rgba8 --scenario all`; web, `web/build.sh`, depois em `web`, `npm install` e `node run.mjs chrome 30 4096 300 rgba8 all 0` (para o Firefox, `HEADED=1 node run.mjs firefox …`).
