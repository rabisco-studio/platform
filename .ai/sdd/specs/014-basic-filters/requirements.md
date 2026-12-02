# SPEC-014: Filtros e ajustes básicos

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-002, ADR-013
**Depende de:** SPEC-004 (GpuContext); SPEC-007 (seleção limita o filtro); SPEC-006 (tiles); SPEC-003 (operações); SPEC-015 (espaço de cor)
**Requisitos globais:** RF-03.9

---

## 1. Overview

Esta spec define os filtros e ajustes básicos do R1: brilho e contraste, matiz e saturação, níveis e desfoque gaussiano. Cada filtro tem prévia em tempo real na GPU e, ao confirmar, é aplicado à camada ativa (respeitando a seleção) como uma única operação desfazível. Filtros avançados e camadas de ajuste não destrutivas ficam para o R5 (SPEC-033).

## 2. Goals

- Aplicar os quatro ajustes com prévia em tempo real.
- Respeitar a seleção e a máscara.
- Operar corretamente nas bordas de tiles e nas duas profundidades de bits.

## 3. Non-Goals

- Sem camadas de ajuste não destrutivas: SPEC-033 e SPEC-001 FR-012.
- Sem curvas, desfoque de movimento, ruído e distorções: SPEC-033.
- Sem filtros em camadas vetoriais.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop | Diálogo de filtro com prévia | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Ajustar a imagem
**Como** ilustradora, **quero** ajustar brilho, contraste, matiz, saturação e níveis, **para** corrigir a pintura.
- **AC-001 [BEH]:** A prévia mostra o resultado em tempo real; confirmar aplica à camada ativa e desfazer restaura os tiles.

### US-002 — Desfocar uma região
**Como** artista, **quero** desfocar só uma região, **para** criar profundidade.
- **AC-002 [BEH]:** Com uma seleção ativa, o desfoque afeta só a região e sem emendas nas bordas de tiles.

## 6. Requisitos Funcionais

### FR-001 (Should) [BEH]
**Cobre:** RF-03.9
O SISTEMA DEVERIA oferecer uma estrutura de filtros com prévia em tempo real, aplicação à camada ativa respeitando a seleção, cancelamento e gravação como uma única operação desfazível.

### FR-002 (Should) [BEH]
**Cobre:** RF-03.9
O SISTEMA DEVERIA ajustar brilho e contraste.

### FR-003 (Should) [BEH]
**Cobre:** RF-03.9
O SISTEMA DEVERIA ajustar matiz, saturação e luminosidade.

### FR-004 (Should) [BEH]
**Cobre:** RF-03.9
O SISTEMA DEVERIA ajustar níveis (pontos de preto e branco de entrada, gama e saída), por canal ou composto.

### FR-005 (Should) [BEH]
**Cobre:** RF-03.9
O SISTEMA DEVERIA aplicar desfoque gaussiano com raio configurável, sem emendas nas bordas de tiles.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-03.9
A prévia de qualquer filtro em R-A DEVE manter frame time p95 ≤ 16,6 ms no desktop de referência.

### NFR-002 [PERF]
**Cobre:** RF-03.9
Confirmar um filtro sobre uma camada de 4096×4096 DEVE completar em ≤ 1 s, e o resultado da GPU diferir da referência em CPU em no máximo 2/255.

## 8. Restrições

- Filtros são destrutivos sobre a camada raster; a versão não destrutiva é do R5.
- A referência em CPU vive em `raster-engine`; a execução em GPU, em `render-engine` (P-01: o `raster-engine` não depende do render).
- Filtros operam no espaço de mesclagem do documento e na sua profundidade de bits (SPEC-015).

## 9. Decisões de Produto

- **D-001:** Os ajustes operam por pixel no espaço do documento.
- **D-002:** O desfoque usa borda de raio entre tiles para o resultado não depender da divisão em tiles.
- **D-003:** Camadas de ajuste ficam para o R5.

## 10. Implementation FAQ

- **Q-001:** Filtros afetam camadas bloqueadas? **R:** Não; camada bloqueada rejeita edições (SPEC-012 FR-004).
- **Q-002:** Qual o raio máximo do desfoque? **R:** 250 px no R1; acima disso, o desfoque é feito em resolução reduzida.

## 11. Métricas de Sucesso

- Resultado em GPU dentro de 2/255 da referência em CPU em 100% dos casos.
- 0 emendas visíveis entre tiles no desfoque (golden image).

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Desfoque grande é lento | Média | Médio | Resolução reduzida para raios grandes |
| Diferenças entre GPUs | Média | Médio | Tolerância de 2/255 e referência em CPU |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Brilho +20 | Camada de teste | Resultado igual à referência (≤ 2/255) |
| Desfoque com seleção | Raio 20 px em região | Só a região muda, sem emenda nas bordas de tiles |
