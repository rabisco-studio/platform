# SPEC-034: Vetorização de raster — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O módulo de rastreamento quantiza a imagem, segmenta regiões, extrai contornos e ajusta curvas Bézier dentro de uma tolerância. O resultado vira uma camada vetorial comum por uma operação composta.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Pipeline de quantização, segmentação e rastreamento de contornos | `vector-engine::trace` | TD-001 |
| FR-002 | Parâmetros com prévia em baixa resolução | `vector-engine::trace` | TD-002 |
| FR-003 | Ajuste de curvas Bézier com tolerância | `vector-engine::trace` | TD-003 |
| FR-004 | Operação composta que cria a camada vetorial | `document-engine::composition` | TD-004 |
| FR-005 | Tarefa assíncrona com cancelamento | `vector-engine::trace` | TD-005 |
| NFR-001 | Processamento em segundo plano por regiões | `vector-engine::trace` | — |

## 3. Arquitetura

```
Raster ──► quantização ──► segmentação ──► contornos ──► ajuste de curvas ──► Path(s) ──► camada vetorial
```

## 4. Modelo de dados

`TraceParams { mode, threshold, detail, smoothing, colors, max_error }`

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum contrato novo; o resultado usa os tipos vetoriais da SPEC-009. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `vector-engine` | `trace` | Novo |

## 7. Compatibilidade e migração

Não há formato novo.

## 8. Decisões técnicas

### TD-001 — Pipeline de rastreamento
Implementação própria ou biblioteca com licença verificada.

### TD-002 — Prévia
Em resolução reduzida.

### TD-003 — Ajuste de curvas
Tolerância configurável.

### TD-004 — Resultado como operação
Camada vetorial nova; origem intacta.

### TD-005 — Segundo plano
Tarefa cancelável.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Licença dos algoritmos | Verificação antes de adotar |
