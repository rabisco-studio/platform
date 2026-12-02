# SPEC-026: iPadOS e Android; gestos multitouch

**Status:** requirements:draft
**Área:** clients
**Release:** R4
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-003, ADR-006, ADR-008
**Depende de:** SPEC-016 (interface desktop e ponte); SPEC-028 (layout responsivo); SPEC-002 (flush em segundo plano); SPEC-006 (pressão de memória); Spike (b) (Flutter e caneta)
**Requisitos globais:** RF-10.4, RNF-03.2

---

## 1. Overview

Esta spec leva o editor para iPadOS e tablets Android (Tier 2) e smartphones (Tier 3): empacotamento para as lojas, gestos multitouch, suporte a caneta, comportamento em segundo plano e limites de memória. O núcleo é o mesmo do desktop; só a casca de interface e as integrações de plataforma mudam.

## 2. Goals

- Entregar o editor em iPadOS e Android com a mesma base de código.
- Oferecer gestos multitouch que não conflitam com o desenho.
- Suportar canetas com pressão, inclinação e, quando houver, passagem (hover).
- Não perder trabalho ao ir para segundo plano ou sob pouca memória.

## 3. Non-Goals

- Sem versão web: SPEC-027.
- Sem layout responsivo em si: SPEC-028.
- Sem recursos exclusivos de plataforma além de caneta e compartilhamento no R4.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| iPadOS | Tier 2 | Tablet de referência (DEC-004, aberta) |
| Android (tablets) | Tier 2 | Tablet de referência (DEC-004, aberta) |
| iOS e Android (smartphones) | Tier 3 | A definir |

## 5. User Stories

### US-001 — Desenhar no tablet
**Como** ilustradora, **quero** pintar com a caneta e controlar a tela com os dedos, **para** trabalhar como no papel.
- **AC-001 [BEH]:** Pinça faz zoom, dois dedos movem a tela, toque de dois dedos desfaz; a palma da mão não deixa marcas.

### US-002 — Não perder o trabalho
**Como** usuária, **quero** que o app salve ao sair, **para** não perder nada.
- **AC-002 [BEH]:** Ao ir para segundo plano, o app conclui os commits pendentes antes de suspender.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RNF-03.2
O SISTEMA DEVE ser empacotado para iPadOS e Android (tablets) e, em melhor esforço, para smartphones, com builds assinados verdes no CI.

### FR-002 (Should) [BEH]
**Cobre:** RF-10.4
O SISTEMA DEVERIA suportar gestos multitouch: pinça para zoom, dois dedos para mover e girar, toque de dois dedos para desfazer e de três dedos para refazer.

### FR-003 (Must) [BEH]
**Cobre:** RNF-03.2
O SISTEMA DEVE rejeitar toques da palma da mão (palm rejection) durante o desenho com caneta.

### FR-004 (Must) [BEH]
**Cobre:** RNF-03.2
O SISTEMA DEVE entregar ao `input-engine` pressão, inclinação, rotação e, quando disponível, passagem (hover) da caneta, e tratar ações da caneta (toque duplo e botão) como atalhos.

### FR-005 (Must) [BEH]
**Cobre:** RNF-03.2
O SISTEMA DEVE concluir os commits pendentes ao ir para segundo plano (`flush_pending`, SPEC-002) e reduzir o orçamento de memória sob pressão (SPEC-006), sem perder dados.

### FR-006 (Should) [BEH]
**Cobre:** RNF-03.2
O SISTEMA DEVERIA integrar-se ao sistema de arquivos e ao compartilhamento da plataforma (seletor de documentos, folha de compartilhamento e importação por "abrir com").

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-03.2
A interface NÃO DEVE adicionar mais de 8 ms (p95) à latência da caneta no tablet de referência (meta do spike (b)).

### NFR-002 [PERF]
**Cobre:** RNF-03.2
R-A DEVE abrir e permitir pintura no tablet de referência dentro do orçamento de memória do tablet (SPEC-006), com remoção de tiles sob pressão.

## 8. Restrições

- Sem lógica de domínio na interface (conventions.md).
- Offline-first: nada depende de rede (P-02, ADR-008).
- Os dispositivos de referência dependem da DEC-004.
- Requisitos de lojas (assinatura, rótulos de privacidade) são tratados no empacotamento.

## 9. Decisões de Produto

- **D-001:** Tablets são Tier 2 e smartphones Tier 3 (product.md).
- **D-002:** Gestos de dedo nunca interrompem um traço de caneta em andamento.
- **D-003:** O limite de memória segue o orçamento por plataforma da SPEC-006.

## 10. Implementation FAQ

- **Q-001:** O app funciona em smartphones pequenos? **R:** Sim, em melhor esforço, com o layout adaptado da SPEC-028; a experiência completa é de tablets.
- **Q-002:** Como a caneta é detectada? **R:** Pelo tipo do ponteiro informado pelo sistema.

## 11. Métricas de Sucesso

- Latência adicional ≤ 8 ms p95 no tablet de referência.
- 0 perdas de trabalho nos testes de segundo plano.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Latência de caneta em Android varia por aparelho | Alta | Alto | Aparelhos de referência e matriz de compatibilidade (RNF-03.7) |
| Orçamento de memória do tablet insuficiente para R-A em 16 bits | Alta | Alto | Decisão de profundidade para tablets (ADR-013) e cache de grupo |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Toque de dois dedos | Dois dedos tocam rápido | Desfazer |
| Palma na tela | Caneta em uso e palma apoiada | Toques da palma ignorados |
| App em segundo plano | Usuária troca de app | Commits concluídos antes da suspensão |
