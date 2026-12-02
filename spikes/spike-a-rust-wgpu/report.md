# Relatório do Spike (a) — Rust + wgpu em desktop (parte web não executada)

**Data:** 2026-12-02
**Autor:** maria-brito15 (execução e texto com o Claude Code; revisão da autora pendente)
**Revisor:** pendente (precisa ser pessoa diferente do autor)
**Status:** Rascunho
**Plano:** [README.md](README.md)

## 1. Resultado em uma linha
**INCONCLUSIVO, com o critério principal não atingido nesta máquina:** em um notebook com GPU integrada, a composição ingênua de 30 camadas de 4096×4096 ficou com frame time p95 de 18,4 ms no melhor caso (Vulkan, 8 bits), acima da meta de 16,6 ms; com 16 bits a composição ficou em 43,8 ms (DX12) e o Vulkan falhou por falta de memória. A parte web (WebGPU em Chrome e Firefox) não foi executada.

## 2. Ambiente
| Item | Valor |
|---|---|
| Dispositivo / GPU / SO | Notebook Intel Core i7-1355U, 15,7 GB de RAM, Windows 11 Home 10.0.26200; **única GPU real: Intel Iris Xe Graphics (integrada, memória compartilhada)**, vista pelo wgpu em Vulkan, DX12 e OpenGL; o "Microsoft Basic Render Driver" (software) foi ignorado |
| Versões | Rust 1.100.0 (MSVC), wgpu 30.0.2, driver Intel 31.0.101.4953 |
| Commit do código do spike | Ver o commit deste relatório (branch `develop`) |
| Código | [harness/](harness/) (`spike-a`); dados em [results/](results/) |

## 3. Números medidos
| Critério (do plano) | Meta | Medido | Passou? |
|---|---|---|---|
| Frame time p95 em R-A no desktop de referência | ≤ 16,6 ms | Vulkan 8 bits: **18,4 ms** (pan e zoom) e 19,4 ms (com 200 dabs por quadro); DX12 8 bits: 23,2 ms e 49,5 ms; DX12 16 bits (rgba16float): 43,8 ms e 43,7 ms; **Vulkan 16 bits: falha "Out of Memory"** | **Não** (melhor caso 10% acima da meta) |
| WebGPU funciona em Chrome e Firefox (versões atuais) | funciona | **Não executado** | Pendente |
| Compute shader executa sem erro em desktop e web | sem erro | Desktop: o preenchimento das camadas e o stamping de 200 dabs por quadro executaram sem erro em DX12 e Vulkan; web: não executado | Desktop sim; web pendente |

Detalhe dos tempos de quadro (ms, 600 quadros por configuração, R-A = 30 camadas de 4096×4096, viewport de 1920×1080):

| Backend e formato | Cenário | Média | p50 | p95 | p99 | Máximo |
|---|---|---|---|---|---|---|
| Vulkan, rgba8 (1.920 MiB) | pan e zoom | 9,6 | 7,1 | 18,4 | 28,1 | 67,7 |
| Vulkan, rgba8 | pan, zoom e 200 dabs | 10,5 | 7,9 | 19,4 | 28,2 | 126,5 |
| DX12, rgba8 | pan e zoom | 14,5 | 13,1 | 23,2 | 39,5 | 151,8 |
| DX12, rgba8 | pan, zoom e 200 dabs | 20,9 | 16,5 | 49,5 | 156,1 | 287,8 |
| DX12, rgba16float (3.840 MiB) | pan e zoom | 24,8 | 20,7 | 43,8 | 54,8 | 256,3 |
| DX12, rgba16float | pan, zoom e 200 dabs | 26,7 | 23,4 | 43,7 | 56,5 | 155,1 |
| Vulkan, rgba16float (3.840 MiB) | — | falha: `wgpu error: Out of Memory` | | | | |

**Método e amostras.**
- **O que foi medido:** por quadro, o tempo de relógio de parede desde a gravação das uniformes até o fim da execução na GPU (`submit` seguido de `poll` com espera). Inclui o custo de CPU de montar os comandos. Sem janela e sem sincronização vertical.
- **Cena:** 30 texturas de 4096×4096, preenchidas por compute shader com cores semitransparentes, compostas em 30 desenhos de tela cheia (um por camada, mesclagem normal com alfa pré-multiplicado) sobre um alvo de 1920×1080, com pan e zoom animados (zoom de 1× a 2,5×). Cada camada cobre o viewport inteiro, o que é o pior caso para o preenchimento de pixels.
- **Cenário com dabs:** além do desenho, 200 dabs sintéticos por quadro gravados em uma camada por um segundo compute shader (apenas escrita; sem leitura e mistura com o destino).
- **Amostras:** 30 quadros de aquecimento descartados e 600 quadros medidos por configuração, **uma única execução por configuração**.

