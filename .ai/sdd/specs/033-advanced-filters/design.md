# SPEC-033: Filtros avançados — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

Os filtros avançados estendem a interface de filtros. A camada de ajuste é um nó que, na composição, aplica um filtro ao resultado dos nós abaixo, com parâmetros guardados e editáveis.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Novos filtros sobre a interface `Filter` | `render-engine::filters`, `raster-engine::filters` | TD-001 |
| FR-002 | Nó `AdjustmentLayer` composto no render | `scene-engine`, `render-engine` | TD-002 |
| FR-003 | Operações do histórico sobre o nó de ajuste | `document-engine::composition` | TD-003 |
| FR-004 | Parâmetros guardados no nó de ajuste | `scene-engine` | TD-002 |
| NFR-001 | Cache de composição e passes combinados | `render-engine` | — |

## 3. Arquitetura

```
Filtro (GPU) ──► prévia / aplicação destrutiva (SPEC-014)
AdjustmentLayer (nó) ──► render-engine: filtro aplicado ao resultado abaixo
```

## 4. Modelo de dados

`AdjustmentLayer { filter: FilterId, params: Params }` como variante de `NodeKind`.

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Tipo de nó de ajuste | `contracts/document-format/scene.json` | Novo tipo de nó; exige Change Request. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `scene-engine` | `AdjustmentLayer` | Alterado |
| `render-engine` | `filters` | Alterado |

## 7. Compatibilidade e migração

Se aprovado antes do formato v1.0.0, entra no schema inicial; depois, exige novo `schema_version` e migração.

## 8. Decisões técnicas

### TD-001 — Filtros sobre a estrutura existente
Mesma interface e referência em CPU.

### TD-002 — Nó de ajuste
Composto no render com cache.

### TD-003 — Operações do histórico
Editar, ocultar, mascarar e remover.

### TD-004 — Filtro inteligente
Parâmetros preservados.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Contrato da cena | Change Request cedo |
