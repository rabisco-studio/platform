# SPEC-036: Painéis personalizáveis — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O layout é uma árvore de acoplamento serializável; atalhos são um mapa editável. Ambos são preferências do usuário, locais e sincronizáveis.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Modelo de layout em árvore de acoplamento | Cliente (biblioteca de layout) | TD-001 |
| FR-002 | Perfis de layout serializados | Cliente | TD-002 |
| FR-003 | Mapa de atalhos editável com verificação de conflito | Cliente | TD-003 |
| FR-004 | Preferências sincronizadas (SPEC-018) e arquivo de exportação | Cliente; `identity` | TD-004 |
| NFR-001 | Layout serializado simples | Cliente | — |

## 3. Arquitetura

```
Layout (árvore de painéis) + atalhos ──► preferências locais ──► sincronização opcional (SPEC-018)
```

## 4. Modelo de dados

Árvore de painéis e mapa de atalhos serializados em JSON nas preferências.

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum contrato novo; usa as preferências da SPEC-018. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| — | Camada de interface; nenhum crate Rust | Novo (cliente) |

## 7. Compatibilidade e migração

Layouts versionados; layouts antigos migram ou voltam ao padrão.

## 8. Decisões técnicas

### TD-001 — Árvore de acoplamento
Modelo serializável.

### TD-002 — Perfis
Layouts com nome.

### TD-003 — Atalhos
Mapa editável com verificação de conflito.

### TD-004 — Sincronização
Pelas preferências da SPEC-018.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Layout corrompido | Voltar ao padrão |
