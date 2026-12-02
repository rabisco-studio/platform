# SPEC-031: CMYK — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Q-001 respondida pelo PO e pelo arquiteto.
- [ ] Licenças dos perfis ICC verificadas.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-002 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| FR-005 | T-005 |
| FR-006 | T-001 |
| NFR-001 | T-002 |
| NFR-002 | T-005 |

## 3. Tarefas

### T-001 — Perfis CMYK e conversões
**Requisito:** FR-006
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** SPEC-015 T-007
**Checklist:**
- [ ] Carregar perfis ICC de CMYK
- [ ] Verificar a licença dos perfis incluídos
- [ ] Conversões pelo `ColorTransformer`
**AC:** Conversões concordam com a referência dentro de ΔE2000 ≤ 1 no gamut.
**Arquivos:** `core/color-engine/src/cmyk.rs`
**Verificação:** `cargo test -p color-engine`

### T-002 — Prova de cor e alerta de gamut
**Requisito:** FR-001, FR-002, NFR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001, SPEC-004 T-012
**Checklist:**
- [ ] Transformação composta como LUT
- [ ] Máscara de gamut
- [ ] Benchmark de frame time
**AC:** A prova cumpre o frame time; cores fora do gamut são sinalizadas.
**Arquivos:** `core/render-engine/src/proof.rs`
**Verificação:** `cargo test -p render-engine`

### T-003 — Exportar TIFF em RGB e CMYK
**Requisito:** FR-003
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001, SPEC-013 T-003
**Checklist:**
- [ ] 8 e 16 bits
- [ ] Perfil ICC embutido
**AC:** O TIFF abre com o perfil correto.
**Arquivos:** `core/document-engine/src/interop/tiff.rs`
**Verificação:** `cargo test -p document-engine`

### T-004 — Exportar PDF em CMYK
**Requisito:** FR-004
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001, SPEC-013 T-008
**Checklist:**
- [ ] Saída em CMYK e perfil de saída
**AC:** O PDF reproduz as pranchetas em CMYK.
**Arquivos:** `core/document-engine/src/interop/pdf_cmyk.rs`
**Verificação:** `cargo test -p document-engine`

### T-005 — Importar imagens CMYK
**Requisito:** FR-005, NFR-002
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001, SPEC-013 T-002
**Checklist:**
- [ ] TIFF e JPEG em CMYK
- [ ] Relatório de importação
- [ ] Teste contra a referência
**AC:** A conversão coincide com a referência dentro de ΔE2000 ≤ 1.
**Arquivos:** `core/document-engine/src/interop/cmyk_import.rs`
**Verificação:** `cargo test -p document-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-001)
T-005  (após T-001)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Expectativa de CMYK nativo | T-001 | Q-001 cedo |
| Licença dos perfis | T-001 | Perfis do usuário |
