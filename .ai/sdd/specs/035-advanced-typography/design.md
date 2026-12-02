# SPEC-035: Tipografia avançada — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

A tipografia avançada estende o modelo de texto da SPEC-011 com recursos OpenType, eixos variáveis, layouts sobre caminho e estilos nomeados, sempre no core.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Lista de recursos por `TextRun` aplicada no layout | `vector-engine::text` | TD-001 |
| FR-002 | Eixos como atributos do trecho | `vector-engine::text` | TD-002 |
| FR-003 | Layout sobre caminho e área de forma arbitrária | `vector-engine::text` | TD-003 |
| FR-004 | Estilos nomeados e resolução em cascata | `vector-engine::text` | TD-004 |
| FR-005 | Consulta de glifos da fonte e inserção | `vector-engine::text` | TD-005 |
| NFR-001 | Layout incremental e cache de glifos | `vector-engine::text` | — |

## 3. Arquitetura

```
TextObject ──► estilos (cascata) ──► layout (OpenType, eixos) ──► caminho/forma ──► glifos ──► VectorDrawList
```

## 4. Modelo de dados

`TextRun` ganha `features: Vec<OtFeature>` e `axes: Vec<(Tag, f32)>`; `ParagraphStyle` e `CharacterStyle` nomeados.

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Atributos de texto | `contracts/document-format/scene.json` | Possível: recursos, eixos e estilos; exige Change Request. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `vector-engine` | `text` | Alterado |

## 7. Compatibilidade e migração

Se aprovado antes do v1.0.0, entra no schema inicial; depois, exige novo `schema_version` e migração.

## 8. Decisões técnicas

### TD-001 — Recursos por trecho
Aplicados no layout.

### TD-002 — Eixos variáveis
Atributos do trecho.

### TD-003 — Texto em caminho e em forma
Layout sobre geometria.

### TD-004 — Estilos nomeados
Resolução em cascata.

### TD-005 — Painel de glifos
Consulta da fonte.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Contrato de texto não aprovado | Depende da SPEC-011 Q-001 |
