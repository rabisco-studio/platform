# SPEC-007: Seleção e transformação de regiões — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-003 e SPEC-006 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003 |
| FR-003 | T-004 |
| FR-004 | T-005, T-006 |
| FR-005 | T-007 |
| FR-006 | T-008 |
| FR-007 | T-009 |
| NFR-001 | T-005 |
| NFR-002 | T-006 |

## 3. Tarefas

### T-001 — SelectionMask esparsa
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** SPEC-001 T-005
**Checklist:**
- [ ] Estrutura de máscara de 8 bits por tile
- [ ] Consultas de cobertura por pixel e por região
**AC:** Máscara vazia não aloca tiles; leitura fora dela devolve 0.
**Arquivos:** `core/raster-engine/src/selection/mask.rs`
**Verificação:** `cargo test -p raster-engine`

### T-002 — Formas: retângulo, elipse e laço
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Rasterização com antialias das três formas
- [ ] Golden images das bordas
**AC:** As formas coincidem com a referência com diferença ≤ 1/255.
**Arquivos:** `core/raster-engine/src/selection/shapes.rs`
**Verificação:** `cargo test -p raster-engine`

### T-003 — Modos de combinação
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Substituir, adicionar, subtrair e interseccionar
- [ ] Teste com seleções cruzando tiles
**AC:** Os quatro modos produzem a região esperada.
**Arquivos:** `core/raster-engine/src/selection/combine.rs`
**Verificação:** `cargo test -p raster-engine`

### T-004 — Seleção como entrada das ferramentas
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-003, SPEC-005 T-003
**Checklist:**
- [ ] Multiplicador de cobertura no carimbo
- [ ] Sem seleção, cobertura total
**AC:** Um traço fora da seleção não altera tiles; dentro, altera.
**Arquivos:** `core/brush-engine/src/selection_input.rs`
**Verificação:** `cargo test -p brush-engine`

### T-005 — Seleção flutuante e transformação
**Requisito:** FR-004, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-006 T-004
**Checklist:**
- [ ] Buffer flutuante, mover, escalar e girar
- [ ] Reamostragem bicúbica
- [ ] Prévia pela GPU
**AC:** A prévia mantém o frame time alvo; cancelar não altera tiles.
**Arquivos:** `core/raster-engine/src/transform/floating.rs`
**Verificação:** `cargo test -p raster-engine`

### T-006 — Confirmação como operação do histórico
**Requisito:** FR-004, NFR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-005, SPEC-003 T-004, SPEC-002 T-004
**Checklist:**
- [ ] Gerar `CommitBatch` e operação composta
- [ ] Teste: desfazer restaura hashes originais
- [ ] Benchmark de 2048×2048
**AC:** Undo restaura os tiles; a confirmação respeita o limite de tempo.
**Arquivos:** `core/raster-engine/src/transform/commit.rs`
**Verificação:** `cargo test -p raster-engine`

### T-007 — Seleção por cor
**Requisito:** FR-005
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Varinha com tolerância, modo contíguo e global
- [ ] Amostragem da camada ativa ou da composição
**AC:** A região coincide com a esperada em imagens de teste.
**Arquivos:** `core/raster-engine/src/selection/wand.rs`
**Verificação:** `cargo test -p raster-engine`

### T-008 — Inverter, suavizar, expandir e contrair
**Requisito:** FR-006
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-003
**Checklist:**
- [ ] Operações com borda de raio
- [ ] Teste sem emendas nos limites de tiles
**AC:** O resultado não depende da divisão em tiles.
**Arquivos:** `core/raster-engine/src/selection/morph.rs`
**Verificação:** `cargo test -p raster-engine`

### T-009 — Copiar, recortar, colar e excluir
**Requisito:** FR-007
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-006
**Checklist:**
- [ ] Área de transferência interna
- [ ] Colar cria camada
**AC:** Recortar e colar devolve o mesmo conteúdo.
**Arquivos:** `core/raster-engine/src/transform/clipboard.rs`
**Verificação:** `cargo test -p raster-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-003)
T-005  (após T-001)
T-006  (após T-005)
T-007  (após T-001)
T-008  (após T-003)
T-009  (após T-006)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Artefatos em bordas de tiles | T-008 | Borda de raio e testes entre tiles |
| Prévia lenta | T-005 | Prévia na GPU em resolução reduzida |
