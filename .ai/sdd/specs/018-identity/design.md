# SPEC-018: Identidade e autenticação — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O módulo `identity` do monolito guarda usuários, credenciais, sessões e preferências no PostgreSQL. A validação de tokens e a autorização são oferecidas aos outros módulos por interfaces internas.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Fluxo de cadastro com token de verificação de uso único e expiração | `identity` | TD-001 |
| FR-002 | Argon2id com parâmetros ajustáveis; bloqueio progressivo | `identity` | TD-002 |
| FR-003 | JWT de acesso curto; renovação com rotação e detecção de reuso | `identity` | TD-003 |
| FR-004 | Fluxo OIDC com vinculação à conta existente por e-mail verificado | `identity` | TD-004 |
| FR-005 | Resposta uniforme e token de uso único | `identity` | TD-001 |
| FR-006 | API de perfil; exclusão como tarefa assíncrona auditada | `identity` | TD-005 |
| FR-007 | Registro de sessões e lista de revogação consultada na validação | `identity` | TD-003 |
| FR-008 | Documento de preferências com versão por chave | `identity` | TD-006 |
| FR-009 | Interface `Authorizer` com papéis e permissões; decisões auditadas | `identity`, `platform` | TD-007 |
| NFR-001 | Argon2id calibrado e operações assíncronas fora do caminho | `identity` | — |
| NFR-002 | Lista de revogação com cache curto | `identity` | — |
| NFR-003 | Teste de varredura de logs | `platform` | — |

## 3. Arquitetura

```
Cliente ──► identity (cadastro, login, OIDC, sessões, perfil, preferências)
Outros módulos ──► Authorizer (permissões) e validação de tokens
```

## 4. Modelo de dados

```java
public record Session(UUID id, UUID userId, String deviceName, Instant createdAt, Instant lastSeen, boolean revoked) {}
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| API de identidade | `contracts/api/identity.yaml` | Novo contrato OpenAPI; clientes gerados a partir dele. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| — | Backend Java: `com.rabisco.platform.identity` | Novo (backend) |

## 7. Compatibilidade e migração

Esquema versionado por migrações; tokens e contrato versionados pela API.

## 8. Decisões técnicas

### TD-001 — Fluxos de uso único
Verificação de e-mail e recuperação de senha usam tokens de uso único.

### TD-002 — Argon2id
Parâmetros calibrados para o hardware de produção.

### TD-003 — Tokens
Acesso curto e renovação rotativa com detecção de reuso.

### TD-004 — OIDC
Google e Apple como provedores; vinculação por e-mail verificado.

### TD-005 — Perfil e exclusão
Exclusão como tarefa assíncrona auditada.

### TD-006 — Preferências
Chave e valor versionados por chave.

### TD-007 — Autorização
Interface `Authorizer`, usada pela SPEC-023.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Dependência das políticas das lojas | Resolver DEC-006 antes do `design:approved` |
