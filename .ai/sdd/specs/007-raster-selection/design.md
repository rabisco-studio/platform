# SPEC-007: Seleção e transformação de regiões — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

A seleção é uma máscara esparsa de 8 bits em `raster-engine`. As ferramentas a consultam como entrada do carimbo. A transformação cria um buffer flutuante, reamostra por tile ao confirmar e grava o resultado como uma operação composta do histórico.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | `SelectionMask` esparsa por tiles de 8 bits; rasterização das formas com antialias | `raster-engine::selection` | TD-001 |
| FR-002 | Operações de máscara por tile (máximo, mínimo, diferença) | `raster-engine::selection` | TD-001 |
| FR-003 | Máscara de seleção entregue às ferramentas como entrada do carimbo; sem seleção, cobertura total | `raster-engine::selection`, `brush-engine` | TD-002 |
| FR-004 | Seleção flutuante em buffer temporário; commit gera `CommitBatch` e operação composta | `raster-engine::transform`, `history-engine` | TD-003 |
| FR-005 | Preenchimento por inundação em tiles, com distância de cor no espaço de trabalho | `raster-engine::selection` | TD-004 |
| FR-006 | Operações morfológicas e desfoque na máscara | `raster-engine::selection` | TD-004 |
| FR-007 | Cópia do conteúdo mascarado para a área de transferência interna; colar cria camada | `raster-engine::transform` | TD-003 |
| NFR-001 | Prévia na GPU com a textura da seleção flutuante | `render-engine` | — |
| NFR-002 | Reamostragem por tile em segundo plano | `raster-engine::transform` | — |

## 3. Arquitetura

```
ferramentas (pincel, borracha) ──► SelectionMask (cobertura)
Seleção flutuante ──► prévia (render-engine) ──► confirmar ──► CommitBatch ──► history-engine
```

## 4. Modelo de dados

```rust
pub struct SelectionMask { tiles: HashMap<(u32, u32), Box<[u8; 256 * 256]>> }
pub enum SelectMode { Replace, Add, Subtract, Intersect }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum. A seleção não é persistida; a operação de transformação usa os tipos já definidos na SPEC-003. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `raster-engine` | `selection`, `transform` | Novo |
| `brush-engine` | Consumo da máscara de seleção | Alterado |

## 7. Compatibilidade e migração

Não há formato nem protocolo persistido nesta spec.

## 8. Decisões técnicas

### TD-001 — Máscara esparsa
Tiles de 8 bits criados só onde há seleção.

### TD-002 — Consulta pelas ferramentas
A cobertura entra no carimbo como multiplicador; sem seleção, cobertura total.

### TD-003 — Seleção flutuante
Buffer temporário até a confirmação; Esc cancela sem tocar os tiles.

### TD-004 — Operações morfológicas
Implementadas por tile com borda de um raio, para o resultado não depender da divisão em tiles.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Artefatos nas bordas de tiles em operações morfológicas | Borda de raio; testes com seleção cruzando tiles |
