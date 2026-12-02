# ADR-002 — wgpu para renderização

**Status:** Aprovada
**Origem:** v1 (mantida)
**Data:** 2026-11-24
**Resolvida por:** Spike (a)
**Requisitos relacionados:** RNF-01 (desempenho)

## 1. Contexto e problema

O motor precisa de uma abstração de GPU que funcione em Metal (macOS/iOS), Vulkan (Windows/Linux/Android), DX12 (Windows) e WebGPU (web), sem manter backends separados.

## 2. Requisitos e restrições

- 60 fps sustentados em R-A (frame time p95 ≤ 16,6 ms).
- Suporte a WebGPU no navegador.
- Shaders em linguagem única (WGSL).

## 3. Alternativas consideradas

### Alternativa A — wgpu + WGSL
- Abstração Rust nativa sobre todos os backends. Mesmo código para nativo e web.
- Desvantagem: projeto em evolução rápida, possíveis breaking changes.

### Alternativa B — Skia (via skia-safe)
- Motor maduro e testado (usado pelo Flutter e Chrome).
- Desvantagem: binding Rust menos ergonômico, controle limitado sobre pipeline de shaders, build complexo.

### Alternativa C — Vulkan/Metal direto
- Controle total.
- Desvantagem: duplicação de código por backend, sem suporte direto a WebGPU.

## 4. Decisão proposta

wgpu como abstração de renderização, com shaders em WGSL.

## 5. Justificativas

Cobertura de todos os backends com um único código Rust. WGSL como linguagem de shader única. Integração natural com o ecossistema Rust.

## 6. Consequências

### Positivas
- Um pipeline de rendering para todas as plataformas.
- Shaders em WGSL versionados e testados.

### Negativas
- Dependência de um projeto em evolução.
- WebGPU ainda não é universal; fallback WebGL2 necessário.

## 7. Critérios de reavaliação

- Se wgpu não atingir o frame time alvo no spike (a).
- Se WebGPU não avançar em adoção de navegadores até o R4.

## 8. Referências

- wgpu: https://wgpu.rs/
- WebGPU: https://www.w3.org/TR/webgpu/

## 9. Evidência e condições de aprovação (spike (a), 2026-12-02)

**Evidência:** [relatório do spike (a)](../../spikes/spike-a-rust-wgpu/report.md). O mesmo código Rust com wgpu 30 renderizou raster e executou compute shaders em DX12, em Vulkan, em Chrome e em Firefox (WebGPU). O frame time p95 de R-A (30 camadas de 4096×4096) fica em 17,2 a 25,8 ms na composição direta no desktop nativo (acima da meta de 16,6 ms) e em 2,6 a 11,6 ms com cache de composição de grupo (abaixo da meta).

**Condições de aprovação:**
1. O cache de composição de grupo e a atualização por região suja são requisitos de desempenho da SPEC-004, e não otimização opcional.
2. Repetir a medição em uma GPU dedicada e em macOS (Metal) durante a Fase 1, com timestamps de GPU; o resultado não bloqueia as specs, mas pode reabrir esta decisão.
3. A versão do wgpu fica fixada e atrás de uma camada fina (SPEC-004 TD-001): o esqueleto inicial do spike não compilou com o wgpu 30 por mudança de API, o que confirma o risco de quebras entre versões.
4. O spike ainda não teve revisão independente; a aprovação é dada por exceção formal (DEC-017) e esse fato fica registrado aqui.

Esta aprovação não cobre a ADR-013 (pipeline de cor e 16 bits), que continua Proposta.
