# SPEC-032: Editor de pincéis e mistura úmida — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-005 e SPEC-017 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004, T-005 |
| FR-005 | T-006 |
| NFR-001 | T-004 |
| NFR-002 | T-002 |

## 3. Tarefas

### T-001 — Editor de parâmetros com validação
**Requisito:** FR-001
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** SPEC-005 T-001
**Checklist:**
- [ ] Editar os parâmetros do contrato
- [ ] Validar pelo schema
**AC:** Definições inválidas são rejeitadas com erro claro.
**Arquivos:** `core/brush-engine/src/editor.rs`
**Verificação:** `cargo test -p brush-engine`

### T-002 — Prévia ao vivo do traço
**Requisito:** FR-002, NFR-002
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-001, SPEC-005 T-003
**Checklist:**
- [ ] Prévia sobre o `StrokeEngine`
- [ ] Benchmark de atualização
**AC:** A prévia atualiza em ≤ 100 ms.
**Arquivos:** `core/brush-engine/src/preview.rs`
**Verificação:** `cargo test -p brush-engine`

### T-003 — Importar texturas e pontas
**Requisito:** FR-003
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Conversão de imagem para textura interna
**AC:** A textura importada produz o traço esperado.
**Arquivos:** `core/brush-engine/src/texture_import.rs`
**Verificação:** `cargo test -p brush-engine`

### T-004 — Simulação de mistura úmida em GPU
**Requisito:** FR-004, NFR-001
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** SPEC-005 T-004, SPEC-017 T-001
**Checklist:**
- [ ] Campos de água e pigmento
- [ ] Difusão e secagem
- [ ] Benchmark em 1024×1024
**AC:** A simulação cumpre o frame time e produz a mistura esperada.
**Arquivos:** `core/brush-engine/src/wet.rs`
**Verificação:** `cargo test -p brush-engine`

### T-005 — Fixar o resultado seco como operação
**Requisito:** FR-004
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-004, SPEC-005 T-006
**Checklist:**
- [ ] Gravar tiles ao secar
- [ ] Operação desfazível
**AC:** Desfazer restaura os tiles originais.
**Arquivos:** `core/brush-engine/src/wet_commit.rs`
**Verificação:** `cargo test -p brush-engine`

### T-006 — Biblioteca e pacotes de pincéis
**Requisito:** FR-005
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Salvar pincéis do usuário
- [ ] Exportar e importar pacotes com hash
**AC:** Pacote exportado e reimportado é idêntico.
**Arquivos:** `core/brush-engine/src/packs.rs`
**Verificação:** `cargo test -p brush-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004
T-005  (após T-004)
T-006  (após T-001)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Simulação cara | T-004 | Região ativa |
| Contrato de pincel | T-004 | Change Request |
