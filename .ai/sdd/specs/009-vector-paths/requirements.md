# SPEC-009: Paths, Bézier, preenchimentos e transformação

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-006, ADR-013, ADR-002
**Depende de:** SPEC-001 (tipos vetoriais da árvore); SPEC-003 (operações); SPEC-004 (consome a `VectorDrawList`); SPEC-015 (cor dos preenchimentos)
**Requisitos globais:** RF-04.1, RF-04.2, RF-04.4, RF-04.5, RF-04.9

---

## 1. Overview

Esta spec define o motor vetorial básico: o modelo de caminhos com curvas de Bézier, a ferramenta Pen, a edição de pontos e alças, os preenchimentos sólidos e em gradiente e a transformação de objetos. O `vector-engine` também converte caminhos em malhas de triângulos (tesselação) para o render da SPEC-004. Formas geométricas e contornos ficam na SPEC-010; texto, na SPEC-011.

## 2. Goals

- Criar e editar caminhos vetoriais com precisão.
- Preencher com cor sólida ou gradiente no espaço de trabalho.
- Transformar objetos de forma desfazível.
- Entregar ao render uma lista de desenho estável e eficiente.

## 3. Non-Goals

- Sem formas prontas, contornos, tracejados e operações booleanas: SPEC-010.
- Sem texto: SPEC-011.
- Sem vetorização de raster: SPEC-034 (R5).
- Sem importação e exportação SVG: SPEC-013.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop | Pen com mouse e caneta; atalhos na SPEC-016 | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Desenhar curvas
**Como** designer, **quero** desenhar caminhos com curvas Bézier, **para** criar ilustrações precisas.
- **AC-001 [BEH]:** Clicar adiciona um ponto de canto; clicar e arrastar adiciona um ponto suave com alças.
- **AC-002 [BEH]:** Fechar o caminho gera um contorno fechado preenchível.

### US-002 — Editar pontos
**Como** designer, **quero** mover pontos e alças, **para** ajustar a forma.
- **AC-003 [BEH]:** Mover uma âncora ou alça atualiza a curva imediatamente; adicionar e excluir pontos preserva a forma.

### US-003 — Preencher e transformar
**Como** artista, **quero** preencher com gradiente e girar o objeto, **para** compor a ilustração.
- **AC-004 [VIS]:** Gradientes linear e radial aparecem como na referência (golden image).

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-04.1
O SISTEMA DEVE representar um caminho como uma sequência de segmentos (mover, linha, curva quadrática, curva cúbica, fechar), com um ou mais subcaminhos, e validá-lo ao criar ou editar.

### FR-002 (Must) [BEH]
**Cobre:** RF-04.2
O SISTEMA DEVE oferecer a ferramenta Pen: clique cria ponto de canto, arrastar cria ponto suave com alças simétricas, e fechar o caminho ao clicar no primeiro ponto.

### FR-003 (Must) [BEH]
**Cobre:** RF-04.4
O SISTEMA DEVE permitir selecionar e mover âncoras e alças, adicionar e excluir pontos e converter entre ponto de canto e suave.

### FR-004 (Must) [BEH]
**Cobre:** RF-04.5
O SISTEMA DEVE aplicar preenchimentos de cor sólida, gradiente linear e gradiente radial, com paradas de cor definidas no espaço de trabalho do documento.

### FR-005 (Must) [BEH]
**Cobre:** RF-04.9
O SISTEMA DEVE transformar objetos (mover, escalar, girar, inclinar e espelhar), em um ou vários objetos selecionados, como operações desfazíveis.

### FR-006 (Must) [BEH]
**Cobre:** RF-04.1
O SISTEMA DEVE converter caminhos e preenchimentos em uma `VectorDrawList` (triângulos e pintura) com tolerância de curva dependente do zoom, para o render da SPEC-004.

### FR-007 (Should) [BEH]
**Cobre:** RF-04.4
O SISTEMA DEVERIA selecionar objetos e pontos por clique e por retângulo de seleção, informando o que está sob o cursor.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-04.1
A tesselação de um objeto com 1.000 segmentos DEVE completar em ≤ 2 ms no desktop de referência (hipótese).

### NFR-002 [PERF]
**Cobre:** RF-04.4
Mover um ponto de um caminho com 1.000 segmentos DEVE atualizar a tela dentro do frame time alvo (p95 ≤ 16,6 ms).

## 8. Restrições

- `vector-engine` depende de `core-domain` e `scene-engine` (P-01).
- Bibliotecas de curvas e tesselação (kurbo, lyon) só entram após verificação de licença e de compilação para WASM e iOS (regras 1 a 3 do tech-stack).
- Toda alteração é uma operação do histórico (P-03).

## 9. Decisões de Produto

- **D-001:** O caminho guarda coordenadas em unidades do documento, em ponto flutuante de 32 bits.
- **D-002:** Os gradientes interpolam no espaço de mesclagem do documento (P-08).
- **D-003:** A biblioteca é escondida atrás de tipos próprios do `vector-engine`, para poder ser trocada.

## 10. Implementation FAQ

- **Q-001:** Há limite de pontos por caminho? **R:** Sem limite rígido; os orçamentos de desempenho valem até 1.000 segmentos por objeto.
- **Q-002:** Como fica o contrato da cena? **R:** O formato da forma `path` já existe na SPEC-001 FR-006; campos novos exigem Change Request.

## 11. Métricas de Sucesso

- 100% dos casos de edição de pontos preservam a forma esperada nos testes.
- Golden images de preenchimento dentro de 2/255.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Biblioteca de curvas ou tesselação inadequada (licença, WASM) | Média | Alto | Avaliar e isolar atrás de tipos próprios |
| Artefatos de tesselação em zoom alto | Média | Médio | Tolerância ligada ao zoom e testes golden |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Ponto suave | Clique e arraste | Âncora com alças simétricas |
| Fechar caminho | Clique no primeiro ponto | Subcaminho fechado |
| Gradiente radial | Duas paradas | Transição circular entre as cores |
