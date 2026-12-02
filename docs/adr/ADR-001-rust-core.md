# ADR-001 — Rust como linguagem do core

**Status:** Aprovada
**Origem:** v1 (mantida)
**Data:** 2026-11-24
**Resolvida por:** Spike (a)
**Requisitos relacionados:** RNF-03 (multiplataforma), RNF-07 (manutenibilidade)

## 1. Contexto e problema

O motor gráfico precisa rodar em seis alvos (Windows, macOS, Linux, iOS, Android, web via WASM) com desempenho previsível, segurança de memória em código de manipulação de tiles e pincéis, e sem garbage collector que cause pausas durante a pintura.

## 2. Requisitos e restrições

- P-01: core independente de UI, backend e nuvem.
- Compilação para todas as plataformas-alvo, incluindo WebAssembly.
- FFI com Dart (Flutter) e JavaScript (web).
- Ecossistema de bibliotecas para geometria, GPU e serialização.

## 3. Alternativas consideradas

### Alternativa A — Rust
- Segurança de memória sem GC. Compilação nativa e WASM. Ecossistema wgpu, serde, SQLite.
- Desvantagem: curva de aprendizagem, menor pool de desenvolvedores.

### Alternativa B — C++
- Maduro, amplo ecossistema gráfico (Skia, Qt).
- Desvantagem: segurança de memória manual, tooling de build complexo, WASM menos ergonômico.

### Alternativa C — Kotlin Multiplatform
- Produtividade alta, interoperabilidade com JVM.
- Desvantagem: GC em hot paths gráficos, suporte a WASM e GPU menos maduro.

## 4. Decisão proposta

Rust como linguagem do core e de todos os engines (raster, vetor, scene, render, brush, history, file, sync).

## 5. Justificativas

- Zero-cost abstractions e ausência de GC em hot paths (pintura, composição, tiles).
- Target triplo: nativo, WASM e FFI com Dart e JS.
- wgpu e wgsl cobrem a abstração de GPU multiplataforma.
- Verificação de dependências do core no CI reforça P-01.

## 6. Consequências

### Positivas
- Um único core para todos os alvos.
- Segurança de memória verificada pelo compilador.
- Desempenho previsível sem pausas de GC.

### Negativas
- Curva de aprendizagem para desenvolvedores sem experiência em Rust.
- Tempo de compilação mais longo.
- Pool de desenvolvedores menor que C++ ou Java.

### Riscos residuais
- Bridges Rust↔Dart e Rust↔WASM podem adicionar overhead. Medido no spike (a) e (b).

## 7. Critérios de reavaliação

- Se o spike (a) mostrar que wgpu+WASM não atende ao frame time p95 ≤ 16,6 ms em R-A.
- Se a bridge para Dart inviabilizar a latência de caneta (spike b).
- Se o ecossistema de bibliotecas necessárias não estiver disponível ou mudar de licença.

## 8. Referências

- Spike (a): `spikes/spike-a-rust-wgpu/`
- wgpu: https://wgpu.rs/
- Rust: https://www.rust-lang.org/

## 9. Evidência e condições de aprovação (spike (a), 2026-12-02)

**Evidência:** [relatório do spike (a)](../../spikes/spike-a-rust-wgpu/report.md). O mesmo código Rust com wgpu 30 renderizou raster e executou compute shaders em DX12, em Vulkan, em Chrome e em Firefox (WebGPU). O frame time p95 de R-A (30 camadas de 4096×4096) fica em 17,2 a 25,8 ms na composição direta no desktop nativo (acima da meta de 16,6 ms) e em 2,6 a 11,6 ms com cache de composição de grupo (abaixo da meta).

**Condições de aprovação:**
1. O cache de composição de grupo e a atualização por região suja são requisitos de desempenho da SPEC-004, e não otimização opcional.
2. Repetir a medição em uma GPU dedicada e em macOS (Metal) durante a Fase 1, com timestamps de GPU; o resultado não bloqueia as specs, mas pode reabrir esta decisão.
3. A versão do wgpu fica fixada e atrás de uma camada fina (SPEC-004 TD-001): o esqueleto inicial do spike não compilou com o wgpu 30 por mudança de API, o que confirma o risco de quebras entre versões.
4. O spike ainda não teve revisão independente; a aprovação é dada por exceção formal (DEC-017) e esse fato fica registrado aqui.

Esta aprovação não cobre a ADR-013 (pipeline de cor e 16 bits), que continua Proposta.
