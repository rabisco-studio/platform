# SPEC-014: Filtros e ajustes básicos — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-004 e SPEC-007 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| FR-005 | T-005 |
| NFR-001 | T-002 |
| NFR-002 | T-005 |

## 3. Tarefas

### T-001 — Estrutura de filtros e referência em CPU
**Requisito:** FR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** SPEC-004 T-001, SPEC-007 T-001
**Checklist:**
- [ ] Interface `Filter` e parâmetros
- [ ] Referência em CPU
- [ ] Aplicação por tile respeitando a seleção
**AC:** A estrutura aplica um filtro de teste por tile e respeita a seleção.
**Arquivos:** `core/raster-engine/src/filters/mod.rs`
**Verificação:** `cargo test -p raster-engine`

### T-002 — Prévia e aplicação em GPU
**Requisito:** FR-001, NFR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001, SPEC-004 T-011
**Checklist:**
- [ ] Prévia na região visível
- [ ] Aplicar como `CommitBatch` e operação desfazível
- [ ] Cancelar sem alterar tiles
**AC:** Prévia no frame time alvo; Undo restaura os tiles.
**Arquivos:** `core/render-engine/src/filters/mod.rs`
**Verificação:** `cargo test -p render-engine`

### T-003 — Brilho, contraste, matiz e saturação
**Requisito:** FR-002, FR-003
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-002
**Checklist:**
- [ ] Shaders e referência em CPU
- [ ] Teste de tolerância de 2/255
**AC:** Os dois ajustes coincidem com a referência dentro de 2/255.
**Arquivos:** `core/render-engine/src/filters/adjust.rs`
**Verificação:** `cargo test -p render-engine`

### T-004 — Níveis
**Requisito:** FR-004
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-002
**Checklist:**
- [ ] Pontos de entrada, gama e saída, por canal e composto
- [ ] Tabela de consulta
**AC:** Os níveis coincidem com a referência dentro de 2/255.
**Arquivos:** `core/render-engine/src/filters/levels.rs`
**Verificação:** `cargo test -p render-engine`

### T-005 — Desfoque gaussiano
**Requisito:** FR-005, NFR-002
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-002
**Checklist:**
- [ ] Desfoque separável com borda entre tiles
- [ ] Resolução reduzida para raios grandes
- [ ] Golden image de emendas entre tiles
**AC:** Sem emendas entre tiles; confirmar em 4096×4096 cumpre ≤ 1 s.
**Arquivos:** `core/render-engine/src/filters/blur.rs`
**Verificação:** `cargo test -p render-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-002)
T-005  (após T-002)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Emendas entre tiles | T-005 | Borda de raio e golden image |
| Diferenças entre GPUs | T-003 | Tolerância de 2/255 |
