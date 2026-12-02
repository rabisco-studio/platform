# SPEC-012: Composição híbrida: grupos, ordem, pranchetas, não destrutivo, vetor para raster — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-003 e SPEC-004 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003, T-004 |
| FR-004 | T-005 |
| FR-005 | T-006 |
| FR-006 | T-007 |
| FR-007 | T-008 |
| FR-008 | T-009 |
| NFR-001 | T-006 |
| NFR-002 | T-001 |

## 3. Tarefas

### T-001 — Agrupar e desagrupar
**Requisito:** FR-001, NFR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-003 T-009, SPEC-001 T-002
**Checklist:**
- [ ] Operações compostas de agrupar e desagrupar
- [ ] Benchmark de 100 nós
**AC:** Agrupar e desagrupar são desfazíveis; o benchmark cumpre ≤ 100 ms.
**Arquivos:** `core/document-engine/src/composition/group.rs`
**Verificação:** `cargo test -p document-engine`

### T-002 — Reordenar nós
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Frente, trás, topo, base e arrasto
- [ ] Índice fracionário e rebalanceamento
**AC:** A ordem resultante coincide com a esperada, inclusive entre grupos.
**Arquivos:** `core/document-engine/src/composition/order.rs`
**Verificação:** `cargo test -p document-engine`

### T-003 — Pranchetas: criar, renomear, redimensionar e remover
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Operações de prancheta
- [ ] Posição e tamanho
- [ ] Testes de isolamento entre pranchetas
**AC:** As operações em uma prancheta não afetam as outras.
**Arquivos:** `core/document-engine/src/artboard.rs`
**Verificação:** `cargo test -p document-engine`

### T-004 — Mover entre pranchetas e reordenar pranchetas
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002, T-003
**Checklist:**
- [ ] Mover nós entre pranchetas
- [ ] Reordenar pranchetas
**AC:** O nó movido mantém propriedades e fica no novo pai.
**Arquivos:** `core/document-engine/src/artboard.rs`
**Verificação:** `cargo test -p document-engine`

### T-005 — Ocultar e bloquear
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Verificar bloqueio, inclusive por ancestral
- [ ] Erro tipado para edição bloqueada
**AC:** Um nó bloqueado rejeita edições; ocultar não altera o conteúdo.
**Arquivos:** `core/document-engine/src/composition/lock.rs`
**Verificação:** `cargo test -p document-engine`

### T-006 — Duplicar com tiles compartilhados
**Requisito:** FR-005, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-006 T-002
**Checklist:**
- [ ] Novos `node_id` e mesmos `TileRef`
- [ ] Benchmark de 256 tiles
- [ ] Teste de cópia na escrita
**AC:** Nenhum pixel é copiado; a duplicação cumpre ≤ 100 ms.
**Arquivos:** `core/document-engine/src/composition/duplicate.rs`
**Verificação:** `cargo test -p document-engine`

### T-007 — Transformação não destrutiva e aplicar transformação
**Requisito:** FR-006
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001, SPEC-007 T-005
**Checklist:**
- [ ] Matriz do nó como fonte da verdade
- [ ] Operação "aplicar transformação" com reamostragem
**AC:** A transformação é preservada até ser aplicada; aplicar é desfazível.
**Arquivos:** `core/raster-engine/src/transform/apply.rs`
**Verificação:** `cargo test -p raster-engine`

### T-008 — Converter vetor em raster
**Requisito:** FR-007
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001, SPEC-004 T-002, SPEC-009 T-004
**Checklist:**
- [ ] Render fora da tela na resolução escolhida
- [ ] Gravar tiles de uma nova camada
**AC:** A camada raster resultante coincide com o render do vetor (≤ 2/255).
**Arquivos:** `core/document-engine/src/composition/rasterize.rs`
**Verificação:** `cargo test -p document-engine`

### T-009 — Mesclar para baixo e achatar grupo
**Requisito:** FR-008
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-008
**Checklist:**
- [ ] Composição fora da tela gravada como camada
- [ ] Operação desfazível
**AC:** O resultado coincide com a composição dos nós de origem.
**Arquivos:** `core/document-engine/src/composition/merge.rs`
**Verificação:** `cargo test -p document-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-002, T-003)
T-005  (após T-001)
T-006  (após T-001)
T-007  (após T-001)
T-008  (após T-001)
T-009  (após T-008)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Operações novas fora do contrato | T-001 | Change Request no design |
| Duplicação de subárvores grandes | T-006 | Benchmark e operação composta |
