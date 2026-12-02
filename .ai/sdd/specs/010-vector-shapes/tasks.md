# SPEC-010: Formas, contornos e operações booleanas — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-009 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-001, T-006 |
| FR-003 | T-002 |
| FR-004 | T-003 |
| FR-005 | T-004, T-005, T-006 |
| FR-006 | T-005 |
| NFR-001 | T-005 |

## 3. Tarefas

### T-001 — Formas paramétricas
**Requisito:** FR-001, FR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-009 T-002
**Checklist:**
- [ ] Retângulo com raio, elipse, polígono, estrela e linha
- [ ] Conversão explícita para `Path`
**AC:** Cada forma gera o caminho esperado a partir dos parâmetros.
**Arquivos:** `core/vector-engine/src/shapes.rs`
**Verificação:** `cargo test -p vector-engine`

### T-002 — Contornos
**Requisito:** FR-003
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001, SPEC-009 T-004
**Checklist:**
- [ ] Largura, pontas, junções e limite de esquina
- [ ] Golden images de contornos
**AC:** O contorno coincide com a referência dentro de 2/255.
**Arquivos:** `core/vector-engine/src/stroke.rs`
**Verificação:** `cargo test -p vector-engine`

### T-003 — Tracejados e padrões
**Requisito:** FR-004
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-002
**Checklist:**
- [ ] Padrão de traços e intervalos
- [ ] Preenchimento de padrão repetido
**AC:** Os tracejados respeitam o padrão ao longo de curvas.
**Arquivos:** `core/vector-engine/src/dash.rs`
**Verificação:** `cargo test -p vector-engine`

### T-004 — Avaliar biblioteca de booleanas
**Requisito:** FR-005
**Prioridade:** Should | **Estimativa:** 2h
**Dependências:** T-001
**Checklist:**
- [ ] Verificar licença, WASM e iOS
- [ ] Registrar a decisão
**AC:** Decisão registrada com licenças verificadas.
**Arquivos:** `core/vector-engine/src/boolean.rs`
**Verificação:** `cargo test -p vector-engine`

### T-005 — Operações booleanas
**Requisito:** FR-005, FR-006, NFR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-004
**Checklist:**
- [ ] União, subtração, interseção e exclusão
- [ ] Erro tipado para resultados degenerados
- [ ] Benchmark de 500 segmentos
**AC:** As quatro operações coincidem com a referência; o benchmark cumpre ≤ 50 ms.
**Arquivos:** `core/vector-engine/src/boolean.rs`
**Verificação:** `cargo test -p vector-engine`

### T-006 — Operações do histórico para formas e booleanas
**Requisito:** FR-002, FR-005
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001, T-005, SPEC-003 T-004
**Checklist:**
- [ ] Editar parâmetro, converter em caminho e combinar como operações desfazíveis
**AC:** Undo restaura a forma e os operandos.
**Arquivos:** `core/vector-engine/src/ops.rs`
**Verificação:** `cargo test -p vector-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-001)
T-005  (após T-004)
T-006  (após T-001, T-005)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Booleanas instáveis | T-005 | Corpus de casos degenerados |
| Contrato sem os campos novos | T-002 | Change Request no design |
