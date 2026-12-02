# SPEC-004: Render de camadas raster e vetor no mesmo canvas (GpuContext, composição, blend modes)

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** anchored
**Tags:** perf
**ADRs:** ADR-002, ADR-013, ADR-006
**Depende de:** SPEC-001 (árvore de nós, tiles, modos de mesclagem); SPEC-015 (`DisplayTransform` e formato de pixel); Spike (a) (wgpu, frame time e formato intermediário)
**Requisitos globais:** RF-05.1, RF-05.4, RNF-01.1, RNF-01.2, RNF-01.4, RNF-01.7, RNF-03.4

---

## 1. Overview

Esta spec define o crate `render-engine`: o contexto de GPU (`GpuContext`), a composição das camadas raster e vetoriais da árvore em um único canvas, a aplicação dos 19 modos de mesclagem e o desenho incremental que mantém 60 fps em pan, zoom e pintura. É a base sobre a qual os pincéis (SPEC-005) executam os shaders de dabs e a interface desktop (SPEC-016) exibe o documento. Também fornece o render fora da tela, usado nos golden images, nas miniaturas e na exportação.

## 2. Goals

- Compor raster e vetor na ordem da árvore, com transformações, opacidade, grupos, máscaras e modos de mesclagem.
- Manter frame time p95 ≤ 16,6 ms em pan, zoom e pintura no documento de referência R-A, no desktop de referência.
- Redesenhar só o que mudou.
- Produzir o mesmo resultado em GPUs diferentes, dentro de 2/255 por canal.
- Entregar `GpuContext` e o scaffold do `render-engine` que a SPEC-005 consome.

## 3. Non-Goals

- Sem renderização na web (WebGPU, WebGL2): R4 (SPEC-027). O código evita APIs exclusivas de desktop quando possível.
- Sem tesselação de curvas: o `vector-engine` (SPEC-009) entrega uma lista de desenho pronta; esta spec só desenha triângulos com pintura.
- Sem cache de tiles e orçamento de memória: SPEC-006.
- Sem filtros e ajustes: SPEC-014.
- Sem efeitos (sombra, brilho) nem adjustment layers: fora do R1 (SPEC-001 Q-004).
- Sem a conversão de cor em si: SPEC-015.

## 4. Plataformas e dispositivos de referência

| Plataforma | Backend gráfico | Dispositivo de referência |
|-----------|-----------------|--------------------------|
| Windows | DX12 (principal), Vulkan | Desktop e notebook de referência (DEC-004, aberta) |
| macOS | Metal | Notebook de referência (DEC-004, aberta) |
| Linux (Tier 1, DEC-011) | Vulkan | Dispositivo de referência a definir (DEC-004, aberta) |
| Tablets, smartphones e web | Metal, Vulkan, WebGPU | Fora do R1 |

Documento de referência: **R-A** (4096×4096, 30 camadas RGBA8) e **R-B** (8192×8192, 10 camadas RGBA8).

## 5. User Stories

### US-001 — Ver o documento composto
**Como** artista, **quero** ver todas as camadas raster e vetoriais juntas, na ordem certa, **para** avaliar a composição.
- **AC-001 [VIS]:** Um documento com camadas raster e vetoriais intercaladas é exibido na ordem da árvore (golden image).
- **AC-002 [BEH]:** Camada oculta não aparece; opacidade e transformação do pai se aplicam aos filhos.

### US-002 — Mesclar camadas
**Como** artista, **quero** usar modos de mesclagem, **para** controlar a composição.
- **AC-003 [VIS]:** Cada um dos 19 modos produz o resultado da referência em CPU (SPEC-015 T-003) com diferença ≤ 2/255 por canal (golden images).
- **AC-004 [VIS]:** Grupo isolado e grupo `PassThrough` produzem resultados diferentes no mesmo conteúdo (golden images).

### US-003 — Navegar com fluidez
**Como** artista, **quero** dar pan e zoom sem engasgos, **para** trabalhar em detalhe.
- **AC-005 [PERF]:** Pan e zoom em R-A com frame time p95 ≤ 16,6 ms no desktop de referência.
- **AC-006 [BEH]:** No zoom afastado, o render usa níveis de detalhe e não carrega todos os tiles de resolução total.

