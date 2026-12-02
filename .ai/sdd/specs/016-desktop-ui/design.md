# SPEC-016: Interface desktop (Flutter): painéis, atalhos, temas, tutoriais, biblioteca local — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O cliente Flutter é uma casca fina: apresenta estado, captura entrada e chama o core pela ponte. A biblioteca, os painéis, os atalhos e os temas são código de interface; edição, render, formato e histórico são do core.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Casca Flutter; canvas como textura entregue pela ponte | Cliente desktop (Flutter) | TD-001 |
| FR-002 | Ponte de eventos para o core; a interface só apresenta estado | Cliente desktop; `input-engine` | TD-002 |
| FR-003 | Tela de biblioteca sobre a API do core; exclusão com confirmação | Cliente desktop | TD-003 |
| FR-004 | Mapa de atalhos padrão por plataforma | Cliente desktop | TD-004 |
| FR-005 | Ordem de foco explícita e indicadores de foco | Cliente desktop | TD-004 |
| FR-006 | Tokens de tema e escolha persistida nas preferências locais | Cliente desktop | TD-005 |
| FR-007 | Layout responsivo por faixas de largura | Cliente desktop | TD-006 |
| FR-008 | Fluxo de primeira execução e dicas por contexto | Cliente desktop | TD-007 |
| FR-009 | Pipelines de build por plataforma | Cliente desktop | TD-008 |
| NFR-001 | Ponte de eventos sem cópias desnecessárias | Cliente desktop; ponte | — |
| NFR-002 | Teste automatizado de ordem de foco | Cliente desktop | — |

## 3. Arquitetura

```
Flutter (painéis, biblioteca, atalhos, temas) ──► ponte ──► core Rust
Eventos de ponteiro ──► input-engine
Textura do canvas (core) ──► área de desenho Flutter
```

## 4. Modelo de dados

Tipos de interface (estado de painéis, tema, atalhos) em Dart; nenhum tipo de domínio é redefinido: a ponte expõe os tipos gerados a partir do core.

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Ponte core e interface | `contracts/README.md` | A interface da ponte é derivada do core; mudanças seguem o fluxo de contratos (P-06). |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `document-engine` | API exposta à ponte | Alterado |

## 7. Compatibilidade e migração

Preferências locais têm versão própria; migração simples ao evoluir.

## 8. Decisões técnicas

### TD-001 — Casca fina
Nenhuma regra de domínio no Dart.

### TD-002 — Eventos por ponte
Eventos de ponteiro em lote, com carimbo de tempo, entregues ao `input-engine`.

### TD-003 — Biblioteca local
Lista e ações via API do core.

### TD-004 — Atalhos e foco
Mapa de atalhos e ordem de foco declarativos.

### TD-005 — Temas
Tokens de cor e tipografia; claro e escuro.

### TD-006 — Layout responsivo
Faixas de largura e painéis recolhíveis.

### TD-007 — Primeira execução
Fluxo curto, repetível e desativável.

### TD-008 — Build por plataforma
Pipelines separados por plataforma, incluindo Linux (Tier 1).

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Dependência do resultado do spike (b) | Não aprovar o design antes da ADR-003 |
