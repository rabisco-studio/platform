# SPEC-031: CMYK — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O `color-engine` compõe a transformação de prova (trabalho, CMYK e monitor) e a conversão de exportação. O render aplica a transformação de prova como LUT na GPU; o exportador grava TIFF e PDF com o perfil.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Transformação de exibição composta (trabalho para CMYK para monitor) | `color-engine`, `render-engine` | TD-001 |
| FR-002 | Máscara de gamut calculada na prova | `color-engine`, `render-engine` | TD-001 |
| FR-003 | Codificador TIFF e conversão pelo `color-engine` | `document-engine::interop` | TD-002 |
| FR-004 | Extensão do exportador de PDF da SPEC-013 | `document-engine::interop` | TD-003 |
| FR-005 | Conversão pelo `color-engine` com o perfil embutido ou padrão | `color-engine`, `document-engine::interop` | TD-004 |
| FR-006 | Biblioteca de perfis do usuário; perfis incluídos com licença verificada | `color-engine` | TD-005 |
| NFR-001 | Transformação por LUT em GPU | `render-engine` | — |
| NFR-002 | Teste contra referência | `color-engine` | — |

## 3. Arquitetura

```
Documento RGB ──► conversão para CMYK (perfil e intenção) ──► prova (LUT) na tela
Documento RGB ──► conversão ──► TIFF ou PDF em CMYK com ICC
```

## 4. Modelo de dados

`ProofSettings { profile: IccProfile, intent: Intent, black_point_compensation: bool }`

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum contrato novo no escopo recomendado (a); a opção (b) exigiria mudança de formato. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `color-engine` | prova de cor e conversões CMYK | Alterado |
| `document-engine` | `interop` (TIFF e PDF em CMYK) | Alterado |

## 7. Compatibilidade e migração

No escopo (a), não há mudança de formato; na opção (b), nova versão de schema e migração.

## 8. Decisões técnicas

### TD-001 — Prova por LUT
Transformação composta em GPU.

### TD-002 — Alerta de gamut
Máscara calculada junto com a prova.

### TD-003 — TIFF
Codificador com perfil embutido.

### TD-004 — PDF em CMYK
Extensão do exportador.

### TD-005 — Importação CMYK
Conversão com perfil.

### TD-006 — Perfis
Do usuário e incluídos com licença.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Q-001 sem resposta | Decidir antes de `requirements:approved` |
