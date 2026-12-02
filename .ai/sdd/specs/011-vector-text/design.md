# SPEC-011: Texto vetorial editável — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O texto é um objeto vetorial com trechos estilizados. O layout é feito por uma biblioteca isolada; os glifos viram contornos tesselados e desenhados pelo mesmo caminho vetorial. As fontes embutidas ficam em `assets`.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | `TextObject` com `Vec<TextRun>`; edição por cursor sobre o modelo | `vector-engine::text` | TD-001 |
| FR-002 | Atributos por `TextRun`; layout por biblioteca de texto isolada | `vector-engine::text` | TD-002 |
| FR-003 | Glifos convertidos em caminhos e tesselados; cache por glifo e escala | `vector-engine::text` | TD-003 |
| FR-004 | Fontes em `assets` por hash; verificação das flags de licença de incorporação; mapa de fontes de reserva | `vector-engine::text`, `file-engine` | TD-004 |
| FR-005 | Conversão glifo a glifo para `Path` | `vector-engine::text` | TD-005 |
| FR-006 | Enumeração de fontes do sistema atrás de uma interface | `vector-engine::text` | TD-006 |
| NFR-001 | Layout incremental por parágrafo e cache de glifos | `vector-engine::text` | — |

## 3. Arquitetura

```
TextObject ──► layout (biblioteca isolada) ──► glifos (caminhos) ──► tesselação ──► VectorDrawList
Fontes: sistema ou assets embutidos (hash)
```

## 4. Modelo de dados

```rust
pub struct TextObject { pub runs: Vec<TextRun>, pub frame: TextFrame }
pub struct TextRun { pub text: String, pub font: FontRef, pub size: f32, pub color: Color, pub tracking: f32 }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Forma de texto | `contracts/document-format/scene.json` | Possível (Q-001): novo tipo de forma `text`; exige Change Request. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `vector-engine` | `text` | Novo |
| `file-engine` | Armazenamento de fontes em `assets` | Alterado |

## 7. Compatibilidade e migração

O tipo `text`, se aprovado antes do formato v1.0.0, entra no schema inicial; depois dele exige novo `schema_version` e migração (SPEC-002 T-010).

## 8. Decisões técnicas

### TD-001 — Modelo de texto
Trechos com atributos; edição por cursor sobre o modelo, independente da interface.

### TD-002 — Layout isolado
A biblioteca de layout fica atrás de uma interface própria.

### TD-003 — Glifos como caminhos
Reaproveitam a tesselação da SPEC-009, com cache por glifo.

### TD-004 — Fontes embutidas
Gravadas em `assets` por hash, se a licença permitir.

### TD-005 — Conversão para contornos
Cada glifo vira um `Path`; operação composta.

### TD-006 — Enumeração de fontes
Interface implementada por plataforma, fora do core.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Q-001 sem resposta | Decidir antes do `design:approved` |
