# SPEC-017: Mistura de cores básica (smudge)

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-015, ADR-013
**Depende de:** SPEC-005 (motor de traço e carimbo); SPEC-015 (espaço de trabalho e mesclagem); SPEC-004 (GpuContext)
**Requisitos globais:** RF-03.6

---

## 1. Overview

Esta spec define a mistura de cores básica: a ferramenta de borrar (smudge), que arrasta a cor existente ao longo do traço, e a mistura da cor do pincel com a do papel. A mistura úmida completa (tinta com difusão e pigmento) é da SPEC-032, no R5.

## 2. Goals

- Borrar cores de forma previsível, com pressão controlando a força.
- Misturar a cor do pincel com a do canvas no espaço de mesclagem do documento.
- Manter a latência da pintura.

## 3. Non-Goals

- Sem simulação de tinta úmida, difusão ou pigmentos: SPEC-032.
- Sem editor de pincéis: SPEC-032.
- Sem borrar camadas vetoriais.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop | Smudge com mouse ou caneta | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Borrar uma pintura
**Como** ilustradora, **quero** borrar transições entre cores, **para** suavizar a pintura.
- **AC-001 [BEH]:** O traço de smudge arrasta a cor inicial ao longo do caminho com a força definida.
- **AC-002 [BEH]:** A força varia com a pressão da caneta.

## 6. Requisitos Funcionais

### FR-001 (Should) [BEH]
**Cobre:** RF-03.6
O SISTEMA DEVERIA oferecer uma ferramenta de borrar que, a cada dab, mistura a cor sob o pincel com a cor acumulada que ele carrega, depositando o resultado.

### FR-002 (Should) [BEH]
**Cobre:** RF-03.6
O SISTEMA DEVERIA ponderar a força do borrado pela pressão e por um parâmetro de intensidade da definição do pincel.

### FR-003 (Should) [BEH]
**Cobre:** RF-03.6
O SISTEMA DEVERIA fazer a mistura no espaço declarado em `blend_space` do documento (P-08).

### FR-004 (Could) [BEH]
**Cobre:** RF-03.6
O SISTEMA PODE permitir amostrar a cor da camada ativa ou de todas as camadas visíveis.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-03.6
A latência de entrada até a tela do smudge DEVE ser p95 ≤ 30 ms, como a dos demais pincéis (RNF-01.3).

## 8. Restrições

- O smudge usa o mesmo carimbo em GPU da SPEC-005 e o mesmo contrato `brush.json`; um parâmetro novo no contrato exige Change Request.
- Entrada prevista nunca entra em tiles nem no log (P-09).

## 9. Decisões de Produto

- **D-001:** O smudge é um tipo de pincel, não uma ferramenta separada do motor.
- **D-002:** A mistura úmida fica para o R5.

## 10. Implementation FAQ

- **Q-001:** O smudge precisa de um campo novo em `brush.json`? **R:** Provavelmente os parâmetros de intensidade e de amostragem; se faltarem no contrato atual, abre-se uma Change Request na etapa de design.

## 11. Métricas de Sucesso

- Latência p95 ≤ 30 ms no benchmark.
- Golden images do smudge dentro da tolerância de 4/255 (com pincel).

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Leitura do canvas no shader aumenta o custo | Média | Médio | Buffer de cor carregada e leitura por dab, não por pixel |
| Parâmetros fora do contrato | Média | Baixo | Change Request no design |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Borrar vermelho sobre azul | Traço com força 0,5 | Transição suave roxa ao longo do traço |
| Pressão zero | Caneta sem pressão | Sem borrado |
