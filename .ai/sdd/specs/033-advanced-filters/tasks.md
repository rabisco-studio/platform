# SPEC-033: Filtros avançados — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-014 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003, T-004 |
| FR-003 | T-005 |
| FR-004 | T-003 |
| NFR-001 | T-004 |

## 3. Tarefas

### T-001 — Curvas e nitidez
**Requisito:** FR-001
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** SPEC-014 T-002
**Checklist:**
- [ ] Curvas composta e por canal
- [ ] Nitidez
**AC:** Os filtros coincidem com a referência dentro de 2/255.
**Arquivos:** `core/render-engine/src/filters/curves.rs`
**Verificação:** `cargo test -p render-engine`

### T-002 — Desfoques de movimento e radial, ruído e distorções
**Requisito:** FR-001
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Quatro famílias de filtros
- [ ] Borda entre tiles
**AC:** Os filtros não deixam emendas entre tiles.
**Arquivos:** `core/render-engine/src/filters/effects.rs`
**Verificação:** `cargo test -p render-engine`

### T-003 — Nó de camada de ajuste na árvore
**Requisito:** FR-002, FR-004
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** SPEC-001 T-001
**Checklist:**
- [ ] Change Request do tipo de nó
- [ ] `AdjustmentLayer` com parâmetros guardados
**AC:** O nó é criado, serializado e restaurado sem perda.
**Arquivos:** `core/scene-engine/src/adjustment.rs`
**Verificação:** `cargo test -p scene-engine`

### T-004 — Composição com camadas de ajuste
**Requisito:** FR-002, NFR-001
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** T-003, T-001, SPEC-004 T-011
**Checklist:**
- [ ] Aplicar o filtro ao resultado dos nós abaixo
- [ ] Cache de grupo
- [ ] Benchmark com 5 camadas
**AC:** A composição cumpre o frame time com 5 camadas de ajuste.
**Arquivos:** `core/render-engine/src/adjustment.rs`
**Verificação:** `cargo test -p render-engine`

### T-005 — Operações sobre camadas de ajuste
**Requisito:** FR-003
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-003, SPEC-012 T-001
**Checklist:**
- [ ] Editar, ocultar, reordenar, mascarar e remover
**AC:** Todas as operações são desfazíveis.
**Arquivos:** `core/document-engine/src/composition/adjustment.rs`
**Verificação:** `cargo test -p document-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003
T-004  (após T-003, T-001)
T-005  (após T-003)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Contrato da cena | T-003 | Change Request cedo |
| Custo de composição | T-004 | Cache e passes combinados |
