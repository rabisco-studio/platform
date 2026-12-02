# SPEC-008: Máscaras raster, transparência e máscaras de grupo — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Q-001 respondida pelo arquiteto de core.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003 |
| FR-003 | T-004 |
| FR-004 | T-005 |
| FR-005 | T-006 |
| FR-006 | T-007 |
| FR-007 | T-001 |
| NFR-001 | T-002 |

## 3. Tarefas

### T-001 — Modelo de máscara raster
**Requisito:** FR-001, FR-007
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** SPEC-001 T-007
**Checklist:**
- [ ] Estado `enabled`, `inverted`, `linked`
- [ ] Tiles de cobertura conforme a resposta de Q-001
**AC:** A máscara é criada toda revelada ou toda oculta e persiste nos registros.
**Arquivos:** `core/raster-engine/src/mask/model.rs`
**Verificação:** `cargo test -p raster-engine`

### T-002 — Pintura na máscara
**Requisito:** FR-001, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-005 T-003
**Checklist:**
- [ ] Alvo `Mask` no carimbo
- [ ] Benchmark de latência igual ao da camada
**AC:** Pintar preto esconde e branco revela; tiles da camada intactos.
**Arquivos:** `core/brush-engine/src/target.rs`
**Verificação:** `cargo test -p brush-engine`

### T-003 — Ativar, inverter, excluir e aplicar máscara
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-003 T-004
**Checklist:**
- [ ] Quatro operações do histórico
- [ ] Teste: aplicar e desfazer restaura hashes
**AC:** Todas as operações são desfazíveis.
**Arquivos:** `core/raster-engine/src/mask/ops.rs`
**Verificação:** `cargo test -p raster-engine`

### T-004 — Alfa nativo e fundo xadrez
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** SPEC-004 T-012
**Checklist:**
- [ ] Fundo xadrez configurável no passe final
- [ ] Teste: o alfa é preservado nas camadas
**AC:** Pixels transparentes aparecem sobre o xadrez; o alfa não muda.
**Arquivos:** `core/render-engine/src/checker.rs`
**Verificação:** `cargo test -p render-engine`

### T-005 — Travamento de transparência
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002
**Checklist:**
- [ ] Flag `alpha_locked` na camada
- [ ] Carimbo preserva o alfa de destino
**AC:** Com o alfa travado, o alfa de nenhum pixel muda.
**Arquivos:** `core/brush-engine/src/alpha_lock.rs`
**Verificação:** `cargo test -p brush-engine`

### T-006 — Máscara de grupo
**Requisito:** FR-005
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001, SPEC-004 T-007
**Checklist:**
- [ ] Aplicar a máscara ao resultado do grupo isolado
- [ ] Golden image de grupo com máscara
**AC:** Os filhos são recortados pela máscara do grupo.
**Arquivos:** `core/render-engine/src/group.rs`
**Verificação:** `cargo test -p render-engine`

### T-007 — Máscara a partir da seleção e vice-versa
**Requisito:** FR-006
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001, SPEC-007 T-001
**Checklist:**
- [ ] Converter `SelectionMask` em tiles de máscara e de volta
**AC:** A ida e volta preserva a cobertura.
**Arquivos:** `core/raster-engine/src/mask/convert.rs`
**Verificação:** `cargo test -p raster-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004
T-005  (após T-002)
T-006  (após T-001)
T-007  (após T-001)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Formato do tile de máscara (Q-001) | T-001 | Resolver antes de `design:approved` |
| Latência da pintura na máscara | T-002 | Reutilizar o caminho do carimbo |
