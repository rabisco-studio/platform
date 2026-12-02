# SPEC-033: Filtros avançados

**Status:** requirements:draft
**Área:** core
**Release:** R5
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-002, ADR-013, ADR-006
**Depende de:** SPEC-014 (estrutura de filtros); SPEC-004 (GPU); SPEC-007 (seleção); SPEC-001 (reserva de adjustment layers, FR-012)
**Requisitos globais:** RF-03.9

---

## 1. Overview

Esta spec amplia os filtros do R1 (SPEC-014): curvas, nitidez, desfoque de movimento e radial, ruído e granulação, distorções e deformações, e as camadas de ajuste não destrutivas, que aplicam um filtro aos nós abaixo sem alterar os pixels. As camadas de ajuste usam o tipo reservado na árvore (SPEC-001 FR-012); ativá-las exige Change Request no contrato da cena.

## 2. Goals

- Ampliar o conjunto de filtros com os mais usados por ilustradores.
- Permitir ajustes não destrutivos como camadas de ajuste.
- Manter prévia em tempo real.

## 3. Non-Goals

- Sem filtros por IA.
- Sem plugins de filtro: SPEC-029.
- Sem filtros em camadas vetoriais.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop (Windows, macOS; Linux melhor esforço) | Recurso do editor desktop | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Ajustar sem destruir
**Como** ilustradora, **quero** uma camada de curvas que eu possa editar depois, **para** ajustar a cor sem alterar a pintura.
- **AC-001 [BEH]:** A camada de ajuste afeta os nós abaixo e pode ser alterada, ocultada ou removida sem perda.

## 6. Requisitos Funcionais

### FR-001 (Could) [BEH]
**Cobre:** RF-03.9
O SISTEMA PODE oferecer curvas (composta e por canal), nitidez, desfoque de movimento e radial, ruído e granulação, e distorções básicas, todos com prévia e aplicação desfazível pela estrutura da SPEC-014.

### FR-002 (Could) [BEH]
**Cobre:** RF-03.9
O SISTEMA PODE oferecer camadas de ajuste não destrutivas, que aplicam um filtro aos nós abaixo (ou ao grupo) durante a composição, sem alterar os tiles.

### FR-003 (Could) [BEH]
**Cobre:** RF-03.9
O SISTEMA PODE permitir editar, ocultar, reordenar, mascarar e remover camadas de ajuste.

### FR-004 (Could) [BEH]
**Cobre:** RF-03.9
O SISTEMA PODE aplicar um filtro avançado como filtro inteligente editável (parâmetros preservados) em vez de destrutivo.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-03.9
A prévia e a composição com camadas de ajuste DEVEM manter frame time p95 ≤ 16,6 ms em R-A com até 5 camadas de ajuste.

## 8. Restrições

- O tipo de nó de ajuste exige Change Request em `contracts/document-format/scene.json` (SPEC-001 FR-012 reservou o espaço).
- Operações no espaço de mesclagem do documento (P-08).
- Referência em CPU para testes (SPEC-014).

## 9. Decisões de Produto

- **D-001:** Camadas de ajuste são nós da árvore, não efeitos embutidos.
- **D-002:** Filtros avançados seguem a estrutura da SPEC-014.

## 10. Implementation FAQ

- **Q-001:** Camada de ajuste afeta só o nó abaixo ou todos? **R:** Todos os nós abaixo dentro do mesmo grupo (ou da prancheta); o recorte ao nó imediato é opção do design.

## 11. Métricas de Sucesso

- Filtros avançados dentro de 2/255 da referência em CPU.
- Frame time dentro do alvo com 5 camadas de ajuste.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Custo de composição com ajustes | Média | Médio | Cache de grupo e passes combinados |
| Mudança de contrato da cena | Média | Médio | Change Request antes do formato v1.0.0 |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Curvas em camada de ajuste | Alterar a curva depois | Pintura intacta; composição muda |
| Ocultar o ajuste | Olho fechado | Composição volta ao original |
