# SPEC-024: Colaboração em tempo real (ADR-010)

**Status:** requirements:draft
**Área:** core
**Release:** R3
**Rigor:** anchored
**Tags:** contract, security
**ADRs:** ADR-009, ADR-010, ADR-014, ADR-017
**Depende de:** SPEC-021 (envelope, `server_seq`, reconciliação); SPEC-023 (permissões); SPEC-003 (operações); Spike da Fase 6 (concorrência raster, ADR-010)
**Requisitos globais:** RF-09.1, RF-09.2, RF-09.3, RF-09.4, RF-09.7, RF-09.8

---

## 1. Overview

Esta spec define a colaboração em tempo real: vários usuários no mesmo documento, com distribuição quase imediata das operações, presença, cursores e seleções, identificação de autores, recuperação após desconexões e resolução determinística de conflitos. Vetores e propriedades usam as regras da ADR-009; camadas raster usam bloqueio cooperativo por camada. A edição concorrente de traços na mesma camada raster só será considerada após o spike da Fase 6 (ADR-010).

## 2. Goals

- Permitir que várias pessoas editem o mesmo documento ao mesmo tempo, com latência baixa.
- Mostrar quem está presente e o que cada um faz.
- Garantir convergência e recuperação após quedas.
- Evitar conflitos raster por bloqueio cooperativo por camada.

## 3. Non-Goals

- Sem edição concorrente na mesma camada raster antes do spike da Fase 6.
- Sem voz, vídeo ou chat.
- Sem comentários: SPEC-025.
- Sem criptografia ponta a ponta.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Core (`sync-engine`) e backend (`collab`) | Canal WebSocket por documento | Desktop de referência e ambiente de homologação |

## 5. User Stories

### US-001 — Editar junto
**Como** designer, **quero** ver as alterações da minha equipe enquanto elas acontecem, **para** trabalhar juntos.
- **AC-001 [BEH]:** As operações de um participante aparecem para os demais em até 300 ms (mesma região).

### US-002 — Saber quem está onde
**Como** participante, **quero** ver cursores e seleções, **para** não editar a mesma coisa.
- **AC-002 [BEH]:** Cursores e seleções dos outros aparecem com nome e cor, e desaparecem ao sair.

### US-003 — Pintar sem atropelos
**Como** ilustradora, **quero** reservar uma camada raster, **para** pintar sem conflito.
- **AC-003 [BEH]:** Uma camada raster só aceita traços de quem detém o bloqueio.

## 6. Requisitos Funcionais

### FR-001 (Must) [CONF]
**Cobre:** RF-09.1, RF-09.3
O SISTEMA DEVE abrir um canal em tempo real (WebSocket) por documento, autenticado e autorizado, que distribui as operações aceitas aos participantes com o `server_seq` da SPEC-021.

### FR-002 (Must) [BEH]
**Cobre:** RF-09.2
O SISTEMA DEVE distribuir a presença e a posição do cursor dos participantes de forma efêmera: sem gravar no log de operações, em tiles ou no arquivo.

### FR-003 (Must) [BEH]
**Cobre:** RF-09.2
O SISTEMA DEVE exibir a seleção atual dos participantes (nós ou região), de forma efêmera e identificada por nome e cor.

### FR-004 (Must) [BEH]
**Cobre:** RF-09.4
O SISTEMA DEVE identificar o autor de cada alteração (usuário e dispositivo) e disponibilizá-lo à interface e ao histórico.

### FR-005 (Must) [BEH]
**Cobre:** RF-09.7
O SISTEMA DEVE recuperar a sessão após desconexão: reconectar com recuo exponencial, retomar do último `server_seq` e reaplicar sem perda nem duplicação.

### FR-006 (Must) [BEH]
**Cobre:** RF-09.8
O SISTEMA DEVE resolver conflitos de edição concorrente pelas regras da ADR-009: last-writer-wins por propriedade com desempate por dispositivo, ordem por índice fracionário, exclusão vence edição, movimento de nó que cria ciclo é rejeitado.

### FR-007 (Must) [BEH]
**Cobre:** RF-09.8
O SISTEMA DEVE oferecer bloqueio cooperativo por camada raster: o servidor concede o bloqueio a um participante por vez, com expiração por inatividade, e rejeita traços de quem não o detém.

### FR-008 (Should) [BEH]
**Cobre:** RF-09.1
O SISTEMA DEVERIA limitar o número de editores simultâneos por documento e degradar para leitura os excedentes, com aviso.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-09.3
A propagação de uma operação entre participantes na mesma região DEVE ter p95 ≤ 300 ms (hipótese).

### NFR-002 [BEH]
**Cobre:** RF-09.8
A suíte de convergência multi-cliente DEVE passar com 100% dos cenários, incluindo reconexões.

### NFR-003 [BEH]
**Cobre:** RF-09.2
Nenhuma mensagem de presença ou cursor DEVE aparecer no log de operações (verificado por teste).

## 8. Restrições

- O servidor só ordena, autoriza e distribui (P-05); o bloqueio usa identificadores opacos de nó.
- Presença e cursores são efêmeros e nunca persistem (ADR-009).
- Permissões do servidor valem durante a sessão (P-10).
- Operações imutáveis e idempotentes (P-03).
- Concorrência raster na mesma camada fica condicionada ao spike da Fase 6 (ADR-010).

## 9. Decisões de Produto

- **D-001:** No R3, raster usa bloqueio cooperativo por camada.
- **D-002:** Presença e cursores são efêmeros.
- **D-003:** Limite inicial de 8 editores simultâneos por documento (hipótese a validar).

## 10. Implementation FAQ

- **Q-001:** Quando o bloqueio de camada expira? **R:** Por inatividade (valor definido no design, hipótese de 60 s sem traços) ou ao liberar.
- **Q-002:** E se dois usuários editam a mesma propriedade ao mesmo tempo? **R:** Vale o HLC mais recente; empate por `device_id` (ADR-009).

## 11. Métricas de Sucesso

- p95 de propagação ≤ 300 ms.
- 100% de convergência nos cenários de teste.
- 0 mensagens efêmeras no log.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Latência alta entre regiões | Média | Médio | Região por workspace (SPEC-022) |
| Bloqueio preso por cliente caído | Média | Médio | Expiração por inatividade |
| Demanda por raster concorrente antes do spike | Média | Médio | Comunicar o limite; priorizar o spike da Fase 6 |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Dois editam o nome | Valores A e B | Vence o HLC maior |
| Queda de rede por 30 s | Reconexão | Retomada pelo último `server_seq` |
| Segunda pessoa tenta pintar camada bloqueada | Traço | Rejeitado; aviso de quem detém o bloqueio |
