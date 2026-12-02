# SPEC-037: Acessibilidade e internacionalização — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

A interface usa árvore semântica, tokens de acessibilidade, catálogos de mensagens e uma camada de unidades. O canvas tem alternativa estrutural por lista de camadas e propriedades.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Árvore semântica e lista de camadas acessível | Cliente (interface) | TD-001 |
| FR-002 | Tokens de acessibilidade e preferências | Cliente (interface) | TD-002 |
| FR-003 | Catálogos de mensagens e biblioteca de internacionalização | Cliente (interface) | TD-003 |
| FR-004 | Formatação pela biblioteca de internacionalização | Cliente (interface) | TD-004 |
| FR-005 | Camada de unidades com conversão por DPI | Cliente (interface); `document-engine` | TD-005 |
| FR-006 | Layout bidirecional e fontes de reserva | Cliente (interface) | TD-006 |
| NFR-001 | Roteiro de testes de acessibilidade | Cliente (interface) | — |
| NFR-002 | Verificação automática | Cliente (interface) | — |

## 3. Arquitetura

```
Interface ──► semântica (leitor de tela), tokens de acessibilidade, catálogos i18n, unidades
Documento (DPI) ──► conversão de unidades
```

## 4. Modelo de dados

Catálogos de mensagens (ARB ou equivalente) por idioma; `Unit { Px, Mm, Cm, In, Pt }` com conversão por DPI.

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum contrato público. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `document-engine` | Conversão de unidades (apoio) | Alterado |

## 7. Compatibilidade e migração

Catálogos versionados com a interface.

## 8. Decisões técnicas

### TD-001 — Árvore semântica
Rótulos, papéis e estados em todos os controles.

### TD-002 — Alto contraste e escala
Tokens e preferências.

### TD-003 — Catálogos de mensagens
Texto externalizado e trocável em tempo de execução.

### TD-004 — Convenções regionais
Pela biblioteca de internacionalização.

### TD-005 — Unidades
Conversão por DPI.

### TD-006 — Escrita bidirecional
Layout e fontes de reserva.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Idiomas de lançamento indefinidos | Q-001 respondida pelo PO |
