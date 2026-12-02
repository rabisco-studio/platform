# SPEC-013: Importação e exportação (PNG, JPEG, WebP, ORA, SVG, PDF) — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Matriz de fidelidade aprovada pelo PO.
- [ ] Licenças dos codecs verificadas.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003, T-009 |
| FR-003 | T-005 |
| FR-004 | T-001, T-009 |
| FR-005 | T-006 |
| FR-006 | T-007 |
| FR-007 | T-008 |
| FR-008 | T-004 |
| NFR-001 | T-003 |
| NFR-002 | T-002 |

## 3. Tarefas

### T-001 — Interface de codecs, relatório e matriz de fidelidade
**Requisito:** FR-001, FR-004
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-001 T-005
**Checklist:**
- [ ] Criar `document-engine::interop` e a interface `ImageCodec`
- [ ] `ImportReport` e níveis de fidelidade
- [ ] Redigir a matriz de fidelidade em `docs/architecture/fidelity-matrix.md`
**AC:** Relatório com os três níveis e matriz revisável.
**Arquivos:** `core/document-engine/src/interop/mod.rs`
**Verificação:** `cargo test -p document-engine`

### T-002 — Importar PNG, JPEG e WebP
**Requisito:** FR-001, NFR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-015 T-004
**Checklist:**
- [ ] Decodificar com perfil, EXIF e alfa
- [ ] Corte em tiles por faixas
- [ ] Limite configurável de tamanho
- [ ] Benchmark de 4096×4096
**AC:** A imagem vira camada raster; o benchmark cumpre ≤ 2 s.
**Arquivos:** `core/document-engine/src/interop/raster_import.rs`
**Verificação:** `cargo test -p document-engine`

### T-003 — Exportar PNG, JPEG e WebP
**Requisito:** FR-002, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-004 T-002, SPEC-015 T-005
**Checklist:**
- [ ] Região, prancheta, nó ou seleção
- [ ] Escala, DPI e qualidade
- [ ] Perfil de destino embutido
- [ ] Benchmark de R-A
**AC:** As dimensões, a qualidade e o perfil coincidem com o pedido; o benchmark cumpre ≤ 10 s.
**Arquivos:** `core/document-engine/src/interop/raster_export.rs`
**Verificação:** `cargo test -p document-engine`

### T-004 — Execução em segundo plano
**Requisito:** FR-008
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-003
**Checklist:**
- [ ] Fila de tarefas com progresso e cancelamento
- [ ] Instantâneo da árvore
- [ ] Arquivo temporário e renomeação ao concluir
**AC:** Exportar não bloqueia a edição nem altera o documento; cancelar não deixa arquivo parcial.
**Arquivos:** `core/document-engine/src/interop/jobs.rs`
**Verificação:** `cargo test -p document-engine`

### T-005 — Exportar SVG
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-009 T-002, SPEC-010 T-001
**Checklist:**
- [ ] Caminhos, formas, preenchimentos, contornos, grupos e transformações
- [ ] Raster embutido como imagem
**AC:** O SVG resultante abre e coincide com o documento (golden image).
**Arquivos:** `core/document-engine/src/interop/svg_export.rs`
**Verificação:** `cargo test -p document-engine`

### T-006 — Importar o subconjunto de SVG
**Requisito:** FR-005
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001, T-005
**Checklist:**
- [ ] Analisar o subconjunto definido na matriz
- [ ] Itens não suportados no relatório
**AC:** O SVG suportado vira vetores; o resto aparece no relatório.
**Arquivos:** `core/document-engine/src/interop/svg_import.rs`
**Verificação:** `cargo test -p document-engine`

### T-007 — ORA: importar e exportar
**Requisito:** FR-006
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-002, T-003
**Checklist:**
- [ ] ZIP com `stack.xml` e PNGs por camada
- [ ] Mapeamento dos modos de mesclagem validado contra a especificação vigente
**AC:** A ida e volta preserva camadas, ordem, opacidade e modos.
**Arquivos:** `core/document-engine/src/interop/ora.rs`
**Verificação:** `cargo test -p document-engine`

### T-008 — Exportar PDF
**Requisito:** FR-007
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-005
**Checklist:**
- [ ] Uma página por prancheta
- [ ] Vetor preservado e raster incorporado
**AC:** O PDF abre e reproduz as pranchetas.
**Arquivos:** `core/document-engine/src/interop/pdf_export.rs`
**Verificação:** `cargo test -p document-engine`

### T-009 — Testes de ida e volta e relatório
**Requisito:** FR-004, FR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002, T-003, T-006
**Checklist:**
- [ ] PNG sem edição preserva pixels com alfa maior que zero
- [ ] Todas as importações geram relatório
**AC:** Todos os testes de ida e volta passam; 100% das importações geram relatório.
**Arquivos:** `core/document-engine/tests/interop.rs`
**Verificação:** `cargo test -p document-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-003)
T-005  (após T-001)
T-006  (após T-001, T-005)
T-007  (após T-002, T-003)
T-008  (após T-005)
T-009  (após T-002, T-003, T-006)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Licença dos codecs | T-002 | Verificar antes de adotar |
| Memória em imagens grandes | T-002 | Decodificação por faixas e limite |
| Arquivo parcial no cancelamento | T-004 | Arquivo temporário e renomeação |
