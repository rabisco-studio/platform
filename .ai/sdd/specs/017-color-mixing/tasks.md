# SPEC-017: Mistura de cores básica (smudge) — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-005 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| NFR-001 | T-005 |

## 3. Tarefas

### T-001 — Estado de smudge e shader
**Requisito:** FR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** SPEC-005 T-004
**Checklist:**
- [ ] Buffer de cor carregada por traço
- [ ] Shader de mistura por dab
**AC:** O traço arrasta a cor inicial ao longo do caminho.
**Arquivos:** `core/brush-engine/src/smudge.rs`
**Verificação:** `cargo test -p brush-engine`

### T-002 — Força por pressão e intensidade
**Requisito:** FR-002
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001, SPEC-005 T-002
**Checklist:**
- [ ] Ligar a pressão à força
- [ ] Parâmetro de intensidade
**AC:** Pressão zero não borra; pressão máxima borra com a intensidade definida.
**Arquivos:** `core/brush-engine/src/smudge.rs`
**Verificação:** `cargo test -p brush-engine`

### T-003 — Mistura no espaço de mesclagem
**Requisito:** FR-003
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001, SPEC-015 T-003
**Checklist:**
- [ ] Converter para o espaço do documento
- [ ] Teste em perceptual e linear
**AC:** A mistura usa o espaço declarado.
**Arquivos:** `core/brush-engine/src/smudge_space.rs`
**Verificação:** `cargo test -p brush-engine`

### T-004 — Amostragem de todas as camadas
**Requisito:** FR-004
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-001, SPEC-004 T-004
**Checklist:**
- [ ] Leitura da composição
- [ ] Opção `sample_all_layers`
**AC:** O smudge usa a cor composta quando a opção está ativa.
**Arquivos:** `core/brush-engine/src/smudge_sample.rs`
**Verificação:** `cargo test -p brush-engine`

### T-005 — Benchmark e golden images do smudge
**Requisito:** NFR-001
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-002, T-003, SPEC-005 T-009
**Checklist:**
- [ ] Latência p95 ≤ 30 ms
- [ ] Golden images com tolerância de 4/255
**AC:** Os dois critérios passam no desktop de referência.
**Arquivos:** `core/brush-engine/benches/smudge.rs`
**Verificação:** `cargo bench -p brush-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-001)
T-005  (após T-002, T-003)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Custo do shader | T-001 | Medir no benchmark e simplificar |
| Contrato de pincel | T-002 | Change Request na etapa de design |
