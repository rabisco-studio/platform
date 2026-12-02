# SPEC-007: Seleção e transformação de regiões

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-006, ADR-009, ADR-013
**Depende de:** SPEC-001 (tiles e nós); SPEC-003 (operações compostas); SPEC-006 (cache de tiles); SPEC-005 (pincéis respeitam a seleção)
**Requisitos globais:** RF-03.7

---

## 1. Overview

Esta spec define a seleção de regiões e a transformação do conteúdo selecionado. A seleção é um estado de edição da sessão: uma máscara de cobertura de 8 bits que limita onde pincéis, filtros e transformações atuam. Mover, escalar e girar pixels selecionados é uma operação do histórico (SPEC-003). A seleção em si não entra na árvore, no formato `.rbsc` nem na sincronização.

## 2. Goals

- Selecionar regiões por retângulo, elipse, laço e cor, e combiná-las.
- Limitar pintura, apagamento e filtros à região selecionada.
- Mover, escalar e girar o conteúdo selecionado de forma desfazível.
- Manter a interação fluida em documentos de referência.

## 3. Non-Goals

- Sem persistir a seleção no arquivo: salvar como máscara de camada é da SPEC-008.
- Sem seleção por IA ou detecção de objetos.
- Sem seleção vetorial (seleção de nós vetoriais é da SPEC-009).
- Sem UI das ferramentas: SPEC-016.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop (Windows, macOS; Linux melhor esforço) | Seleção com mouse e caneta | Desktop e notebook de referência (DEC-004, aberta) |
| Tablets (R4) | Mesma lógica; gestos na SPEC-026 | Tablet de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Selecionar uma região
**Como** ilustradora, **quero** selecionar uma área, **para** editar só ela.
- **AC-001 [BEH]:** Uma seleção retangular, elíptica ou de laço limita a pintura à região (golden image).
- **AC-002 [BEH]:** Adicionar, subtrair e interseccionar seleções produz a região combinada esperada.

### US-002 — Transformar o conteúdo
**Como** artista, **quero** mover e girar o que selecionei, **para** reposicionar partes da pintura.
- **AC-003 [BEH]:** A transformação aparece em tempo real e só é gravada ao confirmar; desfazer restaura os tiles originais.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-03.7
O SISTEMA DEVE permitir criar seleções retangulares, elípticas e de laço (polígono livre) como máscara de cobertura de 8 bits, com suavização de borda (antialias).

### FR-002 (Must) [BEH]
**Cobre:** RF-03.7
O SISTEMA DEVE combinar seleções nos modos substituir, adicionar, subtrair e interseccionar.

### FR-003 (Must) [BEH]
**Cobre:** RF-03.7
O SISTEMA DEVE limitar pincéis, borracha e demais edições raster à região selecionada, ponderando o efeito pela cobertura.

### FR-004 (Must) [BEH]
**Cobre:** RF-03.7
O SISTEMA DEVE permitir mover, escalar e girar o conteúdo selecionado (seleção flutuante), com reamostragem de qualidade, e gravar o resultado como uma única operação desfazível.

### FR-005 (Should) [BEH]
**Cobre:** RF-03.7
O SISTEMA DEVERIA permitir selecionar por cor (varinha mágica) com tolerância e modo contíguo ou global, amostrando a camada ativa ou a composição.

### FR-006 (Should) [BEH]
**Cobre:** RF-03.7
O SISTEMA DEVERIA oferecer inverter, suavizar (feather), expandir e contrair a seleção.

### FR-007 (Should) [BEH]
**Cobre:** RF-03.7
O SISTEMA DEVERIA copiar, recortar, colar e excluir o conteúdo selecionado.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-03.7
A prévia da transformação de uma seleção em R-A DEVE manter frame time p95 ≤ 16,6 ms no desktop de referência.

### NFR-002 [PERF]
**Cobre:** RF-03.7
A confirmação de uma transformação sobre uma região de 2048×2048 DEVE completar em ≤ 500 ms (hipótese; confirmar após a DEC-004).

## 8. Restrições

- A seleção não é persistida, não está na árvore e não é sincronizada (P-03 não se aplica a estado transitório).
- A transformação gravada é operação do histórico e passa pelo commit atômico (P-02).
- `raster-engine` depende só de `core-domain`, `scene-engine` e `color-engine` (P-01).

## 9. Decisões de Produto

- **D-001:** A seleção é estado de sessão, não dado do documento.
- **D-002:** A seleção tem 8 bits de cobertura por pixel, independentemente da profundidade do documento.
- **D-003:** A seleção por IA fica fora do produto até decisão em contrário.

## 10. Implementation FAQ

- **Q-001:** A seleção sobrevive ao fechar o documento? **R:** Não; para guardar, o usuário salva como máscara (SPEC-008).
- **Q-002:** Como a seleção afeta camadas vetoriais? **R:** Não afeta; a seleção é raster. Vetores usam a seleção de nós (SPEC-009).
- **Q-003:** A seleção é desfazível? **R:** Criar e alterar a seleção não entra no histórico no R1; transformar o conteúdo, sim.

## 11. Métricas de Sucesso

- 100% dos casos de combinação de seleção passam nos testes.
- Transformação desfeita restaura hashes idênticos dos tiles.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Reamostragem lenta em regiões grandes | Média | Médio | Processar por tile em segundo plano; prévia em baixa resolução |
| Seleção grande consome memória | Média | Médio | Máscara esparsa por tiles; contabilizar no orçamento da SPEC-006 |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Adicionar | Retângulo A, depois elipse B no modo adicionar | Região é a união de A e B |
| Interseccionar | Retângulo A e laço B | Região é a interseção |
| Mover e desfazer | Mover 100 px e Undo | Tiles originais restaurados (hash igual) |
