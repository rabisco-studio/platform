# SPEC-023: Compartilhamento e permissões — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O módulo `sharing` guarda papéis, convites e links, e fornece o `Authorizer` único. A revogação publica um evento interno que invalida caches e encerra sessões. Tudo é auditado.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Matriz de papéis e permissões por documento | `sharing` | TD-001 |
| FR-002 | Convite com token e fluxo de cadastro posterior | `sharing` | TD-002 |
| FR-003 | Aceite autenticado com verificação de e-mail | `sharing` | TD-002 |
| FR-004 | API de gestão de membros com verificação de permissão | `sharing` | TD-003 |
| FR-005 | `Authorizer` consultado por todos os módulos; decisão auditada | `sharing`, `identity` | TD-004 |
| FR-006 | Invalidação por evento interno e validade curta das URLs | `sharing`, `sync` | TD-005 |
| FR-007 | Token aleatório de 128 bits; acesso anônimo apenas de leitura | `sharing` | TD-006 |
| FR-008 | Eventos de auditoria e lista de acesso | `sharing`, `platform` | TD-007 |
| FR-009 | Operação transacional de troca de proprietário | `sharing` | TD-003 |
| NFR-001 | Evento de invalidação e cache curto | `sharing` | — |
| NFR-002 | Cache por sessão com invalidação | `sharing`, `identity` | — |

## 3. Arquitetura

```
Convite/link ──► sharing ──► permissões por documento
sync, blobs, collab, comments, documents ──► Authorizer (decisão e auditoria)
```

## 4. Modelo de dados

```java
public enum Role { OWNER, EDITOR, COMMENTER, VIEWER }
public record Membership(UUID documentId, UUID userId, Role role, UUID grantedBy, Instant at) {}
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| API de compartilhamento | `contracts/api/sharing.yaml` | Novo contrato OpenAPI. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| — | Backend Java: `com.rabisco.platform.sharing` | Novo (backend) |

## 7. Compatibilidade e migração

Esquema por migrações; papéis e convites versionados pela API.

## 8. Decisões técnicas

### TD-001 — Matriz de papéis
Tabela de permissões por papel, testada.

### TD-002 — Convites
Token de uso único vinculado ao e-mail verificado.

### TD-003 — Gestão de membros
Restrita a quem pode compartilhar.

### TD-004 — Autorização única
`Authorizer` central.

### TD-005 — Revogação
Evento interno e validade curta.

### TD-006 — Links
Token forte, leitura apenas.

### TD-007 — Auditoria
Todos os eventos de permissão.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Cache de autorização desatualizado | Invalidação por evento e testes de revogação |
