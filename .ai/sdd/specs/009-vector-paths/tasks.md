# SPEC-009: Paths, Bézier, preenchimentos e transformação — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-003 e SPEC-004 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-005 |
| FR-003 | T-006 |
| FR-004 | T-003 |
| FR-005 | T-007 |
| FR-006 | T-004 |
| FR-007 | T-008 |
| NFR-001 | T-004 |
| NFR-002 | T-008 |

## 3. Tarefas

### T-001 — Avaliar bibliotecas de curvas e tesselação
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** SPEC-001 T-006
**Checklist:**
- [ ] Verificar licença, manutenção e compilação para WASM, iOS e Android
- [ ] Registrar a decisão e as licenças na lista verificada
**AC:** Relatório curto com a biblioteca escolhida ou a decisão de implementar internamente.
**Arquivos:** `core/vector-engine/src/lib.rs`
**Verificação:** `cargo test -p vector-engine`

### T-002 — Modelo de caminho e validação
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Criar o crate `vector-engine` em `core/vector-engine/`, conforme `docs/architecture/crates.toml`
- [ ] `Path`, `Segment`, subcaminhos e validação de coordenadas
**AC:** Caminhos inválidos (NaN, infinito) são rejeitados com erro tipado.
**Arquivos:** `core/vector-engine/src/path.rs`
**Verificação:** `cargo test -p vector-engine`

### T-003 — Preenchimentos sólidos e em gradiente
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002, SPEC-015 T-003
**Checklist:**
- [ ] `Paint` com paradas
- [ ] Interpolação no espaço de mesclagem
**AC:** O gradiente interpola corretamente em perceptual e em linear.
**Arquivos:** `core/vector-engine/src/paint.rs`
**Verificação:** `cargo test -p vector-engine`

### T-004 — Tesselação e lista de desenho
**Requisito:** FR-006, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002, T-003, SPEC-004 T-009
**Checklist:**
- [ ] Converter caminho e pintura em `VectorDrawList`
- [ ] Tolerância ligada ao zoom e cache por objeto
- [ ] Benchmark de 1.000 segmentos
**AC:** A lista de desenho é aceita pelo render; o benchmark cumpre ≤ 2 ms.
**Arquivos:** `core/vector-engine/src/tessellate.rs`
**Verificação:** `cargo test -p vector-engine`

### T-005 — Ferramenta Pen
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002, SPEC-003 T-004
**Checklist:**
- [ ] Ponto de canto, ponto suave e fechamento
- [ ] Implementar `Tool`
- [ ] Operação do histórico por ponto
**AC:** Os três gestos geram o caminho esperado e são desfazíveis.
**Arquivos:** `core/vector-engine/src/pen.rs`
**Verificação:** `cargo test -p vector-engine`

### T-006 — Edição de pontos e alças
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-005
**Checklist:**
- [ ] Mover âncora e alça
- [ ] Adicionar e excluir ponto preservando a forma
- [ ] Converter canto e suave
**AC:** As operações atualizam a curva e podem ser desfeitas.
**Arquivos:** `core/vector-engine/src/edit.rs`
**Verificação:** `cargo test -p vector-engine`

### T-007 — Transformação de objetos
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002, SPEC-003 T-004
**Checklist:**
- [ ] Mover, escalar, girar, inclinar e espelhar
- [ ] Operação composta para seleção múltipla
**AC:** A transformação é composta e desfazível.
**Arquivos:** `core/vector-engine/src/transform.rs`
**Verificação:** `cargo test -p vector-engine`

### T-008 — Teste de acerto e seleção
**Requisito:** FR-007, NFR-002
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-006
**Checklist:**
- [ ] Distância à curva e índice espacial simples
- [ ] Benchmark de mover ponto em caminho de 1.000 segmentos
**AC:** O objeto e o ponto sob o cursor são identificados; a edição mantém o frame time.
**Arquivos:** `core/vector-engine/src/hit.rs`
**Verificação:** `cargo test -p vector-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-002, T-003)
T-005  (após T-002)
T-006  (após T-005)
T-007  (após T-002)
T-008  (após T-006)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Biblioteca externa inadequada | T-001 | Alternativa interna ou outra biblioteca |
| Artefatos de tesselação | T-004 | Golden images em zooms diferentes |
