# SPEC-034: Vetorização de raster — Tasks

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
| FR-001 | T-001, T-002 |
| FR-002 | T-004 |
| FR-003 | T-003 |
| FR-004 | T-005 |
| FR-005 | T-006 |
| NFR-001 | T-006 |

## 3. Tarefas

### T-001 — Avaliar licenças e definir o pipeline
**Requisito:** FR-001
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** SPEC-009 T-001
**Checklist:**
- [ ] Verificar a licença de qualquer biblioteca candidata
- [ ] Registrar a decisão (implementação própria ou biblioteca)
**AC:** Decisão registrada, sem código GPL.
**Arquivos:** `core/vector-engine/src/trace/mod.rs`
**Verificação:** `cargo test -p vector-engine`

### T-002 — Quantização, segmentação e contornos
**Requisito:** FR-001
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Modos preto e branco, cinza e cor
- [ ] Extração de contornos
**AC:** Os contornos reproduzem as regiões da imagem de teste.
**Arquivos:** `core/vector-engine/src/trace/contours.rs`
**Verificação:** `cargo test -p vector-engine`

### T-003 — Ajuste de curvas Bézier com tolerância
**Requisito:** FR-003
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** T-002, SPEC-009 T-002
**Checklist:**
- [ ] Erro máximo configurável
- [ ] Mínimo de pontos
**AC:** O erro fica dentro da tolerância configurada.
**Arquivos:** `core/vector-engine/src/trace/fit.rs`
**Verificação:** `cargo test -p vector-engine`

### T-004 — Parâmetros e prévia
**Requisito:** FR-002
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-003
**Checklist:**
- [ ] Limiar, detalhe, suavização, ruído e cores
- [ ] Prévia em baixa resolução
**AC:** A prévia reflete os parâmetros.
**Arquivos:** `core/vector-engine/src/trace/params.rs`
**Verificação:** `cargo test -p vector-engine`

### T-005 — Criar a camada vetorial como operação
**Requisito:** FR-004
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-003, SPEC-012 T-001
**Checklist:**
- [ ] Operação composta que cria a camada
- [ ] Origem raster intacta
**AC:** A operação é desfazível; a origem não muda.
**Arquivos:** `core/document-engine/src/composition/trace.rs`
**Verificação:** `cargo test -p document-engine`

### T-006 — Segundo plano, progresso e desempenho
**Requisito:** FR-005, NFR-001
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-003
**Checklist:**
- [ ] Tarefa cancelável
- [ ] Benchmark de 2048×2048
**AC:** O benchmark cumpre ≤ 10 s; o cancelamento é imediato.
**Arquivos:** `core/vector-engine/src/trace/job.rs`
**Verificação:** `cargo test -p vector-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-003)
T-005  (após T-003)
T-006  (após T-003)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Licença dos algoritmos | T-001 | Verificação |
| Imagens ruidosas | T-004 | Remoção de ruído e prévia |
