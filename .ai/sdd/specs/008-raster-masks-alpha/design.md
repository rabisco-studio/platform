# SPEC-008: Máscaras raster, transparência e máscaras de grupo — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

A máscara raster é um conjunto de tiles de cobertura associado ao nó. O pincel recebe o alvo (conteúdo ou máscara). O render multiplica o alfa do nó (ou do grupo isolado) pela máscara. As operações de máscara viram operações do histórico.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Máscara como `MaskData` raster com tiles de cobertura; modo "editar máscara" redireciona o alvo do pincel | `raster-engine::mask` | TD-001 |
| FR-002 | Operações do histórico sobre `MaskData`; aplicar gera novo conteúdo de tiles | `raster-engine::mask`, `history-engine` | TD-002 |
| FR-003 | Alfa nativo no formato de pixel (SPEC-015); fundo xadrez no passe final | `render-engine::present` | TD-003 |
| FR-004 | Flag `alpha_locked` na camada; o carimbo preserva o alfa de destino | `brush-engine`, `scene-engine` | TD-003 |
| FR-005 | Máscara aplicada ao resultado do grupo isolado (SPEC-004 FR-004) | `render-engine::group` | TD-004 |
| FR-006 | Conversão entre `SelectionMask` e tiles de máscara | `raster-engine::mask` | TD-002 |
| FR-007 | Flag `linked` na máscara; transformação aplicada às duas | `scene-engine` | TD-001 |
| NFR-001 | Mesmo caminho do carimbo, com destino na máscara | `brush-engine` | — |

## 3. Arquitetura

```
Pincel ──► alvo: conteúdo | máscara (MaskData)
render-engine: resultado do nó (ou do grupo isolado) × cobertura da máscara
```

## 4. Modelo de dados

```rust
pub struct MaskData { pub kind: MaskKind, pub enabled: bool, pub inverted: bool, pub linked: bool }
pub enum MaskKind { Raster(TileGrid), Vector(ShapeRef) }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| `scene.json` e tile | `contracts/document-format/scene.json` | Possível: campos `enabled`, `inverted`, `linked` da máscara e, se Q-001 for aprovada, uma variante de tile de um canal. Exige Change Request. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `raster-engine` | `mask` | Novo |
| `brush-engine` | Alvo do carimbo e alfa travado | Alterado |
| `render-engine` | `group`, `present` | Alterado |

## 7. Compatibilidade e migração

Se os campos da máscara ou o tile de canal único forem aprovados antes do formato v1.0.0, entram no schema inicial; depois dele, exigem novo `schema_version` e migração (SPEC-002 T-010).

## 8. Decisões técnicas

### TD-001 — Alvo do pincel
O pincel recebe um alvo (`Content` ou `Mask`); a mesma máquina de carimbo serve às duas.

### TD-002 — Aplicar máscara
Multiplica o alfa dos tiles pelo valor da máscara e descarta a máscara, em uma operação composta.

### TD-003 — Alfa travado
O carimbo preserva o alfa do destino e mistura apenas a cor.

### TD-004 — Fundo xadrez
Desenhado no passe final, fora do espaço de mesclagem do documento.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Formato de tile de máscara indefinido (Q-001) | Decidir antes de `design:approved` |
