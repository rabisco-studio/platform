# SPEC-009: Paths, Bézier, preenchimentos e transformação — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O `vector-engine` guarda caminhos e pinturas em tipos próprios, edita-os por operações do histórico e os converte em uma `VectorDrawList` com tolerância adaptada ao zoom. O render só vê triângulos e pintura.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | `Path` com `Segment` e validação de coordenadas finitas | `vector-engine::path` | TD-001 |
| FR-002 | `PenTool` implementa a interface `Tool` de `core-domain` | `vector-engine::pen` | TD-002 |
| FR-003 | Edição por operações de ponto sobre o `Path`, com teste de acerto (hit test) | `vector-engine::edit` | TD-003 |
| FR-004 | `Paint` (Solid, LinearGradient, RadialGradient) com paradas interpoladas no espaço de mesclagem | `vector-engine::paint` | TD-004 |
| FR-005 | Transformação afim na `VectorObject`; operação de lote para seleção múltipla | `vector-engine::transform`, `history-engine` | TD-005 |
| FR-006 | Tesselação com tolerância ligada à escala da visão; cache por objeto | `vector-engine::tessellate` | TD-006 |
| FR-007 | Índice espacial simples por objeto e teste de distância à curva | `vector-engine::hit` | TD-003 |
| NFR-001 | Tesselação incremental e cache por objeto | `vector-engine::tessellate` | — |
| NFR-002 | Re-tesselar só o objeto editado | `vector-engine`, `render-engine` | — |

## 3. Arquitetura

```
Pen / edição ──► Path + Paint ──► operações (history-engine)
Path ──► tesselação (tolerância pelo zoom) ──► VectorDrawList ──► render-engine
```

## 4. Modelo de dados

```rust
pub enum Segment { MoveTo(Pt), LineTo(Pt), QuadTo(Pt, Pt), CubicTo(Pt, Pt, Pt), Close }
pub struct Path { pub subpaths: Vec<Vec<Segment>> }
pub enum Paint { Solid(Color), Linear(Gradient), Radial(Gradient) }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Forma vetorial | `contracts/document-format/scene.json` | Nenhuma no escopo mínimo; campos novos de gradiente ou de pontos exigem Change Request. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `vector-engine` | `path`, `pen`, `edit`, `paint`, `transform`, `tessellate`, `hit` | Novo |

## 7. Compatibilidade e migração

Não há migração: o formato da forma `path` é o já definido pela SPEC-001.

## 8. Decisões técnicas

### TD-001 — Tipos próprios sobre biblioteca de curvas
A API pública usa `Path` e `Paint`; a biblioteca fica interna.

### TD-002 — Pen como `Tool`
A ferramenta usa a interface `Tool` do `core-domain`, como as demais ferramentas.

### TD-003 — Edição por pontos
Cada gesto gera uma operação com a inversa dos pontos alterados.

### TD-004 — Gradiente no espaço do documento
Paradas convertidas pelo `color-engine` antes da interpolação.

### TD-005 — Transformação de lote
Uma operação composta para a seleção múltipla.

### TD-006 — Tesselação adaptativa
Tolerância proporcional ao inverso do zoom; cache invalidado por versão do objeto.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Dependência de biblioteca externa | Camada de isolamento e testes de conformância próprios |
