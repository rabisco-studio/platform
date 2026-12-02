# SPEC-018: Identidade e autenticação — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] DEC-006: pesquisa das políticas das lojas concluída antes do design (o PO decidiu oferecer os três logins em 2026-12-02).
- [ ] SPEC-022 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003 |
| FR-003 | T-004 |
| FR-004 | T-006 |
| FR-005 | T-005 |
| FR-006 | T-007 |
| FR-007 | T-008 |
| FR-008 | T-009 |
| FR-009 | T-010 |
| NFR-001 | T-004 |
| NFR-002 | T-008 |
| NFR-003 | T-003 |

## 3. Tarefas

### T-001 — Modelo de dados e contrato da API de identidade
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-022 T-001
**Checklist:**
- [ ] Tabelas de usuários, credenciais, sessões e preferências
- [ ] Contrato `contracts/api/identity.yaml`
**AC:** Migração aplicada e contrato validado.
**Arquivos:** `contracts/api/identity.yaml`
**Verificação:** `./mvnw test`

### T-002 — Cadastro e verificação de e-mail
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Cadastro, token de verificação, expiração
**AC:** Conta só é ativada após a verificação.
**Arquivos:** `backend/identity/src/main/java/com/rabisco/platform/identity/signup/`
**Verificação:** `./mvnw test`

### T-003 — Armazenamento seguro de senhas e proteção do login
**Requisito:** FR-002, NFR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Argon2id
- [ ] Política mínima de senha
- [ ] Bloqueio progressivo
- [ ] Teste de ausência de segredos nos logs
**AC:** Senhas só existem como hash; nenhum segredo nos logs.
**Arquivos:** `backend/identity/src/main/java/com/rabisco/platform/identity/password/`
**Verificação:** `./mvnw test`

### T-004 — Login e tokens
**Requisito:** FR-003, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-003
**Checklist:**
- [ ] Acesso curto e renovação rotativa
- [ ] Detecção de reuso
- [ ] Benchmark do login
**AC:** O login cumpre p95 ≤ 500 ms; o reuso de renovação revoga a sessão.
**Arquivos:** `backend/identity/src/main/java/com/rabisco/platform/identity/token/`
**Verificação:** `./mvnw test`

### T-005 — Recuperação de senha
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002, T-003
**Checklist:**
- [ ] Token de uso único
- [ ] Resposta uniforme
**AC:** A resposta é igual para e-mails existentes e inexistentes.
**Arquivos:** `backend/identity/src/main/java/com/rabisco/platform/identity/recovery/`
**Verificação:** `./mvnw test`

### T-006 — Login com Google e Apple
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-004
**Checklist:**
- [ ] Fluxo OIDC
- [ ] Vinculação por e-mail verificado
- [ ] Conformidade com as lojas (DEC-006)
**AC:** Login externo cria ou vincula a conta corretamente.
**Arquivos:** `backend/identity/src/main/java/com/rabisco/platform/identity/oidc/`
**Verificação:** `./mvnw test`

### T-007 — Perfil e exclusão de conta
**Requisito:** FR-006
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-004, SPEC-022 T-007
**Checklist:**
- [ ] Editar perfil e e-mail com nova verificação
- [ ] Solicitar exclusão como tarefa assíncrona
**AC:** A exclusão é registrada e encaminhada ao fluxo de privacidade.
**Arquivos:** `backend/identity/src/main/java/com/rabisco/platform/identity/profile/`
**Verificação:** `./mvnw test`

### T-008 — Sessões e dispositivos
**Requisito:** FR-007, NFR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-004
**Checklist:**
- [ ] Listar e encerrar sessões
- [ ] Revogação efetiva em ≤ 60 s
**AC:** Um token revogado deixa de ser aceito em até 60 s.
**Arquivos:** `backend/identity/src/main/java/com/rabisco/platform/identity/session/`
**Verificação:** `./mvnw test`

### T-009 — Preferências pessoais
**Requisito:** FR-008
**Prioridade:** Should | **Estimativa:** 2h
**Dependências:** T-004
**Checklist:**
- [ ] Chave e valor versionados
- [ ] Entrega a todos os dispositivos
**AC:** A preferência alterada em um dispositivo aparece nos demais.
**Arquivos:** `backend/identity/src/main/java/com/rabisco/platform/identity/preferences/`
**Verificação:** `./mvnw test`

### T-010 — Interface de autorização por permissões
**Requisito:** FR-009
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-004, SPEC-022 T-005
**Checklist:**
- [ ] `Authorizer` com papéis e permissões
- [ ] Decisões auditadas
**AC:** Outros módulos autorizam por uma única interface; decisões negadas são auditadas.
**Arquivos:** `backend/identity/src/main/java/com/rabisco/platform/identity/authz/`
**Verificação:** `./mvnw test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-003)
T-005  (após T-002, T-003)
T-006  (após T-004)
T-007  (após T-004)
T-008  (após T-004)
T-009  (após T-004)
T-010  (após T-004)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Políticas das lojas | T-006 | DEC-006 |
| Enumeração de contas | T-005 | Resposta uniforme |
| Roubo de token | T-004 | Rotação com detecção de reuso |
