# SPEC-006: Tiles e orçamento de memória — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O `raster-engine` mantém um `TileCache` com orçamento em bytes, política LRU e estados por tile (limpo, sujo, fixado). O conteúdo é endereçado por hash BLAKE3 e compartilhado por contagem de referências com o histórico. Leituras e escritas de disco passam pelo trait `TileStore` (SPEC-001), implementado pelo `file-engine` e injetado pelo `document-engine`, de modo que o cache não depende do formato de arquivo.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | `TileGrid` esparso: mapa de (col, row) para `TileRef`; ausência significa transparente | `raster-engine::grid` | TD-001 |
| FR-002 | `TileBuffer` com hash BLAKE3 e tabela de conteúdo por hash com contagem de referências | `raster-engine::buffer` | TD-002 |
| FR-003 | `MemoryBudget` em bytes por plataforma, somando CPU e estimativa de GPU | `raster-engine::budget` | TD-003 |
| FR-004 | LRU com exclusão de tiles sujos, visíveis ou fixados | `raster-engine::cache` | TD-004 |
| FR-005 | Leitura assíncrona via `TileStore`; devolve o nível menor enquanto carrega | `raster-engine::cache` | TD-005 |
| FR-006 | `DirtySet` entregue ao `document-engine` para o `CommitBatch`; marca limpo na confirmação | `raster-engine::dirty` | TD-006 |
| FR-007 | `Arc<TileData>` compartilhado entre o documento e os registros inversos do histórico | `raster-engine::buffer` | TD-002 |
| FR-008 | `Prefetcher` com janela ao redor da visão e direção do movimento | `raster-engine::prefetch` | TD-007 |
| FR-009 | Entrada `on_memory_pressure(level)` reduz o orçamento e executa remoção | `raster-engine::budget` | TD-003 |
| FR-010 | Segundo nível de cache: tile frio comprimido em zstd nível 3 | `raster-engine::cold` | TD-008 |
| NFR-001 | Teste de memória em R-A com 30 camadas preenchidas | `raster-engine` (`tests/`) | — |
| NFR-002 | Benchmarks de acerto e de leitura do viewport | `raster-engine` (`benches/`) | — |
| NFR-003 | Teste de estresse com remoção forçada e verificação de hash | `raster-engine` (`tests/`) | TD-004 |

## 3. Arquitetura

```
render-engine ──(TileSource)──► TileCache ──(TileStore)──► file-engine (SPEC-002)
brush-engine  ──(escreve)────►    │  ▲
history-engine ─(Arc de tiles)─►  │  └── leitura assíncrona de tiles removidos
                                  └──── DirtySet ──► document-engine ──► CommitBatch
```

Estados de um tile no cache:

```
ausente ─► carregando ─► limpo ◄──┐
                          │       │ commit confirmado
                          ▼       │
                        sujo ─────┘     limpo ─► removido (LRU)
(fixado: visível, em traço ou em operação; não removível)
```

## 4. Modelo de dados

```rust
pub struct TileCache { budget: MemoryBudget, tiles: HashMap<TileKey, CacheEntry>, lru: LruList, store: Arc<dyn TileStore> }

pub struct CacheEntry { data: Arc<TileData>, state: TileState, pins: u32, bytes: u32 }
pub enum TileState { Loading, Clean, Dirty }

pub struct MemoryBudget { limit_bytes: u64, cpu_bytes: u64, gpu_estimate_bytes: u64 }
```

`TileKey` é (camada, col, row, nível de detalhe). `TileData` e `TileStore` pertencem ao `core-domain` (SPEC-001).

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum. O formato do arquivo (SPEC-002) e a interface `TileStore` (SPEC-001) não mudam; o cache é uma implementação interna. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `raster-engine` | `grid`, `buffer`, `budget`, `cache`, `dirty`, `prefetch`, `cold` | Novo |
| `core-domain` | Trait `TileStore` (consumo) | — |
| `file-engine` | Cache de leitura simples da SPEC-002 | Alterado (passa a usar o cache desta spec) |

## 7. Compatibilidade e migração

Não há formato nem protocolo persistido nesta spec. Os parâmetros hipotéticos (256×256, BLAKE3, zstd nível 3) seguem a DEC-007; se mudarem antes da aprovação do formato, o impacto está na SPEC-001 e na SPEC-002.

## 8. Decisões técnicas

### TD-001 — Grade esparsa
Mapa esparso de coordenadas para `TileRef`, sem alocar tiles transparentes.

### TD-002 — Conteúdo compartilhado
Tabela de conteúdo por hash com contagem de referências; histórico e documento apontam para o mesmo `Arc<TileData>`. Um tile só é liberado quando nenhuma referência resta.

### TD-003 — Orçamento em bytes
Orçamento único que soma a memória de CPU e a estimativa de GPU. A entrada `on_memory_pressure` reduz o limite temporariamente.

### TD-004 — LRU com exclusões
Lista LRU de tiles limpos; tiles sujos, visíveis ou fixados saem da lista de candidatos. O teste de estresse verifica que nenhum tile sujo é removido.

### TD-005 — Leitura assíncrona
Pedidos de releitura em uma fila de trabalho; o laço de quadros nunca bloqueia. Pedidos duplicados para o mesmo tile são fundidos.

### TD-006 — Write-back por commit
O cache não escreve em disco. Ele entrega o `DirtySet` ao `document-engine`, que monta o `CommitBatch`; a confirmação do commit marca os tiles como limpos (P-02).

### TD-007 — Pré-carga
Janela de um anel de tiles ao redor da visão, deslocada na direção do movimento, limitada a uma fração do orçamento livre.

### TD-008 — Camada fria comprimida
Opcional (Could): tiles limpos candidatos à remoção podem ir para um segundo nível comprimido antes de serem descartados; ativado só se a medição mostrar ganho.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Contenção de bloqueio entre pintura, render e leitura assíncrona | Estruturas por camada e medição no benchmark |
| Orçamento subestima a memória de GPU | Fator de segurança e medição no spike (a) |
| Muitos tiles sujos antes do commit | Commit antecipado por limite (Q-003 da requirements) |
