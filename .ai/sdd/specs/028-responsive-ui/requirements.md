# SPEC-028: Interface responsiva entre dispositivos

**Status:** requirements:draft
**Área:** clients
**Release:** R4
**Rigor:** spec-first
**Tags:** 
**ADRs:** ADR-003, ADR-004
**Depende de:** SPEC-016 (interface desktop); SPEC-004 (render)
**Requisitos globais:** RNF-06.1, RNF-03.5, RF-10.1

---

## 1. Overview

Esta spec define a interface responsiva entre dispositivos: pontos de quebra, painéis que viram gavetas e folhas inferiores, alvos de toque adequados, suporte a orientação e a janelas divididas, e alternância entre mouse, toque e caneta. Fornece o sistema de layout e os tokens de design compartilhados por desktop, tablet, smartphone e web.

## 2. Goals

- Adaptar o editor a telas de 4 a 32 polegadas sem perder funções.
- Compartilhar componentes e tokens de design entre as plataformas.
- Responder a rotação, janelas divididas e mudança do modo de entrada.

## 3. Non-Goals

- Sem personalização de painéis: SPEC-036.
- Sem acessibilidade completa e tradução: SPEC-037.
- Sem recursos de plataforma específicos: SPEC-026 e SPEC-027.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop, tablet, smartphone e web | Layouts por faixa de largura | Dispositivos de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Usar no celular e no desktop
**Como** estudante, **quero** o mesmo editor no celular e no laptop, **para** não aprender duas interfaces.
- **AC-001 [BEH]:** Em tela estreita, painéis viram gavetas ou folhas inferiores e nenhuma função some.

### US-002 — Usar com o dedo
**Como** usuária de tablet, **quero** controles grandes o bastante, **para** acertar com o dedo.
- **AC-002 [BEH]:** Controles interativos têm alvo mínimo de 44 pontos em modo de toque.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RNF-06.1
O SISTEMA DEVE definir pontos de quebra de largura (compacto, médio e expandido) e adaptar o layout a cada um sem perder funções.

### FR-002 (Must) [BEH]
**Cobre:** RNF-03.5
O SISTEMA DEVE apresentar painéis como colunas, gavetas ou folhas inferiores conforme o espaço, mantendo o canvas como prioridade.

### FR-003 (Must) [BEH]
**Cobre:** RNF-06.1
O SISTEMA DEVE usar alvos de toque de pelo menos 44 pontos em modo de toque e respeitar as áreas seguras do dispositivo.

### FR-004 (Must) [BEH]
**Cobre:** RF-10.1
O SISTEMA DEVE reagir a mudança de orientação, redimensionamento e janelas divididas sem perder o estado do documento nem a seleção.

### FR-005 (Should) [BEH]
**Cobre:** RF-10.1
O SISTEMA DEVERIA alternar entre modos de entrada (mouse, toque e caneta), mostrando indicadores de passagem (hover) apenas quando houver ponteiro com hover.

### FR-006 (Must) [BEH]
**Cobre:** RNF-03.5
O SISTEMA DEVE compartilhar componentes e tokens de design entre as plataformas, para manter a consistência visual.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-06.1
A mudança de layout (rotação ou redimensionamento) DEVE completar em ≤ 100 ms (p95).

## 8. Restrições

- Sem lógica de domínio na interface (conventions.md).
- O canvas tem prioridade de espaço sobre os painéis.
- Os dispositivos de referência dependem da DEC-004.

## 9. Decisões de Produto

- **D-001:** Três faixas de largura: compacto, médio e expandido.
- **D-002:** O modo de toque usa alvos de 44 pontos.
- **D-003:** Biblioteca de componentes única para as plataformas Flutter; a web seguirá a decisão do spike (e).

## 10. Implementation FAQ

- **Q-001:** Os pontos de quebra são os mesmos na web? **R:** Sim, em valores iguais; a implementação segue a escolha de UI da web (SPEC-027 Q-001).

## 11. Métricas de Sucesso

- Nenhuma função inacessível em qualquer faixa de largura.
- Troca de layout ≤ 100 ms.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Divergência entre Flutter e web | Média | Médio | Tokens compartilhados e testes visuais |
| Telas muito pequenas | Média | Médio | Melhor esforço em smartphones |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Largura compacta | 360 pontos | Painéis como folhas inferiores |
| Rotação | Tablet gira | Layout recalculado; estado mantido |
