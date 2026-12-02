# SPEC-035: Tipografia avançada — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-011 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| FR-005 | T-005 |
| NFR-001 | T-001 |

## 3. Tarefas

### T-001 — Recursos OpenType por trecho
**Requisito:** FR-001, NFR-001
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** SPEC-011 T-003
**Checklist:**
- [ ] Ligaduras, kerning, conjuntos estilísticos e numerais
- [ ] Benchmark de digitação
**AC:** O layout respeita os recursos; a digitação cumpre o frame time.
**Arquivos:** `core/vector-engine/src/text/opentype.rs`
**Verificação:** `cargo test -p vector-engine`

### T-002 — Fontes variáveis
**Requisito:** FR-002
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Eixos de peso, largura e inclinação por trecho
**AC:** Os eixos alteram a aparência como esperado.
**Arquivos:** `core/vector-engine/src/text/variable.rs`
**Verificação:** `cargo test -p vector-engine`

### T-003 — Texto em caminho e dentro de formas
**Requisito:** FR-003
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** T-001, SPEC-009 T-004
**Checklist:**
- [ ] Layout sobre caminho
- [ ] Layout dentro de forma
- [ ] Golden images
**AC:** O texto segue o caminho e permanece editável.
**Arquivos:** `core/vector-engine/src/text/on_path.rs`
**Verificação:** `cargo test -p vector-engine`

### T-004 — Estilos de parágrafo e de caractere
**Requisito:** FR-004
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Estilos nomeados e cascata
- [ ] Tabulações, recuos e hifenização
**AC:** Alterar um estilo atualiza todos os trechos que o usam.
**Arquivos:** `core/vector-engine/src/text/styles.rs`
**Verificação:** `cargo test -p vector-engine`

### T-005 — Painel de glifos
**Requisito:** FR-005
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-001, SPEC-011 T-004
**Checklist:**
- [ ] Consultar glifos alternativos e especiais
- [ ] Inserir no texto
**AC:** O glifo escolhido é inserido.
**Arquivos:** `core/vector-engine/src/text/glyph_panel.rs`
**Verificação:** `cargo test -p vector-engine`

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
| Contrato de texto | T-001 | Depende da SPEC-011 Q-001 |
| Layout entre plataformas | T-003 | Layout no core |
