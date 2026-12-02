# SPEC-017: Mistura de cores básica (smudge) — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O smudge é um tipo de pincel do `brush-engine`. A cada dab, o shader mistura a cor carregada com a cor sob o pincel e deposita o resultado. A força vem da dinâmica de pressão e a mistura acontece no espaço do documento.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Pincel `smudge` com buffer de cor carregada por traço | `brush-engine::smudge` | TD-001 |
| FR-002 | Dinâmica de entrada do `DynamicsEngine` aplicada à força de mistura | `brush-engine::smudge` | TD-002 |
| FR-003 | Mistura com conversões de `color-engine` | `brush-engine`, `color-engine` | TD-003 |
| FR-004 | Opção `sample_all_layers` com leitura da composição | `brush-engine::smudge` | TD-004 |
| NFR-001 | Mesmo caminho de GPU do carimbo (SPEC-005) | `brush-engine` | — |

## 3. Arquitetura

```
StrokeEngine ──► dab ──► shader smudge ──► (cor carregada × cor sob o pincel) ──► tile
```

## 4. Modelo de dados

```rust
pub struct SmudgeState { carried: [f32; 4], strength: f32 }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| `brush.json` | `contracts/brush-definition/brush.json` | Possível: parâmetros de intensidade e de amostragem; exige Change Request se não existirem. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `brush-engine` | `smudge` | Novo |

## 7. Compatibilidade e migração

O parâmetro novo no contrato, se houver, segue o versionamento do `brush.json`.

## 8. Decisões técnicas

### TD-001 — Cor carregada
O traço mantém um vetor de cor que se mistura a cada dab.

### TD-002 — Força por dinâmica
A pressão modula a força pela mesma curva dos demais parâmetros.

### TD-003 — Mistura no espaço do documento
Conversão para o espaço de mesclagem antes de misturar.

### TD-004 — Amostragem opcional
Leitura da composição em vez da camada ativa, quando solicitado.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Parâmetros fora do contrato | Change Request no design |
