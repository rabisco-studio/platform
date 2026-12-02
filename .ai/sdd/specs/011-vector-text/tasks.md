# SPEC-011: Texto vetorial editável — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Q-001 respondida pelo PO em 2026-12-02; Change Request do tipo `text` aberta.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003 |
| FR-003 | T-004 |
| FR-004 | T-005 |
| FR-005 | T-006 |
| FR-006 | T-007 |
| NFR-001 | T-003 |

## 3. Tarefas

### T-001 — Avaliar biblioteca de layout de texto
**Requisito:** FR-001
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** SPEC-009 T-002
**Checklist:**
- [ ] Verificar licença, WASM e iOS
- [ ] Registrar a decisão
**AC:** Decisão registrada com licenças verificadas.
**Arquivos:** `core/vector-engine/src/text/mod.rs`
**Verificação:** `cargo test -p vector-engine`

### T-002 — Modelo de texto e edição por cursor
**Requisito:** FR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] `TextObject`, `TextRun`, quadro de texto
- [ ] Cursor, seleção e digitação
- [ ] Operações do histórico
**AC:** Digitar, apagar e selecionar produzem o texto esperado e são desfazíveis.
**Arquivos:** `core/vector-engine/src/text/model.rs`
**Verificação:** `cargo test -p vector-engine`

### T-003 — Estilos por trecho e layout
**Requisito:** FR-002, NFR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-002
**Checklist:**
- [ ] Família, tamanho, peso, estilo, cor, alinhamento, espaçamentos
- [ ] Layout incremental por parágrafo
**AC:** Os estilos aparecem no layout; digitar em 1.000 caracteres cumpre o frame time.
**Arquivos:** `core/vector-engine/src/text/layout.rs`
**Verificação:** `cargo test -p vector-engine`

### T-004 — Glifos como contornos e cache
**Requisito:** FR-003
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-003, SPEC-009 T-004
**Checklist:**
- [ ] Converter glifos em caminhos e tesselar
- [ ] Cache por glifo e escala
- [ ] Golden images de texto
**AC:** O texto é desenhado pelo caminho vetorial e coincide com a referência.
**Arquivos:** `core/vector-engine/src/text/glyphs.rs`
**Verificação:** `cargo test -p vector-engine`

### T-005 — Fontes embutidas e fonte de reserva
**Requisito:** FR-004
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-003, SPEC-002 T-001
**Checklist:**
- [ ] Gravar fontes em `assets` por hash quando a licença permitir
- [ ] Fonte de reserva com aviso
- [ ] Teste de abertura sem a fonte instalada
**AC:** Sem a fonte, o texto aparece com a embutida ou com a de reserva e o aviso.
**Arquivos:** `core/vector-engine/src/text/fonts.rs`
**Verificação:** `cargo test -p vector-engine`

### T-006 — Converter texto em contornos
**Requisito:** FR-005
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-004, SPEC-003 T-004
**Checklist:**
- [ ] Cada glifo vira um `Path`
- [ ] Operação composta e desfazível
**AC:** A conversão preserva a aparência; Undo devolve o texto editável.
**Arquivos:** `core/vector-engine/src/text/outline.rs`
**Verificação:** `cargo test -p vector-engine`

### T-007 — Enumeração de fontes do sistema
**Requisito:** FR-006
**Prioridade:** Could | **Estimativa:** 2h
**Dependências:** T-003
**Checklist:**
- [ ] Interface `FontSource` e implementação de teste
**AC:** A lista de fontes é entregue pela interface.
**Arquivos:** `core/vector-engine/src/text/system_fonts.rs`
**Verificação:** `cargo test -p vector-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-003)
T-005  (após T-003)
T-006  (após T-004)
T-007  (após T-003)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Contrato sem texto (Q-001) | T-002 | Resolver antes do `design:approved` |
| Licença das fontes | T-005 | Verificar as flags de incorporação |
