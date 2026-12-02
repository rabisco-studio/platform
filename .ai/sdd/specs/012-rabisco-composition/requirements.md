# SPEC-012: Composição híbrida: grupos, ordem, pranchetas, não destrutivo, vetor para raster

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** anchored
**Tags:** format
**ADRs:** ADR-006, ADR-009, ADR-013
**Depende de:** SPEC-001 (árvore e nós); SPEC-003 (operações e histórico); SPEC-004 (render fora da tela); SPEC-009 (camadas vetoriais); SPEC-006 (tiles compartilhados por hash)
**Requisitos globais:** RF-02.6, RF-05.2, RF-05.3, RF-05.6, RF-05.7, RF-05.8, RF-05.9

---

## 1. Overview

Esta spec define as operações de usuário que fazem raster e vetor conviverem em um mesmo documento: agrupar e desagrupar, reordenar, gerenciar várias pranchetas, ocultar, bloquear e duplicar elementos, manter transformações não destrutivas e converter vetor em raster de forma explícita. A estrutura (nós, ordem, pranchetas) já existe na SPEC-001; a composição visual, na SPEC-004; aqui estão os comandos, as regras e as operações do histórico.

## 2. Goals

- Organizar o documento com grupos, ordem e pranchetas.
- Duplicar elementos sem copiar pixels.
- Preservar a transformação como atributo do nó, sem reamostrar a cada edição.
- Converter vetor em raster por pedido explícito.

## 3. Non-Goals

- Sem os modos de mesclagem e o isolamento de grupo em si: SPEC-004.
- Sem efeitos de camada (sombra, brilho): fora do R1 (SPEC-001 Q-004).
- Sem vetorização de raster: SPEC-034 (R5).
- Sem exportação: SPEC-013.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop | Comandos por painel de camadas, atalhos e menus | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Organizar camadas
**Como** ilustradora, **quero** agrupar e reordenar camadas, **para** manter a composição organizada.
- **AC-001 [BEH]:** Agrupar nós cria um Group que os contém na mesma posição; desagrupar devolve os filhos ao pai.
- **AC-002 [BEH]:** Reordenar muda a ordem de composição imediatamente.

### US-002 — Trabalhar com várias pranchetas
**Como** designer, **quero** várias pranchetas no mesmo documento, **para** criar variações de uma peça.
- **AC-003 [BEH]:** Criar, renomear, redimensionar e remover pranchetas funciona sem afetar as demais.

### US-003 — Duplicar e proteger
**Como** artista, **quero** duplicar, ocultar e bloquear elementos, **para** experimentar sem risco.
- **AC-004 [BEH]:** Duplicar uma camada raster não copia pixels (os tiles são compartilhados por hash).
- **AC-005 [BEH]:** Elemento bloqueado não aceita edições.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-05.2
O SISTEMA DEVE agrupar nós selecionados em um Group, na posição do primeiro, e desagrupar um Group devolvendo os filhos ao pai, ambos como operações desfazíveis.

### FR-002 (Must) [BEH]
**Cobre:** RF-05.3
O SISTEMA DEVE reordenar nós (para frente, para trás, topo, base e por arrasto) usando índices fracionários, inclusive entre grupos e pranchetas.

### FR-003 (Must) [BEH]
**Cobre:** RF-05.8, RF-02.6
O SISTEMA DEVE criar, renomear, redimensionar, reposicionar, reordenar e remover pranchetas, e mover nós entre pranchetas.

### FR-004 (Must) [BEH]
**Cobre:** RF-05.9
O SISTEMA DEVE ocultar e bloquear nós; um nó bloqueado, ou com ancestral bloqueado, NÃO DEVE aceitar edições.

### FR-005 (Must) [BEH]
**Cobre:** RF-05.9
O SISTEMA DEVE duplicar nós e subárvores com novos `node_id`, compartilhando os tiles por hash em vez de copiá-los.

### FR-006 (Should) [BEH]
**Cobre:** RF-05.6
O SISTEMA DEVERIA manter a transformação de um nó como atributo (não destrutiva), reamostrando o conteúdo apenas quando o usuário pedir "aplicar transformação".

### FR-007 (Should) [BEH]
**Cobre:** RF-05.7
O SISTEMA DEVERIA converter, a pedido, uma camada ou um grupo vetorial em uma camada raster na resolução escolhida.

### FR-008 (Could) [BEH]
**Cobre:** RF-05.2
O SISTEMA PODE mesclar um nó raster com o de baixo e achatar um grupo em uma única camada raster.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-05.9
Duplicar uma camada raster de R-A (até 256 tiles) DEVE completar em ≤ 100 ms, sem copiar pixels (hipótese).

### NFR-002 [PERF]
**Cobre:** RF-05.2
Agrupar 100 nós DEVE completar e confirmar o commit em ≤ 100 ms (p95).

## 8. Restrições

- As operações usam o modelo de operações da SPEC-003; nenhuma alteração direta na árvore (P-03).
- Pranchetas são nós da árvore; não há campo novo no contrato além dos já definidos na SPEC-001.
- O render da conversão vetor para raster usa a SPEC-004 (sem segundo caminho de render).

## 9. Decisões de Produto

- **D-001:** Duplicar nunca copia pixels; o conteúdo é compartilhado até a primeira edição.
- **D-002:** A transformação é do nó; "aplicar" é uma operação separada e explícita.
- **D-003:** Mesclar e achatar são Could porque não estão no catálogo de requisitos Must.

## 10. Implementation FAQ

- **Q-001:** O que acontece com a ordem fracionária se as posições se esgotam? **R:** Rebalanceamento da lista de irmãos (SPEC-001 Q-002).
- **Q-002:** Um nó pode estar em mais de uma prancheta? **R:** Não; cada nó tem um único pai. Para repetir, duplica-se.

## 11. Métricas de Sucesso

- 100% das operações de composição são desfazíveis nos testes.
- 0 cópias de pixels ao duplicar uma camada.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Reordenação concorrente na sincronização | Média | Médio | Índices fracionários e regras da ADR-009 |
| Duplicação de subárvores grandes | Baixa | Médio | Operação composta e benchmark |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Agrupar | Selecionar 3 camadas | Group na posição da primeira; os 3 como filhos |
| Bloqueado | Editar camada bloqueada | Rejeitado com erro tipado |
| Duplicar | Camada raster com 256 tiles | Nova camada com os mesmos 256 hashes |
