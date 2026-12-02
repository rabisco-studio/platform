# SPEC-022: Fundação do backend: segurança, observabilidade, privacidade, escalabilidade — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Q-001 (região) respondida pelo PO em 2026-12-02; provedor segue adiado (DEC-005).
- [ ] DPIA iniciada com o modelo `docs/templates/privacy-impact-template.md`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| FR-005 | T-005 |
| FR-006 | T-006 |
| FR-007 | T-007 |
| FR-008 | T-008 |
| FR-009 | T-009 |
| FR-010 | T-009 |
| NFR-001 | T-002, T-003 |
| NFR-002 | T-007 |
| NFR-003 | T-009 |

## 3. Tarefas

### T-001 — Esqueleto do modular monolith
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** Nenhuma
**Checklist:**
- [ ] Projeto Spring Boot com módulos e pacote `com.rabisco.platform`
- [ ] Teste de arquitetura das fronteiras no CI
**AC:** O teste falha quando um módulo depende de outro proibido.
**Arquivos:** `backend/platform/pom.xml`
**Verificação:** `./mvnw test`

### T-002 — HTTPS, HSTS e cabeçalhos de segurança
**Requisito:** FR-002, NFR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Exigir TLS e HSTS
- [ ] Cabeçalhos de segurança e CORS restrito
**AC:** Conexão sem TLS é recusada; a varredura não aponta falhas.
**Arquivos:** `backend/platform/src/main/resources/application.yml`
**Verificação:** `./mvnw test`

### T-003 — Criptografia em repouso e gestão de segredos
**Requisito:** FR-003, NFR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Configurar criptografia gerenciada do banco e dos blobs
- [ ] Segredos injetados na execução
- [ ] Verificação de ausência de segredos no repositório
**AC:** Nenhum segredo no repositório; dados em repouso criptografados.
**Arquivos:** `backend/platform/docs/secrets.md`
**Verificação:** `./mvnw test`

### T-004 — Proteção contra abuso
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Limite de taxa por usuário e IP
- [ ] Limite de tamanho de requisição
- [ ] Validação a partir do contrato OpenAPI
**AC:** Excesso devolve 429; corpo acima do limite é rejeitado.
**Arquivos:** `backend/platform/src/main/java/com/rabisco/platform/platform/abuse/`
**Verificação:** `./mvnw test`

### T-005 — Trilha de auditoria separada
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Armazenamento apenas por anexação
- [ ] Retenção própria
- [ ] API interna `AuditLog.record`
**AC:** Eventos relevantes ficam registrados e não aparecem nos logs de aplicação.
**Arquivos:** `backend/platform/src/main/java/com/rabisco/platform/platform/audit/`
**Verificação:** `./mvnw test`

### T-006 — Observabilidade com OpenTelemetry e saúde
**Requisito:** FR-006
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Traces, métricas e logs
- [ ] Endpoints de saúde por módulo
- [ ] Definir os SLIs de sincronização da ADR-017
**AC:** Cada módulo emite traces e métricas; a saúde reflete as dependências.
**Arquivos:** `backend/platform/src/main/resources/otel.yml`
**Verificação:** `./mvnw test`

### T-007 — Direitos do titular, retenção e residência
**Requisito:** FR-007, NFR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, T-005
**Checklist:**
- [ ] Casos de uso de acesso, portabilidade, correção e exclusão
- [ ] Região por workspace
- [ ] Registro de base legal por tipo de dado
- [ ] DPIA concluída e arquivada
**AC:** Cada direito tem caso de uso testado; a DPIA está aprovada.
**Arquivos:** `backend/platform/src/main/java/com/rabisco/platform/platform/privacy/`
**Verificação:** `./mvnw test`

### T-008 — Fila de tarefas assíncronas
**Requisito:** FR-008
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Fila persistente no banco
- [ ] Reexecução e idempotência
**AC:** Uma tarefa que falha é repetida sem efeito duplicado.
**Arquivos:** `backend/platform/src/main/java/com/rabisco/platform/platform/jobs/`
**Verificação:** `./mvnw test`

### T-009 — Teste de carga e preparação de CDN
**Requisito:** FR-009, FR-010, NFR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002, T-006
**Checklist:**
- [ ] Teste de carga noturno com metas por etapa
- [ ] Configuração de CDN por ambiente
**AC:** A etapa vigente é sustentada com p95 ≤ 500 ms.
**Arquivos:** `backend/platform/load/README.md`
**Verificação:** `./mvnw verify`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-001)
T-005  (após T-001)
T-006  (após T-001)
T-007  (após T-001, T-005)
T-008  (após T-001)
T-009  (após T-002, T-006)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Região e provedor indefinidos | T-003 | Responder Q-001 cedo |
| Custo de telemetria | T-006 | Amostragem |
| DPIA tardia | T-007 | Iniciar antes do desenvolvimento dos módulos |
