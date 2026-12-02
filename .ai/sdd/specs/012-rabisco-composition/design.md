# SPEC-012: Composição híbrida: grupos, ordem, pranchetas, não destrutivo, vetor para raster — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O `document-engine` traduz comandos de composição em operações compostas da SPEC-003. A árvore (SPEC-001) guarda o resultado; o render (SPEC-004) o exibe. Duplicar compartilha tiles por hash; a conversão para raster usa o render fora da tela.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Operações compostas de `NodeAdd`, `NodeMove` e `NodeRemove` | `document-engine::composition` | TD-001 |
| FR-002 | Operação de reordenação com índice fracionário calculado entre vizinhos | `document-engine::composition`, `scene-engine` | TD-002 |
| FR-003 | Pranchetas como nós `Artboard` sob o Document; operações específicas de lote | `document-engine::artboard` | TD-003 |
| FR-004 | Verificação de bloqueio na entrada de `apply_operation` | `document-engine::composition` | TD-004 |
| FR-005 | Cópia da subárvore com novos identificadores; `TileRef` aponta para os mesmos hashes | `document-engine::composition`, `raster-engine` | TD-005 |
| FR-006 | Transformação na matriz do nó; operação explícita para fixar nos tiles | `scene-engine`, `raster-engine::transform` | TD-006 |
| FR-007 | Render fora da tela da SPEC-004 gravado em tiles de uma nova camada | `document-engine::composition`, `render-engine` | TD-007 |
| FR-008 | Composição fora da tela gravada como nova camada | `document-engine::composition` | TD-007 |
| NFR-001 | Compartilhamento de tiles por hash | `document-engine::composition` | — |
| NFR-002 | Operação composta única | `document-engine` | — |

## 3. Arquitetura

```
Comando de usuário ──► document-engine::composition ──► Operation (composta) ──► history-engine + scene-engine
Vetor para raster: render-engine (fora da tela) ──► tiles da nova camada
```

## 4. Modelo de dados

```rust
pub enum CompositionCmd { Group(Vec<NodeId>), Ungroup(NodeId), Reorder { node: NodeId, to: Placement }, Duplicate(Vec<NodeId>), Rasterize { node: NodeId, scale: f32 } }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Operações e cena | `contracts/document-format/operation.json` | Possível: tipos de operação de lote (agrupar, duplicar); exige Change Request se não existirem na SPEC-003. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `document-engine` | `composition`, `artboard` | Novo |
| `scene-engine` | Regras de bloqueio e de ordem | Alterado |
| `raster-engine` | Aplicar transformação | Alterado |

## 7. Compatibilidade e migração

Nenhum campo novo no formato; operações novas seguem o versionamento do `operation.json` (SPEC-003).

## 8. Decisões técnicas

### TD-001 — Operações compostas
Cada comando gera uma única operação composta, desfeita de uma vez.

### TD-002 — Ordem fracionária
Reordenar calcula o índice entre os vizinhos; rebalanceia se necessário.

### TD-003 — Pranchetas
Operações específicas para criar, mover e redimensionar pranchetas.

### TD-004 — Bloqueio
Verificado antes de aplicar qualquer operação sobre o nó ou seus descendentes.

### TD-005 — Duplicação por hash
Novos `node_id`, mesmos `TileRef`; copia-na-escrita.

### TD-006 — Transformação não destrutiva
Matriz no nó; "aplicar" reamostra por tile e zera a matriz.

### TD-007 — Conversão por render
Resultado do render fora da tela vira tiles de uma nova camada.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Operações novas fora do contrato | Change Request no design |
