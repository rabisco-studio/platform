# SPEC-025: Comentários e revisão — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O módulo `comments` guarda comentários e fios no PostgreSQL, com âncora por identificador de nó. Permissões vêm do `Authorizer`; a entrega em tempo real usa o canal da colaboração quando disponível.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Entidade `Comment` com âncora (nó e posição); permissão verificada pelo `Authorizer` | `comments` | TD-001 |
| FR-002 | Fios com estado resolvido ou aberto | `comments` | TD-002 |
| FR-003 | Menções validadas contra os membros; notificação por e-mail e na interface | `comments` | TD-003 |
| FR-004 | Âncora por identificador de nó com estado órfão | `comments` | TD-001 |
| FR-005 | Distribuição pelo canal da SPEC-024, quando existir; senão por consulta periódica | `comments` | TD-004 |
| NFR-001 | Índices por documento e paginação | `comments` | — |

## 3. Arquitetura

```
Cliente ──► comments (criar, responder, resolver) ──► PostgreSQL
comments ──► Authorizer (papel comentarista)
comments ──► canal em tempo real (SPEC-024) e notificações
```

## 4. Modelo de dados

```java
public record Comment(UUID id, UUID documentId, UUID threadId, UUID nodeId, float x, float y, UUID authorId, String body, Instant at, boolean orphan) {}
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| API de comentários | `contracts/api/comments.yaml` | Novo contrato OpenAPI. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| — | Backend Java: `com.rabisco.platform.comments` | Novo (backend) |

## 7. Compatibilidade e migração

Sem formato novo; esquema por migrações.

## 8. Decisões técnicas

### TD-001 — Entidade separada
Fora da cena e do formato `.rbsc`.

### TD-002 — Fios
Resolvidos ou abertos.

### TD-003 — Menções
Validadas contra membros.

### TD-004 — Âncora
Identificador do nó mais posição relativa.

### TD-005 — Entrega
Canal em tempo real quando disponível.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Comentários virem parte do arquivo | Change Request e promoção para anchored |