### US-004 — Máscaras e recortes
**Como** ilustradora, **quero** que máscaras e recortes afetem a composição, **para** esconder partes sem apagar.
- **AC-007 [VIS]:** Camada com máscara raster e camada com clipping path vetorial aparecem recortadas (golden images).

### US-005 — Resultado idêntico fora da tela
**Como** engenheira de qualidade, **quero** renderizar sem janela, **para** gerar golden images e miniaturas.
- **AC-008 [BEH]:** O render fora da tela devolve pixels deterministas em uma mesma GPU (mesmo documento, mesmos bytes).

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RNF-01.4
O SISTEMA DEVE criar um `GpuContext` (instância, adaptador, dispositivo e fila) sobre wgpu, com seleção de backend por plataforma (Metal, Vulkan, DX12) e modo sem janela (headless).

### FR-002 (Must) [BEH]
**Cobre:** RF-05.1
O SISTEMA DEVE compor, em um único canvas, as camadas raster, vetoriais e imagens incorporadas da árvore na ordem de `order`, aplicando `visible`, `opacity` e `transform` herdada do pai (SPEC-001 FR-002).

### FR-003 (Must) [BEH]
**Cobre:** RF-05.4
O SISTEMA DEVE implementar na GPU os 19 modos de mesclagem do conjunto R1 (SPEC-001 D-003), no espaço declarado em `blend_space` (SPEC-015 FR-003).

### FR-004 (Must) [BEH]
**Cobre:** RF-05.1
O SISTEMA DEVE compor um grupo isoladamente (em alvo intermediário) quando seu modo for diferente de `PassThrough`, e compor os filhos diretamente sobre o fundo quando for `PassThrough` (SPEC-001 FR-008).

### FR-005 (Must) [BEH]
**Cobre:** RF-05.1
O SISTEMA DEVE aplicar máscaras raster e vetoriais e clipping paths a qualquer nó não-Document (SPEC-001 FR-007 e FR-010).

### FR-006 (Must) [BEH]
**Cobre:** RNF-01.1
O SISTEMA DEVE suportar pan, zoom e rotação da visão, selecionando apenas os tiles visíveis e usando níveis de detalhe (mipmaps de tile) quando o zoom reduzir o documento.

### FR-007 (Must) [BEH]
**Cobre:** RNF-01.7
O SISTEMA DEVE manter rastreamento de regiões sujas e redesenhar apenas as camadas, os grupos e as regiões que mudaram desde o último quadro, reaproveitando o resultado em cache dos demais. O cache de composição de grupo é requisito de desempenho: o spike (a) mediu que a composição direta de 30 camadas em tela cheia fica acima de 16,6 ms no desktop nativo em GPU integrada, e que reconstruir o cache inteiro custa cerca de 50 ms em 8 bits e 98 ms em 16 bits; por isso a atualização do cache DEVE ser por região suja.

### FR-008 (Must) [BEH]
**Cobre:** RF-05.1
O SISTEMA DEVE aplicar, no passe final, a transformação de exibição (SPEC-015 FR-006) do espaço de trabalho para o perfil do monitor.

### FR-009 (Must) [BEH]
**Cobre:** RF-05.1
O SISTEMA DEVE oferecer render fora da tela com leitura de volta dos pixels (documento inteiro, prancheta ou região), para golden images, miniaturas e exportação (SPEC-013).

### FR-010 (Should) [BEH]
**Cobre:** RNF-01.2
O SISTEMA DEVERIA adaptar o ritmo de quadros à taxa de atualização da tela (60 Hz ou superior), sem desenhar quadros desnecessários quando nada mudou.

### FR-011 (Should) [BEH]
**Cobre:** RNF-01.4
O SISTEMA DEVERIA recuperar-se da perda do dispositivo de GPU (device lost) recriando recursos a partir do estado do documento, sem perda de dados do usuário.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-01.1
Frame time p95 ≤ 16,6 ms em pan, zoom e pintura no documento R-A, no desktop de referência.

### NFR-002 [PERF]
**Cobre:** RNF-01.2
Em telas de 120 Hz ou superiores, frame time p95 ≤ 8,3 ms, onde o hardware permitir (tablet de referência, R4).

### NFR-003 [PERF]
**Cobre:** RNF-03.4
A mesma composição em duas GPUs diferentes DEVE diferir em no máximo 2/255 por canal (sem pincel) e 4/255 (com pincel).

