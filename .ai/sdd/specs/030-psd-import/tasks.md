# SPEC-030: Importação de PSD (ADR-016) — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-013 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003 |
| FR-003 | T-002, T-004 |
| FR-004 | T-005 |
| FR-005 | T-005 |
| FR-006 | T-001 |
| NFR-001 | T-006 |
| NFR-002 | T-006 |

## 3. Tarefas

### T-001 — Leitor de PSD: cabeçalho, camadas e grupos
**Requisito:** FR-001, FR-006
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** SPEC-013 T-001
**Checklist:**
- [ ] Verificar licença da biblioteca ou implementar leitor próprio
- [ ] Limites de tamanho, memória e profundidade
- [ ] Camadas, grupos, visibilidade, opacidade e posição
**AC:** A árvore de camadas é criada na ordem correta; arquivos malformados dão erro legível.
**Arquivos:** `core/document-engine/src/interop/psd/reader.rs`
**Verificação:** `cargo test -p document-engine`

### T-002 — Pixels em 8 e 16 bits e conversão de cor
**Requisito:** FR-001, FR-003
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001, SPEC-015 T-004
**Checklist:**
- [ ] Decodificação por camada
- [ ] Perfil ICC embutido
**AC:** As cores coincidem com a referência.
**Arquivos:** `core/document-engine/src/interop/psd/pixels.rs`
**Verificação:** `cargo test -p document-engine`

### T-003 — Mapeamento dos modos de mesclagem
**Requisito:** FR-002
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001, SPEC-004 T-006
**Checklist:**
- [ ] Tabela de mapeamento
- [ ] Aproximação registrada
**AC:** Cada modo mapeado coincide ou é aproximado com registro.
**Arquivos:** `core/document-engine/src/interop/psd/blend.rs`
**Verificação:** `cargo test -p document-engine`

### T-004 — Máscaras de camada e de grupo
**Requisito:** FR-003
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-002, SPEC-008 T-001
**Checklist:**
- [ ] Máscaras como tiles de máscara
**AC:** As máscaras recortam como no original.
**Arquivos:** `core/document-engine/src/interop/psd/mask.rs`
**Verificação:** `cargo test -p document-engine`

### T-005 — Recursos sem equivalente e relatório de fidelidade
**Requisito:** FR-004, FR-005
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-002
**Checklist:**
- [ ] Pré-visualização embutida para texto, objetos inteligentes e ajustes
- [ ] Item de relatório por recurso
**AC:** Todo recurso não preservado aparece no relatório.
**Arquivos:** `core/document-engine/src/interop/psd/report.rs`
**Verificação:** `cargo test -p document-engine`

### T-006 — Fuzzing, corpus malformado e desempenho
**Requisito:** NFR-001, NFR-002
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001, T-002, T-005
**Checklist:**
- [ ] Fuzzing no CI
- [ ] Corpus de arquivos corrompidos
- [ ] Benchmark de 30 camadas
**AC:** 0 falhas no fuzzing; o benchmark cumpre ≤ 10 s.
**Arquivos:** `core/document-engine/tests/psd_fuzz.rs`
**Verificação:** `cargo test -p document-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-002)
T-005  (após T-002)
T-006  (após T-001, T-002, T-005)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Licença da biblioteca PSD | T-001 | Verificar antes de adotar |
| Arquivos malformados | T-006 | Fuzzing |
