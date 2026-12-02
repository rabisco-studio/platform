# SPEC-036: Painéis personalizáveis

**Status:** requirements:draft
**Área:** clients
**Release:** R4
**Rigor:** spec-first
**Tags:** 
**ADRs:** ADR-003, ADR-008
**Depende de:** SPEC-016 (painéis e atalhos padrão); SPEC-028 (biblioteca de layout); SPEC-018 (preferências sincronizadas)
**Requisitos globais:** RF-10.2, RNF-06.6

---

## 1. Overview

Esta spec define a personalização de painéis e de atalhos: acoplar, flutuar, redimensionar e ocultar painéis, salvar e alternar espaços de trabalho, e reatribuir atalhos de teclado com detecção de conflitos. As escolhas são preferências do usuário e podem ser sincronizadas entre dispositivos.

## 2. Goals

- Deixar o usuário organizar a interface do seu jeito.
- Salvar e trocar espaços de trabalho.
- Reatribuir atalhos sem conflitos silenciosos.

## 3. Non-Goals

- Sem scripts ou macros: plugins são da SPEC-029.
- Sem painéis de terceiros: SPEC-029.
- Sem alterar as funções disponíveis.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop e tablets | Acoplar e flutuar painéis (em tablets, gavetas) | Dispositivos de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Montar meu espaço
**Como** ilustradora, **quero** organizar painéis do meu jeito e salvar o arranjo, **para** trabalhar mais rápido.
- **AC-001 [BEH]:** O arranjo de painéis é restaurado ao reabrir e pode ser salvo com nome.

### US-002 — Mudar um atalho
**Como** designer, **quero** trocar um atalho, **para** usar o mesmo do meu outro programa.
- **AC-002 [BEH]:** Conflitos de atalho são mostrados antes de confirmar.

## 6. Requisitos Funcionais

### FR-001 (Could) [BEH]
**Cobre:** RF-10.2
O SISTEMA PODE permitir acoplar, flutuar, redimensionar, reordenar e ocultar painéis.

### FR-002 (Could) [BEH]
**Cobre:** RF-10.2
O SISTEMA PODE salvar, nomear, alternar e restaurar espaços de trabalho (arranjos de painéis).

### FR-003 (Could) [BEH]
**Cobre:** RNF-06.6
O SISTEMA PODE permitir reatribuir atalhos de teclado e detectar conflitos antes de confirmar.

### FR-004 (Could) [BEH]
**Cobre:** RNF-06.6
O SISTEMA PODE sincronizar layouts e atalhos entre dispositivos como preferências do usuário e permitir importar e exportar esses arranjos.

## 7. Requisitos Não Funcionais

### NFR-001 [BEH]
**Cobre:** RF-10.2
Restaurar o layout salvo DEVE reproduzir o arranjo exato em ≤ 200 ms.

## 8. Restrições

- Preferências sempre possuem valor padrão: redefinir é sempre possível.
- Sem lógica de domínio na interface.
- Personalização é "Could": só entra se sobrar capacidade no R4.

## 9. Decisões de Produto

- **D-001:** Layouts e atalhos são preferências do usuário.
- **D-002:** É sempre possível voltar ao padrão.

## 10. Implementation FAQ

- **Q-001:** Atalhos personalizados valem entre plataformas? **R:** Os atalhos são salvos por plataforma, porque Ctrl e Cmd diferem.

## 11. Métricas de Sucesso

- Layout restaurado idêntico em 100% dos testes.
- 0 conflitos de atalho silenciosos.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Layouts inválidos entre telas diferentes | Média | Baixo | Ajuste automático e opção de redefinir |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Dois atalhos iguais | Atribuir Ctrl+B a uma segunda ação | Aviso de conflito antes de confirmar |
