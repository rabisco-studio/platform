# SPEC-014: Filtros e ajustes básicos — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

Cada filtro tem um shader de GPU para prévia e aplicação e uma referência em CPU para testes. A aplicação ocorre por tile, com borda de raio quando necessário, respeitando a seleção, e é gravada como uma operação do histórico.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Interface `Filter` com implementação em GPU e referência em CPU; commit por `CommitBatch` | `render-engine::filters`, `raster-engine::filters` | TD-001 |
| FR-002 | Transformação por pixel no espaço do documento | `render-engine::filters` | TD-002 |
| FR-003 | Conversão HSL por pixel | `render-engine::filters` | TD-002 |
| FR-004 | Tabela de consulta por canal | `render-engine::filters` | TD-003 |
| FR-005 | Desfoque separável com borda de raio entre tiles | `render-engine::filters` | TD-004 |
| NFR-001 | Prévia em GPU sobre a região visível | `render-engine::filters` | — |
| NFR-002 | Aplicação por tile e comparação com a referência | `render-engine::filters`, `raster-engine::filters` | — |

## 3. Arquitetura

```
Prévia: shader do filtro (render-engine) sobre a região visível
Confirmar: por tile (com borda) ──► tiles novos ──► CommitBatch ──► history-engine
```

## 4. Modelo de dados

```rust
pub trait Filter { fn params_schema(&self) -> ParamSchema; fn apply_cpu(&self, tile: &mut TileData, p: &Params); }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum contrato público; o filtro aplicado vira tiles novos e uma operação já existente. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `render-engine` | `filters` | Novo |
| `raster-engine` | `filters` (referência em CPU) | Novo |

## 7. Compatibilidade e migração

Não há formato nem protocolo persistido.

## 8. Decisões técnicas

### TD-001 — Filtro duplo
GPU para uso real e CPU para referência e testes.

### TD-002 — Ajustes por pixel
Brilho, contraste, matiz, saturação e níveis em shaders simples.

### TD-003 — Níveis por tabela
Tabela de consulta por canal.

### TD-004 — Desfoque separável
Duas passagens; borda de raio entre tiles.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Desfoque em tiles com emendas | Borda de raio e golden image entre tiles |
