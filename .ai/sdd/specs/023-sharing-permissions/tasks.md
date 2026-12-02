# SPEC-023: Compartilhamento e permissões — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-018 e SPEC-021 com `design:approved`.
- [ ] DPIA atualizada para dados de colaboradores.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-002 |
| FR-004 | T-003 |
| FR-005 | T-004 |
| FR-006 | T-005 |
| FR-007 | T-006 |
| FR-008 | T-007 |
| FR-009 | T-003 |
| NFR-001 | T-005 |
| NFR-002 | T-004 |

## 3. Tarefas

### T-001 — Modelo de papéis e contrato de compartilhamento
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-018 T-010, SPEC-019 T-001
**Checklist:**
- [ ] Matriz de papéis e permissões
- [ ] Contrato `contracts/api/sharing.yaml`
**AC:** A matriz de permissões é testada para os quatro papéis.
**Arquivos:** `contracts/api/sharing.yaml`
**Verificação:** `./mvnw test`

### T-002 — Convites por e-mail
**Requisito:** FR-002, FR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Token de uso único com expiração
- [ ] Convite a quem não tem conta
- [ ] Aceite vinculado ao e-mail verificado
**AC:** Só o e-mail convidado aceita o convite.
**Arquivos:** `backend/sharing/src/main/java/com/rabisco/platform/sharing/invite/`
**Verificação:** `./mvnw test`

### T-003 — Gestão de permissões e transferência de propriedade
**Requisito:** FR-004, FR-009
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Listar, alterar e remover membros
- [ ] Restrição a quem pode compartilhar
- [ ] Transferência de propriedade (Could)
**AC:** Só quem tem a permissão altera os membros.
**Arquivos:** `backend/sharing/src/main/java/com/rabisco/platform/sharing/members/`
**Verificação:** `./mvnw test`

### T-004 — Autorização única em todos os módulos
**Requisito:** FR-005, NFR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-021 T-004, SPEC-020 T-004
**Checklist:**
- [ ] Integrar `Authorizer` em documentos, blobs e sincronização
- [ ] Benchmark de decisão
**AC:** Nenhum módulo decide acesso por conta própria; a decisão cumpre p95 ≤ 20 ms.
**Arquivos:** `backend/sharing/src/main/java/com/rabisco/platform/sharing/authz/`
**Verificação:** `./mvnw test`

### T-005 — Revogação em até 60 s
**Requisito:** FR-006, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-004
**Checklist:**
- [ ] Evento interno de invalidação
- [ ] Encerrar sessões de sincronização
- [ ] Teste de integração de tempo
**AC:** Após a revogação, nada é aceito além de 60 s.
**Arquivos:** `backend/sharing/src/main/java/com/rabisco/platform/sharing/revoke/`
**Verificação:** `./mvnw test`

### T-006 — Links de compartilhamento somente leitura
**Requisito:** FR-007
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Token forte, expiração e revogação
- [ ] Acesso anônimo apenas de leitura
**AC:** O link nunca permite escrita; expira e é revogável.
**Arquivos:** `backend/sharing/src/main/java/com/rabisco/platform/sharing/link/`
**Verificação:** `./mvnw test`

### T-007 — Auditoria e lista de acesso
**Requisito:** FR-008
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002, T-003, SPEC-022 T-005
**Checklist:**
- [ ] Eventos de convite, aceite, alteração e revogação
- [ ] Visão de quem tem acesso e quem concedeu
**AC:** Todo evento de permissão é auditado e visível ao proprietário.
**Arquivos:** `backend/sharing/src/main/java/com/rabisco/platform/sharing/audit/`
**Verificação:** `./mvnw test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-001)
T-005  (após T-004)
T-006  (após T-001)
T-007  (após T-002, T-003)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Cache desatualizado | T-005 | Invalidação por evento |
| Link vazado | T-006 | Só leitura e expiração |