### NFR-004 [PERF]
**Cobre:** RNF-01.7
O custo de um quadro com uma região suja pequena (um traço) DEVE ser proporcional à região suja, e não ao tamanho do documento: ≤ 25% do custo do quadro completo em R-A (hipótese; medir no spike (a)).

## 8. Restrições

- `render-engine` não depende de UI, backend ou nuvem (P-01); só dos crates listados em `docs/architecture/crates.toml`.
- Shaders em WGSL, versionados e testados (ADR-002).
- Entrada prevista (predição) pode ser desenhada em uma camada de sobreposição, mas nunca entra em tiles nem no log (P-09).
- A composição acontece no espaço declarado pelo documento (P-08).
- A decisão do wgpu é hipótese até a ADR-002 ser aprovada com o resultado do spike (a).

## 9. Decisões de Produto

- **D-001:** A composição lê tiles por uma interface `TileSource` (cache e memória são da SPEC-006), para o render não conhecer o disco nem o SQLite.
- **D-002:** O render recebe vetores como lista de desenho (triângulos e pintura) produzida pelo `vector-engine`; testes da SPEC-004 usam listas feitas à mão.
- **D-003:** Pincel e render dividem o mesmo `GpuContext` e a mesma fila (SPEC-005).
- **D-004:** Golden images: tolerância de 2/255 por canal, mesma da SPEC-001 AC-008, comparando contra a referência em CPU da SPEC-015.
- **D-005:** O cache de composição de grupo e a atualização por região suja são requisitos de desempenho, por evidência do spike (a) (ADR-001 e ADR-002).

## 10. Implementation FAQ

- **Q-001:** Qual o formato intermediário da composição em documentos de 16 bits? **R:** Respondida pelo PO em 2026-12-02: `Rgba16Float` na exibição (diferença imperceptível) e caminho de referência em CPU para a exportação exata de 16 bits. Como os tiles passam a ser 16 bits em todas as plataformas (SPEC-015 D-003), o formato vale para todos os documentos; a medição no spike (a) confirma o desempenho.
- **Q-002:** Onde fica o cache de composição por grupo? **R:** No `render-engine`, como textura intermediária; a invalidação vem do rastreamento de regiões sujas (FR-007).
- **Q-003:** O render deve funcionar sem GPU? **R:** Não no R1. O caminho em CPU existe só como referência de teste (SPEC-015 T-003), não como modo de exibição.
- **Q-004:** Como o render sabe que um tile mudou? **R:** Cada `TileRef` tem hash de conteúdo; mudança de hash invalida a região (SPEC-001 FR-005).

## 11. Métricas de Sucesso

- Frame time p95 ≤ 16,6 ms em R-A no desktop de referência, nos três cenários: pan, zoom e pintura.
- 0 diferenças acima de 2/255 entre as GPUs de teste no conjunto de golden images.
- 100% dos 19 modos de mesclagem cobertos por golden image.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| wgpu não atinge o frame time alvo | Média | Alto | Spike (a); plano B de render alternativo (ADR-002) |
| Diferenças entre GPUs nos modos não separáveis | Média | Médio | Tolerância declarada; referência em CPU; teste em duas GPUs |
| Memória de GPU esgotada com 30 camadas em 16 bits | Média | Alto | Cache de composição por grupo; 8 bits em tablets (ADR-013) |
| Perda de dispositivo de GPU em laptops | Baixa | Médio | FR-011: recriar recursos a partir do estado do documento |
| Desenvolvimento do wgpu quebra a API | Média | Médio | Versão fixada e camada fina sobre o wgpu |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Camada oculta | `visible = false` | Não desenhada; não custa tile |
| Overlay vermelho sobre azul | Dois nós raster, modo Overlay | Igual à referência em CPU (≤ 2/255) |
| Grupo com Multiply isolado | Grupo e filhos com modos próprios | Filhos compostos entre si primeiro; depois o grupo sobre o fundo |
| Grupo PassThrough | Mesmo conteúdo | Filhos compostos diretamente sobre o fundo |
| Traço pequeno em R-A | Região suja de 128×128 | Só a região é recomposta; custo ≤ 25% do quadro completo |
| Zoom 25% | Visão reduzida | Níveis de detalhe usados; não carrega todos os tiles em resolução total |
