# SPEC-032: Editor de pincéis e mistura úmida — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O editor opera sobre o contrato de pincel e usa o `StrokeEngine` para a prévia. A mistura úmida mantém campos de água e pigmento em GPU na região ativa e grava o resultado nos tiles ao secar.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Editor sobre `BrushDefinition` com validação | `brush-engine`, interface | TD-001 |
| FR-002 | Prévia sobre `StrokeEngine` em tela dedicada | `brush-engine` | TD-002 |
| FR-003 | Importação com conversão para tiles de textura | `brush-engine` | TD-003 |
| FR-004 | Camada de simulação em GPU com campos de água e pigmento | `brush-engine`, `render-engine` | TD-004 |
| FR-005 | Pacote com `brush.json`, texturas e hash | `brush-engine` | TD-005 |
| NFR-001 | Simulação limitada à região ativa | `brush-engine`, `render-engine` | — |
| NFR-002 | Prévia incremental | `brush-engine` | — |

## 3. Arquitetura

```
Editor ──► BrushDefinition (schema) ──► StrokeEngine (prévia)
Mistura úmida: campos de água e pigmento (GPU) ──► ao secar: tiles
```

## 4. Modelo de dados

Campos de simulação: `WetField { water: Texture, pigment: Texture }` na região ativa.

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Definição de pincel | `contracts/brush-definition/brush.json` | Possível: parâmetros de umidade e de secagem; exige Change Request. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `brush-engine` | editor, prévia, simulação úmida | Alterado |

## 7. Compatibilidade e migração

Parâmetros novos seguem o versionamento do `brush.json`.

## 8. Decisões técnicas

### TD-001 — Editor sobre o schema
Validação pelo contrato.

### TD-002 — Prévia no motor real
Sem segundo caminho de render.

### TD-003 — Texturas importadas
Convertidas a tiles de textura.

### TD-004 — Simulação limitada
Apenas na região ativa.

### TD-005 — Pacotes
Com hash de integridade.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Parâmetros úmidos fora do contrato | Change Request no design |
