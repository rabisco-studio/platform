# SPEC-010: Formas, contornos e operações booleanas

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-006, ADR-016
**Depende de:** SPEC-009 (caminhos, preenchimentos e tesselação); SPEC-003 (operações); SPEC-004 (render)
**Requisitos globais:** RF-04.3, RF-04.6, RF-04.7

---

## 1. Overview

Esta spec define as formas geométricas paramétricas (retângulo, retângulo arredondado, elipse, polígono, estrela e linha), os atributos de contorno (largura, pontas, junções, tracejados e padrões) e as operações booleanas entre formas. Formas guardam seus parâmetros até serem convertidas em caminho.

## 2. Goals

- Criar formas geométricas editáveis por parâmetros.
- Controlar o contorno com largura, pontas, junções e tracejado.
- Combinar formas com união, subtração, interseção e exclusão.

## 3. Non-Goals

- Sem edição de pontos: SPEC-009.
- Sem texto: SPEC-011.
- Sem booleanas entre camadas raster.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop | Criação por arrasto e por campos numéricos | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Desenhar formas
**Como** designer, **quero** criar retângulos, elipses e polígonos e ajustar seus parâmetros, **para** compor layouts.
- **AC-001 [BEH]:** Alterar o raio de canto de um retângulo atualiza a forma sem perder a precisão.

### US-002 — Combinar formas
**Como** designer, **quero** unir e subtrair formas, **para** criar silhuetas.
- **AC-002 [VIS]:** A união, a subtração e a interseção de duas formas coincidem com a referência (golden image).

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-04.3
O SISTEMA DEVE criar retângulos (com raio de canto), elipses, polígonos regulares, estrelas e linhas, guardando os parâmetros de cada forma.

### FR-002 (Must) [BEH]
**Cobre:** RF-04.3
O SISTEMA DEVE permitir editar os parâmetros de uma forma (dimensões, raios, número de lados) e convertê-la em caminho editável quando o usuário pedir.

### FR-003 (Should) [BEH]
**Cobre:** RF-04.6
O SISTEMA DEVERIA aplicar contornos com largura, cor ou gradiente, pontas (butt, round, square), junções (miter, round, bevel) e limite de esquina.

### FR-004 (Should) [BEH]
**Cobre:** RF-04.6
O SISTEMA DEVERIA suportar tracejados (padrão de traços e intervalos) e preenchimentos de padrão repetido.

### FR-005 (Should) [BEH]
**Cobre:** RF-04.7
O SISTEMA DEVERIA combinar duas ou mais formas por união, subtração, interseção e exclusão, gerando um caminho resultante.

### FR-006 (Should) [BEH]
**Cobre:** RF-04.7
O SISTEMA DEVERIA manter a operação booleana como resultado do caminho, informando erro quando o resultado for degenerado.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-04.7
Uma operação booleana entre duas formas de 500 segmentos cada DEVE completar em ≤ 50 ms no desktop de referência (hipótese).

## 8. Restrições

- A biblioteca de operações booleanas só entra após verificação de licença e de compilação para WASM e iOS.
- Formas e contornos usam o contrato `scene.json`; campos novos (raios, tracejados) exigem Change Request.

## 9. Decisões de Produto

- **D-001:** A forma paramétrica guarda os parâmetros e deriva o caminho; só vira caminho por pedido explícito.
- **D-002:** Booleanas sempre produzem um caminho novo; os operandos podem ser mantidos ou descartados pelo usuário.

## 10. Implementation FAQ

- **Q-001:** O raio de canto e o tracejado existem no contrato atual? **R:** A SPEC-001 FR-006 lista `rect`, `ellipse`, `polygon` e `path`; raios e tracejados são campos novos e exigem Change Request na etapa de design.
- **Q-002:** Estrela e linha viram o quê no arquivo? **R:** Polígono e caminho, respectivamente; a forma paramétrica extra só vive na sessão se o contrato não a expressar.

## 11. Métricas de Sucesso

- Golden images de formas e booleanas dentro de 2/255.
- 0 falhas de robustez em casos degenerados do corpus de testes.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Booleanas instáveis em casos degenerados (bordas coincidentes) | Alta | Médio | Corpus de casos degenerados e erro tipado |
| Campos novos no contrato | Média | Médio | Change Request antes da aprovação do formato |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| União | Dois círculos sobrepostos | Silhueta única |
| Subtração | Círculo menos retângulo | Círculo com corte |
| Tracejado | Traços de 8 e intervalos de 4 | Contorno tracejado |
