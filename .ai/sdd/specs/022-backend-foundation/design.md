# SPEC-022: Fundação do backend: segurança, observabilidade, privacidade, escalabilidade — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

Um único aplicativo Spring Boot com módulos de fronteira verificada. Segurança de transporte e repouso, auditoria separada, OpenTelemetry e casos de uso de privacidade são comuns a todos os módulos. A fila de tarefas usa o banco relacional.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Spring Boot com verificação de arquitetura no CI; sessões e estado fora do processo | Backend (`platform`) | TD-001 |
| FR-002 | Terminação de TLS e cabeçalhos configurados na aplicação e na borda | Backend (`platform`) | TD-002 |
| FR-003 | Criptografia gerenciada do provedor com chaves por ambiente; segredos injetados em tempo de execução | Backend (`platform`) | TD-003 |
| FR-004 | Filtros de limite de taxa e de tamanho; validação gerada dos contratos OpenAPI | Backend (`platform`) | TD-004 |
| FR-005 | Armazenamento de auditoria com escrita apenas por anexação e retenção distinta | Backend (`platform`) | TD-005 |
| FR-006 | Instrumentação OpenTelemetry e endpoints de saúde por módulo | Backend (`platform`) | TD-006 |
| FR-007 | Casos de uso de privacidade por módulo; região por workspace; DPIA antes do R2 | Backend (`platform`) | TD-007 |
| FR-008 | Fila apoiada no banco relacional (RabbitMQ adiado) | Backend (`platform`) | TD-008 |
| FR-009 | Teste de carga no CI noturno e metas por etapa de crescimento | Backend (`platform`) | TD-009 |
| FR-010 | URLs de download compatíveis com CDN; configuração por ambiente | Backend (`platform`) | TD-009 |
| NFR-001 | Teste de segurança no CI | Backend (`platform`) | — |
| NFR-002 | Gate de lançamento do R2 | Governança | — |
| NFR-003 | Teste de carga por etapa | Backend (`platform`) | — |

## 3. Arquitetura

```
Clientes ──HTTPS──► borda (TLS, limites) ──► módulos: identity | documents | blobs | sync
platform: auditoria, observabilidade, privacidade, fila de tarefas
PostgreSQL (metadados) + object storage (blobs)
```

## 4. Modelo de dados

```java
public record AuditEvent(Instant at, String actor, String action, String subject, String outcome) {}
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Convenções de API | `contracts/README.md` | Convenções de erro, paginação e idempotência para todos os módulos; definidas no design. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| — | Backend Java; nenhum crate Rust | Novo (backend) |

## 7. Compatibilidade e migração

Não há formato persistido de cliente; o esquema do banco relacional é versionado por migrações.

## 8. Decisões técnicas

### TD-001 — Módulos verificados
Teste de arquitetura impede dependências proibidas entre módulos.

### TD-002 — TLS e cabeçalhos
Configuração por ambiente; HSTS ativo.

### TD-003 — Repouso e segredos
Criptografia gerenciada; segredos fora do código.

### TD-004 — Proteção de API
Limites de taxa e de tamanho; validação pelo contrato.

### TD-005 — Auditoria separada
Armazenamento apenas por anexação, retenção própria.

### TD-006 — Observabilidade
OpenTelemetry e saúde por módulo.

### TD-007 — Privacidade
Casos de uso de direitos do titular; região por workspace.

### TD-008 — Fila no banco
Tarefas persistentes e idempotentes.

### TD-009 — Escala e CDN
Aplicação sem estado; CDN configurável.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Região e provedor indefinidos | Manter a aplicação agnóstica (S3-compatível) |