## 4. O que funcionou e o que não funcionou
**Funcionou**
- O mesmo código Rust com wgpu 30 criou o dispositivo, compilou os shaders WGSL (render e compute) e executou em DX12 e em Vulkan sem alteração.
- O compute shader de preenchimento (30 × 4096² pixels) e o de stamping de dabs executaram sem erro.
- Em Vulkan com 8 bits, a mediana de 7,1 ms e a média de 9,6 ms ficaram dentro do orçamento de 16,6 ms; a cauda (p95 e p99) é que passou.

**Não funcionou / surpreendeu**
- **O p95 ficou acima da meta em todos os casos de R-A completo.** O melhor (Vulkan, 8 bits) ficou em 18,4 ms.
- **DX12 foi mais lento que Vulkan** nesta GPU e driver (p95 de 23,2 contra 18,4 ms com 8 bits), e teve caudas piores no cenário com dabs.
- **16 bits (rgba16float) dobra a memória e o custo:** 3.840 MiB de camadas, 43,8 ms no DX12 e falha de alocação no Vulkan. Isso é relevante para a decisão de 16 bits em todas as plataformas (DEC-018, CR-A).
- A cauda do tempo de quadro (máximos de 68 a 288 ms) pode ter causa externa ao wgpu (outros processos, memória compartilhada, energia); não foi isolada.

## 5. Recomendação
1. **Não aprovar ADR-001 nem ADR-002 com base neste relatório.** O resultado é inconclusivo: falta a parte web, o hardware de referência (perfil mínimo da DEC-004) e a repetição das medidas.
2. **Antes de concluir sobre o frame time**, medir o cenário que o design real usa (SPEC-004 e SPEC-006): composição por tiles visíveis, descarte de tiles fora da tela e cache de composição por grupo. A composição ingênua de 30 camadas em tela cheia é um limite pessimista, não o desenho do produto.
3. **Repetir em pelo menos uma GPU dedicada** e em macOS (Metal), com várias execuções por configuração, para separar o efeito da GPU integrada.
4. **Reavaliar o custo de memória do 16 bits** (DEC-018 e CR-A): em GPU integrada, 3.840 MiB de camadas já falha por memória em Vulkan. A opção de manter 16 bits em todas as plataformas depende de tiles residentes somente na área visível e de remoção agressiva (SPEC-006).
5. **Executar a parte web** (WASM e WebGPU em Chrome e Firefox) e medir latência de entrada, o que depende deste harness compilar para `wasm32` (a base `cdylib` já existe).
6. **ADRs a atualizar após as próximas rodadas:** ADR-001, ADR-002 e ADR-013. Este spike **não altera o status de nenhuma ADR**.

## 6. Riscos novos e perguntas abertas
- **Risco novo:** frame time de 60 fps em R-A pode não ser atingível em GPU integrada com composição de 30 camadas em tela cheia; mitigação em estudo (tiles visíveis, cache de grupo).
- **Risco novo:** memória de R-A em 16 bits excede a memória utilizável de uma GPU integrada em Vulkan (para o `risk-register`).
- **Pergunta:** o perfil mínimo da DEC-004 deve incluir GPU integrada como alvo de 60 fps em R-A, ou apenas como alvo degradado?
- **Limites deste spike (não superar na leitura dos números):**
  - Uma máquina, uma GPU integrada, uma execução por configuração; sem GPU dedicada e sem macOS.
  - Cenário sintético; sem pincéis reais, sem tiles, sem modos de mesclagem além do normal.
  - Latência de entrada, WebGPU e WASM não medidos.
  - Medição de relógio de parede com `poll` bloqueante, sem timestamps de GPU.

## 7. Anexos
- Dados brutos: [results/](results/) (`ra-<backend>-<formato>.json`, `.err` e `run.log`).
- Como reproduzir (a partir de `spikes/spike-a-rust-wgpu/harness`, com Rust instalado e `CARGO_TARGET_DIR` fora do OneDrive): `cargo build --release`; depois `spike-a --list` e `spike-a --backend vulkan --format rgba8 --layers 30 --size 4096 --frames 600`.
