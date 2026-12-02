# SPEC-010: Formas, contornos e operações booleanas — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

A forma paramétrica deriva um `Path` (SPEC-009). O contorno gera geometria própria a partir do caminho e do `Stroke`. As booleanas operam sobre caminhos e devolvem um caminho.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | `Shape` paramétrica com conversão para `Path` | `vector-engine::shapes` | TD-001 |
| FR-002 | Edição por parâmetro; conversão explícita para `Path` | `vector-engine::shapes` | TD-001 |
| FR-003 | `Stroke` e tesselação do contorno | `vector-engine::stroke` | TD-002 |
| FR-004 | Padrão de traços sobre o comprimento do caminho; padrão como textura repetida | `vector-engine::stroke` | TD-003 |
| FR-005 | Operações booleanas atrás de uma interface própria | `vector-engine::boolean` | TD-004 |
| FR-006 | Resultado entregue como `Path`; casos degenerados devolvem erro tipado | `vector-engine::boolean` | TD-004 |
| NFR-001 | Operação fora do laço de quadros, em segundo plano | `vector-engine::boolean` | — |

## 3. Arquitetura

```
Shape (parâmetros) ──► Path ──► Stroke ──► VectorDrawList
Shapes A, B ──► boolean ──► Path
```

## 4. Modelo de dados

```rust
pub enum Shape { Rect { w: f32, h: f32, radius: f32 }, Ellipse { rx: f32, ry: f32 }, Polygon { sides: u32, r: f32 }, Star { points: u32, r_out: f32, r_in: f32 }, Line { to: Pt } }
pub struct Stroke { width: f32, cap: Cap, join: Join, miter_limit: f32, dash: Vec<f32> }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Forma e contorno | `contracts/document-format/scene.json` | Possível: raio de canto, tracejado e padrão; exige Change Request. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `vector-engine` | `shapes`, `stroke`, `boolean` | Novo |

## 7. Compatibilidade e migração

Campos novos no contrato, se aprovados antes do v1.0.0, entram no schema inicial.

## 8. Decisões técnicas

### TD-001 — Forma paramétrica
Deriva o caminho sob demanda; cache invalidado por parâmetro.

### TD-002 — Contorno
Geometria gerada a partir do caminho e do `Stroke`.

### TD-003 — Tracejado
Padrão aplicado ao comprimento do caminho.

### TD-004 — Booleanas
Interface própria `BooleanOps` com implementação externa ou interna a decidir pela avaliação de licença.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Robustez numérica das booleanas | Corpus de casos degenerados |
